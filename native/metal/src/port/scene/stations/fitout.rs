//! src/scene/stations/fitout.ts
use super::arex_parts::{Shed, door_studs};
use super::arex_terminal::{terminal_hall, under_vault};
use super::arex_underground::arex_underground;
use super::bundang::bundang;
use super::ceiling_cameras::eye_of;
use super::ceiling_props::{Aisle, ceiling_props};
use super::floor_print::{self, PRINT, SHEET};
use super::goldline::{door_marks, goldline, purifier};
use super::gtx::gtx;
use super::gurae_gates::Gates;
use super::gurae_island::Island;
use super::gyeonggang::gyeonggang;
use super::migeum_wall::migeum_wave;
use super::seohyeon_wall::seohyeon_bay;
use super::smoke_glass::smoke_glass;
use super::suseo_wall::suseo_bay;
use super::fire_case::{Coat, fire_case};
use super::metro_gates::{Body, Trim, metro_gate};
use super::escalator_gates::prints;
use super::moving_stairs::{Climb, Side};
use super::wall_calls::{hydrant, notice, telephone};
use super::shinbundang::shinbundang;
use crate::course::{Course, Platform};
use crate::geom::{self, Color, Vector3};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::board_sizes::{board_at, hang_board};
use crate::scene::concourse::{Flight, Hall};
use crate::scene::geometry::*;
use crate::scene::nine_signs::SignKey;
use crate::scene::open_station::Apron;
use crate::scene::person::HEIGHT;
use crate::scene::platform_details::{forest_bay, platform_details};
use crate::scene::platform_finish::{GLOSS_PAVING, PAVING_PITCH, ROOF_DECK, WALL_GRAIN, Wall, floor_finish};
use crate::scene::signs::Signs;
use crate::scene::spare_cars::door_centres;
use crate::scene::way::gap_at;

#[derive(Clone, Copy, PartialEq)]
pub enum Inlay {
    Bars,
    Squares,
    Bands,
    /// Pale bands from the doors past the middle, and between them dark ones that
    /// come from the wall.
    Stagger,
    /// One dark bar at every column, from there to the wall.
    Long,
    /// Broad courses across the aisle joined at one end in pairs.
    Hoops,
    Weave,
    Chevron,
    Rows,
    Lines,
    Planks,
    Checker,
    Blocks,
    Staves,
    Line,
    Grid,
    Frames,
}
/// What divides the curved top of the wall in the `Round` form.
#[derive(Clone, Copy, PartialEq)]
pub enum Pilaster {
    /// Charcoal bands that run on over the ceiling.
    Bands,
    /// Flat ones that end with the curve, in this colour.
    Flat(u32),
    None,
}
/// Two benches below every name board.
#[derive(Clone, Copy, PartialEq)]
pub enum Pairs {
    /// With a timber back on the wall.
    Back,
    Plain,
}
/// Narrow upright stripes on a wall.
#[derive(Clone, Copy)]
pub struct Stripe {
    pub width: f64,
    pub pitch: f64,
    pub color: u32,
    /// Colours of the two blocks that cap each of them.
    pub caps: [u32; 2],
}
/// Raised middle, folded wall top, barrel vault or dark slats over the doors.
#[derive(Clone, Copy, PartialEq)]
pub enum Form {
    Fold,
    Vault,
    Slats,
    Battens,
    Cove,
    Arch,
    Round,
    /// The free height of Terminal 1.
    Hall,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Lamp {
    Panel,
    Cross,
    Line,
    Spot,
    Along,
}
/// The look of a column's shaft.
#[derive(Clone, Copy, PartialEq)]
pub enum Shaft {
    Plain,
    Steel,
    Rings,
    /// Clay strips between stainless bands.
    Clay,
    /// The glazed tiles of the wall.
    Tiled,
    Fluted,
}
/// Glazed wall beyond the outer tracks of an island, with name boards.
#[derive(Clone, Copy)]
pub struct Across {
    pub wall: u32,
    /// Height and colour.
    pub foot: (f64, u32),
    /// Coloured courses, as on the platform wall.
    pub bands: &'static [(f64, f64, u32)],
}
pub struct Columns {
    pub r: f64,
    pub pitch: f64,
    pub color: u32,
    /// Distance from the doors on a side platform.
    pub u: f64,
    pub base: u32,
    pub style: Shaft,
    /// Colour of the columns next to the stairs.
    pub exit: Option<u32>,
    /// Those columns are covered in small glazed mosaic.
    pub mosaic: bool,
    /// Colour of every second column on an island, with timber benches between them.
    pub other: Option<u32>,
    /// Two rows on an island, each this far from its centre line, with benches between.
    pub twin: Option<f64>,
    /// No station plate.
    pub bare: bool,
    /// Columns stand only next to the stairs.
    pub sparse: bool,
    /// Square on plan, `r` being half the side.
    pub square: bool,
    /// Timber bench round the shaft, with a rail to lean on.
    pub seat: Option<u32>,
    /// Painted ring: height, width and colour.
    pub ring: Option<(f64, f64, u32)>,
    /// Tiled shafts: courses in other colours, height of the middle, width and colour.
    pub hoops: &'static [(f64, f64, u32)],
    /// Upright stripes round the shaft: height of the middle, length and one
    /// colour per column in turn.
    pub slats: Option<(f64, f64, &'static [u32])>,
    /// Dark disc set in the floor round the foot.
    pub disc: Option<u32>,
}
/// How the structure between the two tracks is built.
#[derive(Clone, Copy, PartialEq)]
pub enum Between {
    Slab,
    Round,
    Wall,
}
/// Concrete between the two tracks where the platforms are outside them:
/// separate columns or one wall. A round shaft takes its radius from the space
/// the trains leave.
#[derive(Clone, Copy)]
pub struct Median {
    pub form: Between,
    /// Length along the track.
    pub length: f64,
    pub pitch: f64,
    pub color: u32,
}
pub const COLUMNS: Columns = Columns {
    r: 0.,
    pitch: 0.,
    color: 0,
    u: 3.,
    base: 0x303337,
    style: Shaft::Plain,
    exit: None,
    mosaic: false,
    other: None,
    twin: None,
    bare: false,
    sparse: false,
    square: false,
    seat: None,
    ring: None,
    hoops: &[],
    slats: None,
    disc: None,
};
/// Interior finish of an underground platform, read from photographs. Heights
/// are above the platform and u runs from the screen doors to the wall. Every
/// length is an estimate from door and tile sizes, not a survey.
pub struct Fit {
    /// Tile colour, and dark insets of a kind and colour.
    pub floor: u32,
    pub inlay: Option<(Inlay, u32)>,
    pub wall: u32,
    /// Panel length and course height. With `bond`, odd courses shift by half a panel.
    pub panel: [f64; 2],
    pub bond: bool,
    pub joint: Option<u32>,
    pub skirt: f64,
    pub roof: f64,
    pub ceiling: u32,
    pub form: Option<Form>,
    /// Rows of fittings: distance from the doors (negative: from the wall), kind, pitch.
    pub lights: &'static [(f64, Lamp, f64)],
    /// Continuous indirect light at the wall top or over the doors.
    pub glow_wall: bool,
    pub glow_door: bool,
    /// Dark ribbed uprights on the wall: width and pitch.
    pub strips: Option<[f64; 2]>,
    /// Plain uprights in this colour instead.
    pub strip_color: Option<u32>,
    /// Timber recess with a warm edge behind the name boards.
    /// Two thin black lines from the ends of each name board down to the skirting.
    pub stems: bool,
    pub niche: bool,
    /// Bent steel benches with three hand loops in the recesses, and none elsewhere.
    pub plate_bench: bool,
    /// End of the platform with the stairs and escalators, +1 towards the last stop.
    pub stairs: f64,
    /// Longer platforms: flights leading outwards from both sides of the middle.
    pub wells: Option<f64>,
    /// Plain lining between the door heads and the ceiling, in place of the ribbed one.
    pub lining: Option<u32>,
    /// Unbroken fluorescent row beside the lining.
    pub row: bool,
    /// No guide line along the platform, only the pads at the doors.
    pub pads: bool,
    /// Guide line from a doorway to the foot of the stairs.
    pub guide: bool,
    /// Tint of the pads at the doors, for worn orange ones.
    pub pad: u32,
    /// Red studs before the doors in the yellow line of the Suin-Bundang Line.
    pub red: bool,
    /// The triangles lie on the stone behind the studs.
    pub behind: bool,
    /// From the middle of a door of Korail to the outer triangles and to the end
    /// of the studs. Tiles are 0.30 m.
    pub wings: [f64; 2],
    /// Every second wall panel in another stone.
    pub second: Option<u32>,
    pub stripe: Option<Stripe>,
    /// Colour of the panels round the stairs where it differs from the walls.
    pub core: Option<u32>,
    /// Darker foot of those panels: height and colour.
    pub core_dado: Option<(f64, u32)>,
    /// Dark stone line in the floor, half a metre out from those panels.
    pub trim: Option<u32>,
    /// Row of louvred vents along the top of the wall: height of the row and colour.
    pub vents: Option<(f64, u32)>,
    /// Full height way-out panels round the back corner of each flight.
    pub exit_corner: Option<u32>,
    /// Height of the middle of the name boards above the floor.
    pub level: f64,
    /// Square of dark stone in the floor under each island column.
    pub plinth: Option<u32>,
    /// Small pictures scattered over the wall.
    pub frames: bool,
    /// Length of a taller room in front of the flight that leads to the hall.
    pub tall: Option<f64>,
    /// Dark polished slab behind each name board, spreading out at the ceiling.
    pub flare: Option<u32>,
    /// One bay of four stone ribs that bend from the wall to the ceiling: colour
    /// of the ribs and of the panels between them.
    pub ribs: Option<(u32, u32)>,
    /// Short course of another colour behind each name board: length, height and colour.
    pub tab: Option<(f64, f64, u32)>,
    pub columns: Option<Columns>,
    /// Stone cubes with timber tops instead of the long benches.
    pub cubes: bool,
    /// A lower ceiling with lit edges along the columns of an island.
    pub soffit: bool,
    /// Colour of flat pilasters that follow the curved top of the wall in the `Round` form.
    pub pilaster: Pilaster,
    /// Timber slats under the ceiling in front of the stairs: colour and length.
    pub timber: Option<(u32, f64)>,
    /// Darker panels along the foot of the wall: height and colour.
    pub dado: Option<(f64, u32)>,
    /// Glazed tiles instead of large panels.
    pub tile: Option<Wall>,
    /// Yellow footprints two by two on both sides of the doors.
    pub feet: bool,
    /// Red and pink stone running up the wall behind the name boards of
    /// Gangnam-gu Office, one grey strip on the other platform.
    pub veins: bool,
    /// Pale strip with green arrows to the nearest stairs along the foot of the wall.
    pub escape: bool,
    /// Speckled granite slabs, each a shade of its own, instead of plain panels.
    pub grain: bool,
    /// Coloured courses along the wall: height of the middle, width and colour.
    pub bands: &'static [(f64, f64, u32)],
    /// Painted ceiling strip across the platform, level with each column: width and colour.
    pub crossing: Option<(f64, u32)>,
    /// Painted ceiling strip along the lights over the doors, on islands: from, to and colour.
    pub border: Option<(f64, f64, u32)>,
    pub across: Option<Across>,
    /// Stepped tile picture of Seohyeon round the name boards.
    pub steps: bool,
    /// Blue courses and quarter circles of Suseo round the name boards.
    pub arcs: bool,
    /// Smoke glass across the ceiling before the stairs.
    pub smoke: bool,
    /// No wall behind the platform, but gates and the lower floor of the high speed trains (dongtan.rs).
    pub lower: bool,
    /// Green stepped wave of Migeum along the foot of the wall.
    pub wave: bool,
    /// Folded steel sheet with upright ribs instead of wall panels.
    pub ribbed: bool,
    /// Colour of the fire cabinets, where they stand out from the wall.
    pub cabinet: Option<u32>,
    /// Bench seat and the frame around it.
    pub bench: Option<[u32; 2]>,
    /// Bundang line photographs, see docs/seoul-bundang-platforms.md.
    pub pairs: Option<Pairs>,
    /// Raised brick arch over every name board, in this colour.
    pub arches: Option<u32>,
    /// Slate slabs in front of the doors.
    pub slate: Option<u32>,
    /// Upright station plates on the wall instead of the long name boards.
    pub upright: bool,
    /// Brick arches along both sides of the middle of an island.
    pub arcade: bool,
    /// Vending machines and a wide notice case between the name boards.
    pub shops: bool,
    /// Concrete over the tracks, and down to the door heads on each side.
    pub shell: Option<u32>,
    /// A smooth lining round each platform track, instead of an open box.
    pub bore: Option<u32>,
    /// Closed wall in line with the doors past both ends of the platform, where
    /// the hall was built longer than the trains: length, colour, laid in blocks.
    pub blind: Option<(f64, u32, bool)>,
    pub median: Option<Median>,
    /// The plum branch relief of Yangjae Citizen's Forest between the boards.
    pub forest: bool,
    /// White air purifiers along the wall.
    pub purifier: bool,
    /// A dark air purifier beside a steel bench.
    pub cabinet_bench: bool,
    /// Red vending machine between two columns of an island.
    pub machine: bool,
}
pub const FIT: Fit = Fit {
    floor: 0,
    inlay: None,
    wall: 0,
    panel: [0.; 2],
    bond: false,
    joint: None,
    skirt: 0.,
    roof: 0.,
    ceiling: 0,
    form: None,
    lights: &[],
    glow_wall: false,
    glow_door: false,
    strips: None,
    strip_color: None,
    stems: false,
    niche: false,
    plate_bench: false,
    stairs: 1.,
    wells: None,
    lining: None,
    row: false,
    pads: false,
    guide: false,
    pad: 0xfff0dc,
    red: false,
    behind: false,
    wings: [0.6, 0.9],
    second: None,
    stripe: None,
    core: None,
    core_dado: None,
    trim: None,
    vents: None,
    exit_corner: None,
    level: 1.62,
    plinth: None,
    frames: false,
    tall: None,
    flare: None,
    ribs: None,
    tab: None,
    columns: None,
    cubes: false,
    soffit: false,
    pilaster: Pilaster::Bands,
    timber: None,
    dado: None,
    tile: None,
    feet: false,
    veins: false,
    escape: false,
    grain: false,
    bands: &[],
    crossing: None,
    border: None,
    across: None,
    steps: false,
    arcs: false,
    smoke: false,
    lower: false,
    wave: false,
    ribbed: false,
    cabinet: None,
    bench: None,
    pairs: None,
    arches: None,
    slate: None,
    upright: false,
    arcade: false,
    shops: false,
    shell: None,
    bore: None,
    blind: None,
    median: None,
    forest: false,
    purifier: false,
    cabinet_bench: false,
    machine: false,
};
/// Shades read again against the floor of the same photographs. The walls of the
/// Goldline are no brighter than its floor (404, 520, 522, 523 and 6394), nor are
/// those of Magongnaru (6414) and Cargo Terminal (24887), and the ceilings of the airport railway in the
/// city are greyer than they came out (24980, 25801, 3072 and 24642).
fn reread(route: &str, id: &str, mut fit: Fit) -> Fit {
    let scale = |c: u32, k: [f64; 3]| {
        let part = |shift: u32, k: f64| (js::round(f64::from(c >> shift & 255) * k) as u32) << shift;
        part(16, k[0]) | part(8, k[1]) | part(0, k[2])
    };
    match (route, id) {
        ("Km", _) => {
            fit.wall = scale(fit.wall, [0.84, 0.825, 0.8]);
            // Thin and grey, not black: 519, 520 and 524.
            fit.joint = fit.joint.or(Some(0x74726c));
        }
        ("Ke", "A01") => fit.ceiling = 0x747573,
        ("Ke", "A02") => fit.ceiling = 0x838583,
        ("Ke", "A03") => fit.ceiling = 0x72716e,
        ("Ke", "A04") => fit.ceiling = 0x82827f,
        ("Ke", "A09") => {
            fit.wall = scale(fit.wall, [0.86; 3]);
            fit.inlay = Some((Inlay::Stagger, 0xd2d0cb));
        }
        ("Ko", "X101" | "X103") => fit.bench = Some([0x6e3a30, 0x3d4043]),
        ("Ke", "A042") => fit.wall = scale(fit.wall, [0.84; 3]),
        _ => {}
    }
    // Shade of the ceiling against that of the floor below it, in the scene and in photographs of
    // the same stations: Shinbundang 1.33 and 0.88, Gyeonggang 1.6 and 0.84, Goldline 1.04 and
    // 0.77, Bundang 1.2 and 0.78, GTX 1.14 and 0.88, airport railway in the city 1.35 and 0.87.
    // Magongnaru, Geomam and the airport terminals already agree.
    let share = match (route, id) {
        ("Kg", _) => 0.68,
        ("Kh", _) => 0.66,
        ("Km" | "Kd", _) => 0.77,
        ("Ke", "A01" | "A02" | "A03" | "A04") => 0.7,
        ("Ke", "A05") => 0.8,
        (code, _) if code.starts_with("Ko") => 0.78,
        _ => 1.,
    };
    fit.ceiling = scale(fit.ceiling, [share; 3]);
    fit
}
pub fn fitting(c: &Course, st: &Platform) -> Option<Fit> {
    if st.outside {
        return None;
    }
    let fit = match &*c.line.code {
        "Km" => goldline(&st.stop.code),
        "Ke" => arex_underground(&st.stop.code),
        "Kg" => shinbundang(&st.stop.code),
        "Kd" => bundang(&st.stop.code),
        "Kh" => gyeonggang(&st.stop.code),
        code if code.starts_with("Ko") => gtx(&st.stop.code),
        _ => None,
    }?;
    Some(if WEB_LOOK { fit } else { reread(&c.line.code, &st.stop.code, fit) })
}

/// The part of a ceiling section between two distances from the doors.
fn cut(points: &[ProfilePoint], lo: f64, hi: f64) -> Vec<ProfilePoint> {
    let mut out = vec![];
    for pair in points.windows(2) {
        let (p, q) = (pair[0], pair[1]);
        if q[0] <= lo || p[0] >= hi {
            continue;
        }
        // A riser has both of its ends at the same distance.
        let at = |u: f64, rest: f64| {
            let t = if q[0] == p[0] { rest } else { (u - p[0]) / (q[0] - p[0]) };
            [u, p[1] + t * (q[1] - p[1]), p[2] + t * (q[2] - p[2])]
        };
        if out.is_empty() {
            out.push(at(js::max(lo, p[0]), 0.));
        }
        out.push(at(js::min(hi, q[0]), 1.));
    }
    out
}

/// Lateral position at a distance from the doors.
type At<'a> = &'a dyn Fn(f64) -> f64;
struct Room<'a> {
    b: &'a Batch,
    st: &'a Platform,
    fit: &'a Fit,
    labels: &'a Signs,
    a: f64,
    z: f64,
    /// Heights of the floor, the structure above and the ceiling between them.
    f: f64,
    y: f64,
    roof: f64,
    mid: f64,
    dir: f64,
    end: f64,
    /// The middle of every door along the platform.
    gates: Vec<f64>,
    gold_line: bool,
    arex_line: bool,
    /// Free height of Terminal 1, with one end under the glass vault.
    hall: bool,
    white: Color,
    joint: u32,
    /// The granite picture is brown and dark. Inlays in a polished floor take the
    /// floor's own neutral stone, so that greys and straw keep their colour.
    stone: Mat,
    /// Each flight: where it starts, its direction and its length.
    flights: Vec<[f64; 3]>,
    /// Both ends of the taller room, which reaches up to the slab under the hall.
    tall: Option<[f64; 2]>,
    /// The ticket hall above it.
    upper: Option<&'a Hall>,
}
/// Length of one picture of the granite in metres, and what its dark grains take
/// from the light, so that a wall keeps the colour of the plain panels.
const GRAIN_PITCH: f64 = 1.6;
const GRAIN_LIGHT: f64 = 1.34;
const GOING: f64 = 0.3;
const RISE: f64 = 0.163;
/// Treads of the flight that leads on to a ticket hall.
const CLIMB: f64 = 32.;
/// 대합실로 이어지지 않고 천장 위에서 끝나는 계단의 단 수.
const SHORT: f64 = 20.;
/// 사람의 키에 더해 디딤과 판 사이를 2 m로 만드는 높이. 판의 반 두께와 디딤 끝의 띠를 넣은 값이다.
const SPARE: f64 = 0.25;
/// 그 계단 위를 덮는 판의 높이. 마지막 단에 선 사람의 머리보다 높아야 끝까지 오른다. 낮으면 여섯 단을
/// 남기고 머리가 걸려 거리로 옮겨진다.
fn short_lid(f: f64, y: f64, roof: f64) -> f64 {
    js::max(js::min(y - 0.1, roof + 1.5), f + SHORT * RISE + HEIGHT + SPARE)
}
/// 대합실 없이 `CLIMB`단을 다 오르는 계단 위의 판.
fn long_lid(f: f64) -> f64 {
    f + CLIMB * RISE + HEIGHT + SPARE
}
/// From the middle of a Goldline platform to its only flight, where that leads
/// on to a hall and still ends on the platform.
fn gold_well(half: f64) -> f64 {
    half - 0.27 - CLIMB * GOING
}
/// The hall above a Suin-Bundang, Shinbundang or airport railway platform. Of
/// the two banks of stairs the one ahead of the middle leads to it, the other
/// ends at the ceiling. The Goldline has one bank. Where it rises towards the
/// start of the line the hall is turned round. Gurae has its gates on the
/// platform.
#[allow(clippy::too_many_arguments)]
pub fn fit_hall(c: &Course, st: &Platform, fit: &Fit, aprons: &[Apron], f: f64, y: f64, left: f64, right: f64) -> Option<Hall> {
    let code = &*c.line.code;
    let gold = code == "Km" && st.layout.as_deref() == Some("side");
    let own = matches!(code, "Kd" | "Ke" | "Kg" | "Kh") || code.starts_with("Ko");
    // Chowol lies too close to the street for a hall over its platforms.
    if !gold && (!own || st.stop.code == "K414" || fit.wells.is_none() || fit.form == Some(Form::Hall))
        || code != "Ke" && st.siding.as_deref().is_some_and(|s| s != "through" && !(matches!(code, "Kd" | "Kg") && s == "inner"))
    {
        return None;
    }
    let back = gold && fit.stairs * c.dir < 0.;
    let from = st.d + fit.wells.unwrap_or_else(|| gold_well(st.half));
    let end = from + CLIMB * GOING;
    let (mid, off) = ((left + right) / 2., js::min(4.1, (right - left) * 0.24));
    let flight = |p: &Apron| {
        let x = if p.fence == 0. {
            (p.left + p.right) / 2.
        } else if p.fence > 0. {
            p.right - 1.37
        } else {
            p.left + 1.37
        };
        let x = if back { left + right - x } else { x };
        Flight { d: from + GOING / 2., x, width: 2.52, low: js::ceil((y - f) / RISE), count: CLIMB }
    };
    let gate = end + 8.6;
    let start = from + 1.35;
    Some(Hall {
        y: f + CLIMB * RISE,
        a: start - 5.,
        gate,
        z: gate + 17.5,
        left,
        right,
        flights: aprons.iter().map(flight).collect(),
        well: [start, end],
        mouths: [mid - off, mid + off],
        turn: back.then_some(st.d),
        ..Hall::default()
    })
}

/// Doors' ribbed lining, ceiling, lights, walls, stairs and signs of one station.
#[allow(clippy::too_many_arguments)]
pub fn fit_station(
    b: &Batch,
    st: &Platform,
    fit: &Fit,
    aprons: &[Apron],
    labels: &Signs,
    a: f64,
    z: f64,
    f: f64,
    y: f64,
    wall: f64,
    far_wall: f64,
    upper: Option<&Hall>,
) {
    let mid = st.d;
    let dir = b.course.dir;
    let end = fit.stairs * dir;
    let hall = fit.form == Some(Form::Hall);
    let flights = if let Some(wells) = fit.wells {
        [-1., 1.]
            .map(|e| {
                [
                    mid + e * wells,
                    e,
                    if hall {
                        10.9
                    } else if rises(upper, e) {
                        CLIMB * GOING + 0.12
                    } else {
                        7.2
                    },
                ]
            })
            .to_vec()
    } else if upper.is_some() {
        vec![[mid + end * gold_well(st.half), end, CLIMB * GOING + 0.12]]
    } else {
        let from = js::min(12.1, st.half - 6.5);
        vec![[mid + end * from, end, st.half - from - 0.15]]
    };
    let tall = fit.tall.filter(|_| upper.is_some() && fit.wells.is_none()).map(|long| {
        let (p, q) = (flights[0][0] - end * long, flights[0][0] + end * 1.35);
        [js::min(p, q), js::max(p, q)]
    });
    let polished = floor_finish(&b.course.line.code, &st.stop.code, false) == GLOSS_PAVING;
    let room = Room {
        b,
        st,
        fit,
        labels,
        a,
        z,
        f,
        y,
        roof: f + fit.roof,
        mid,
        dir,
        end,
        gates: door_centres(&b.course, st),
        hall,
        gold_line: b.course.line.code == "Km",
        arex_line: b.course.line.code == "Ke",
        white: tint(fit.wall, 1.98),
        joint: fit.joint.unwrap_or(0x55575a),
        stone: if polished { GLOSS_PAVING } else { Mat::GRANITE },
        flights,
        tall,
        upper,
    };
    let place = fit.lower.then(|| super::dongtan::Place { b, mid, dir, ends: [a, z], floor: f, roof: room.roof, top: y, flights: &room.flights });
    if !hall {
        let slab = |u: f64, v: f64, l: f64, r: f64| b.sweep(Mat::CEMENT, u, v, &[P(l, y), P(r, y)], fit.shell.unwrap_or(0x55585b), 2., 3.2);
        if let Some(upper) = upper {
            let mut well = upper.well.map(|d| upper.track_d(d));
            well.sort_by(f64::total_cmp);
            let [u, v] = well;
            let mut holes = upper.holes();
            if upper.turn.is_some() {
                for hole in &mut holes {
                    *hole = [wall + far_wall - hole[1], wall + far_wall - hole[0]];
                }
            }
            js::sort_by(&mut holes, |p, q| p[0] - q[0]);
            let mut wells = vec![[u, v]];
            if room.lid() > y {
                // 짧은 계단의 판은 이 바닥보다 높다. 그 밑의 바닥도 비운다.
                for &[q, e, l] in room.flights.iter().filter(|flight| !rises(Some(upper), flight[1])) {
                    let (p, q) = (q + e * 1.35, q + e * l);
                    wells.push([js::min(p, q), js::max(p, q)]);
                }
                wells.sort_by(|p, q| p[0].total_cmp(&q[0]));
            }
            let mut start = a;
            for &[u, v] in &wells {
                slab(start, u, wall, far_wall);
                start = v;
            }
            slab(start, z, wall, far_wall);
            for &[u, v] in &wells {
                let mut from = wall;
                for &[l, r] in holes.iter().chain([&[far_wall, far_wall]]) {
                    if l > from + 0.01 {
                        slab(u, v, from, l);
                    }
                    from = r;
                }
            }
        } else {
            slab(a, z, wall, far_wall);
        }
    }
    // Concrete and cable brackets where the wall faces the track.
    for (x, s) in [(wall, 1.), (far_wall, -1.)] {
        if aprons.iter().any(|p| p.left == x || p.right == x) || hall && s == dir {
            continue;
        }
        if let Some(across) = &fit.across {
            room.beyond(across, x, s);
        } else {
            b.sweep(Mat::CEMENT, a, z, &[P3(x, -0.41, 0.3), P3(x, f, 0.7), P3(x, y, 0.4)], 0x9a9d9d, 1.8, 3.2);
        }
        let (w, h) = labels.plaque.as_ref().map_or((1.6, 0.8), |p| (p.width, p.height));
        super::bundang_sites::beyond(b, &st.stop.code, [a, z], [x, s], [f, y], mid, (labels.name_for(s < 0.), w, h));
        if let Some(place) = &place {
            super::dongtan::boards(place, [x, s], (labels.name_for(s < 0.), w, h));
        }
        for h in [0.42, 0.71, 3.84] {
            b.sweep(Mat::STEEL, a, z, &[P(x + s * 0.015, h), P(x + s * 0.015, h + 0.11)], 0x494f53, 1., 3.2);
        }
    }
    if let Some(median) = fit.median.as_ref().filter(|_| st.layout.as_deref() == Some("side")) {
        room.median(median);
    }
    for &Apron { left, right, fence } in aprons {
        if fence == 0. {
            room.door_side(left, 1.);
            room.door_side(right, -1.);
            match &fit.columns {
                Some(columns) if fit.form != Some(Form::Cove) => room.isle(columns, aprons, left, right),
                _ => room.middle((left + right) / 2., right - left),
            }
            continue;
        }
        let edge = if fence > 0. { left } else { right };
        room.door_side(edge, fence);
        room.aisle(edge, fence, right - left);
        if let Some(place) = &place {
            super::dongtan::beyond(place, edge, fence);
        }
        super::shinbundang_sites::platform(b, &st.stop.code, [st.d, edge + fence * (right - left)], -fence, f);
        super::kn_survey::platform(b, &st.stop.code, [st.d, edge + fence * (right - left)], -fence, f);
        super::kn_suji::platform(b, &st.stop.code, [st.d, edge + fence * (right - left)], -fence, f);
    }
    if let Some(place) = &place {
        super::dongtan::between(place, gap_at(&b.course, mid) / 2.);
    }
    let deck = super::arex_city_sites::Deck { flights: &room.flights, ends: [a, z], floor: f, roof: room.roof };
    super::arex_city_sites::platform(b, st, &deck, aprons);
    super::ka_airport::platform(b, st, &deck, aprons);
}
/// Whether the flight in direction `e` leads on to the ticket hall.
fn rises(upper: Option<&Hall>, e: f64) -> bool {
    upper.is_some_and(|hall| (e > 0.) == hall.turn.is_none())
}
impl Room<'_> {
    /// 대합실로 이어지지 않는 계단 위의 판. 역에 대합실이 없으면 땅이 얕을 수 있어 바닥판 밑에 둔다.
    fn lid(&self) -> f64 {
        if self.hall && !WEB_LOOK {
            // 1터미널의 계단은 32단을 다 오른다. 위에 다른 층이 없으므로 마지막 단에 선 사람의 머리 위까지 올린다.
            return long_lid(self.f);
        }
        if WEB_LOOK || self.fit.wells.is_none() || self.upper.is_none() {
            js::min(self.y - 0.1, self.roof + 1.5)
        } else {
            short_lid(self.f, self.y, self.roof)
        }
    }
    fn in_well(&self, d: f64, margin: f64) -> bool {
        self.flights.iter().any(|&[q, e, l]| (d - q) * e > -margin && (d - q) * e < l + margin)
    }
    /// Where a board `wide` across, `inner` from the middle of the stairs, hangs
    /// clear of them: the rails rise through its height within three metres.
    /// It moves to the near side of the foot and out of the columns there.
    fn before_stairs(&self, d: f64, inner: f64, wide: f64) -> f64 {
        // Half the stairs with their cladding, and a hand's breadth.
        if WEB_LOOK || inner - wide / 2. > 1.375 + 0.15 {
            return d;
        }
        let Some(&[foot, e, _]) = self.flights.iter().find(|&&[q, e, l]| (d - q) * e > -1.2 && (d - q) * e < l + 0.3) else { return d };
        let posts = self.fit.columns.as_ref().map_or(vec![], |c| self.marks(c.pitch, c.pitch / 2.));
        let r = self.fit.columns.as_ref().map_or(0., |c| c.r + 0.35);
        // The smoke glass hangs 2.3 m before the foot.
        (0..9).map(|i| foot - e * (3.4 + 0.3 * f64::from(i))).find(|d| posts.iter().all(|p| js::abs(p - d) > r)).unwrap_or(foot - e * 4.9)
    }
    fn in_tall(&self, d: f64, margin: f64) -> bool {
        self.tall.is_some_and(|[lo, hi]| d > lo - margin && d < hi + margin)
    }
    /// The platform without its taller room.
    fn outside(&self) -> Vec<[f64; 2]> {
        match self.tall {
            Some([lo, hi]) => vec![[self.a, lo], [hi, self.z]],
            None => vec![[self.a, self.z]],
        }
    }
    /// Under the glass vault, where nothing hangs from the ceiling.
    fn open(&self, d: f64, margin: f64) -> bool {
        self.hall && under_vault((d - self.mid) * self.dir, margin)
    }
    /// Places a pitch apart, counted from the middle of the platform.
    fn marks(&self, pitch: f64, offset: f64) -> Vec<f64> {
        let &Self { a, z, mid, .. } = self;
        js::upto(mid + offset + js::ceil((a + 0.4 - mid - offset) / pitch) * pitch, z - 0.4, pitch).collect()
    }
    fn beyond(&self, &Across { wall, foot: (top, color), bands }: &Across, x: f64, s: f64) {
        let &Self { b, labels, a, z, f, y, .. } = self;
        let key = Wall::Square.material();
        let pitch = Wall::Square.pitch() / 2.;
        b.sweep(key, a, z, &[P3(x, -0.41, 0.4), P3(x, f + top, 0.8)], tint(color, 1.5), pitch, 3.2);
        b.sweep(key, a, z, &[P3(x, f + top, 0.8), P3(x, f + 2.4, 1.), P3(x, y, 0.5)], tint(wall, 1.5), pitch, 3.2);
        for &(h, size, c) in bands {
            let (key, light) = if h > 2. { (Mat::PAINT, 1.8) } else { (key, 1.5) };
            let points = [P(x + s * 0.012, f + h - size / 2.), P(x + s * 0.012, f + h + size / 2.)];
            b.sweep(key, a, z, &points, tint(c, light), pitch, 3.2);
        }
        let (w, h) = labels.plaque.as_ref().map_or((1.6, 0.8), |p| (p.width, p.height));
        for d in self.marks(16., 8.) {
            b.face(labels.name_for(s < 0.), d, x + s * 0.05, f + 1.88, w, h, s * HALF, WHITE, 0.);
        }
    }

    /// Strips of coloured panels across the ceiling between two distances.
    fn crossings(&self, at: At, from: f64, to: f64) {
        let &Self { b, fit, roof, .. } = self;
        let Some((wide, color)) = fit.crossing else { return };
        let pitch = fit.columns.as_ref().map_or(9.6, |c| c.pitch);
        for d in self.marks(pitch, pitch / 2.) {
            if !self.in_well(d, 0.3) {
                b.box_(Mat::LIGHT, d, at((from + to) / 2.), roof - 0.006, js::abs(to - from), 0.012, wide, tint(color, 0.9));
            }
        }
    }

    /// Curved ribs in the clear stretch of wall between a name board and the machines.
    fn ribs(&self, at: At, width: f64, color: u32, panel: u32) {
        let &Self { b, f, roof, mid, end, stone, .. } = self;
        let from = mid - end * 3.65 - 2.;
        let (long, pitch, n) = (0.4, 1.2, 8);
        let curve = |back: f64| -> Vec<[f64; 2]> {
            (0..n + 2)
                .map(|i| {
                    let t = f64::from((i - 1).max(0)) / f64::from(n) * HALF;
                    let h = if i > 0 { f + 1.5 + (roof - f - 1.5) * js::sin(t) } else { f };
                    [0.55 - back + 1.55 * (1. - js::cos(t)), h]
                })
                .collect()
        };
        let (front, deep) = (curve(0.), curve(0.26));
        let laid = |points: &[[f64; 2]]| -> Vec<ProfilePoint> { points.iter().map(|&[q, h]| P(at(width - q), h)).collect() };
        for k in 0..4 {
            let u = from + f64::from(k) * pitch;
            let v = u + long;
            b.sweep(stone, u, v, &laid(&front), color, 1.6, 3.2);
            if k < 3 {
                b.sweep(Mat::PAINT, v, u + pitch, &laid(&deep), tint(panel, 1.5), 1., 3.2);
                for h in [1.05, 2.] {
                    b.box_(Mat::STEEL, (v + u + pitch) / 2., at(width - 0.3), f + h, 0.03, 0.05, pitch - long, 0x8b8f91);
                }
            }
            // The outer cheeks close the whole space up to the wall, the inner ones only the step.
            for (d, whole) in [(u, k == 0), (v, k == 3)] {
                for (edge, back) in front.windows(2).zip(deep.windows(2)) {
                    let p = |q: f64, h: f64| b.coord(d, at(width - q), h);
                    let ([a0, h0], [a1, h1]) = (edge[0], edge[1]);
                    let (near, far) = if whole { (0., 0.) } else { (back[0][0], back[1][0]) };
                    b.quad(stone, p(a0, h0), p(a1, h1), p(far, h1), p(near, h0), tint(color, 0.9), 1.6);
                }
            }
        }
    }

    fn median(&self, &Median { form, length, pitch, color }: &Median) {
        let &Self { b, st, labels, a, z, f, y, mid, .. } = self;
        let gap = gap_at(&b.course, mid);
        let bed = -0.42;
        // Passing tracks run 4.15 m inside the platform tracks, and the columns
        // stand on both sides of them.
        let through = st.siding.as_deref() == Some("through");
        let room = if through { 4.15 } else { gap };
        let wide = js::min(0.7, room - b.course.line.train.width - 0.5);
        // Every fourth column has the round name plate on both faces. Its arrow
        // points to the station on the left of the person who reads it.
        let hand = b.course.layout_sign(mid);
        for x in if through { vec![room / 2., gap - room / 2.] } else { vec![gap / 2.] } {
            if form == Between::Wall {
                let wall = [P3(x - wide / 2., y, 0.4), P3(x - wide / 2., bed, 0.8), P3(x + wide / 2., bed, 0.8), P3(x + wide / 2., y, 0.4)];
                b.sweep(Mat::CEMENT, a, z, &wall, color, 1.8, 3.2);
                continue;
            }
            b.box_(Mat::CEMENT, mid, x, bed + 0.06, wide + 0.06, 0.12, z - a, tint(color, 0.8));
            for (i, d) in self.marks(pitch, pitch / 2.).into_iter().enumerate() {
                if d - length / 2. < a || d + length / 2. > z {
                    continue;
                }
                if form == Between::Round {
                    b.pole(Mat::CEMENT, d, x, (bed + y) / 2., wide / 2., y - bed, color);
                    continue;
                }
                b.box_(Mat::CEMENT, d, x, (bed + y) / 2., wide, y - bed, length, color);
                if let Some(disc) = labels.disc.filter(|_| i % 4 == 1) {
                    for s in [-1., 1.] {
                        b.face(
                            disc[if s * hand > 0. { 0 } else { 1 }],
                            d,
                            x + s * (wide / 2. + 0.012),
                            f + 1.32,
                            0.6,
                            0.825,
                            s * HALF,
                            WHITE,
                            0.,
                        );
                    }
                }
            }
            for s in [-1., 1.] {
                for h in [3.5, 3.72] {
                    let q = x + s * (wide / 2. + 0.03);
                    b.sweep(Mat::STEEL, a, z, &[P(q, h), P(q, h + 0.035)], 0x3f4447, 1., 3.2);
                }
            }
        }
    }
    /// Holes in the ceiling over the flights, in order along the line. Each starts
    /// this far up its flight.
    fn openings(&self, start: f64) -> Vec<[f64; 2]> {
        let mut flights = self.flights.clone();
        js::sort_by(&mut flights, |p, o| p[0] - o[0]);
        let hole = |[q, e, l]: [f64; 3]| (q + e * start, q + e * l);
        flights.into_iter().map(hole).map(|(p, q)| [js::min(p, q), js::max(p, q)]).collect()
    }

    /// Springs from the far side of the track, over it and down to the door heads.
    /// No other track lies behind it (seoul/map/solo.rs).
    fn lining(&self, edge: f64, s: f64, color: u32) {
        let &Self { b, st, a, z, f, .. } = self;
        let track = edge - s * st.edge;
        let head = edge + s * 0.16;
        let (low, rise, far, near) = (2.4, 3.35, 2.9, 2.9);
        let mut points = vec![P3(track - s * 2.1, -0.41, 0.5), P3(track - s * 2.2, 1., 0.9)];
        let last = PI - js::acos((head - track) * s / near);
        for i in js::range_to(0., 14.) {
            let t = last * i / 14.;
            let c = js::cos(t);
            points.push(P3(track - s * c * if c > 0. { far } else { near }, low + rise * js::sin(t), 1. - 0.3 * js::sin(t)));
        }
        points.push(P3(head, f + 2.92, 0.7));
        b.sweep(Mat::CEMENT, a, z, &points, color, 3., 3.2);
        for h in [2.62, 3.3] {
            let face = far * js::sqrt(1. - ((h - low) / rise).powi(2));
            let (u, v) = (track - s * (face - 0.03), track - s * (face - 0.07));
            b.sweep(Mat::STEEL, a, z, &[P(u, h), P(v, h), P(v, h + 0.05), P(u, h + 0.05)], 0x4a4d4f, 1., 3.2);
        }
        // Shaded lamps throw their light down the lining.
        for d in self.marks(9., 4.5) {
            b.box_(Mat::STEEL, d, track - s * (far - 0.13), 2.5, 0.14, 0.08, 0.7, 0x6d7072);
            b.box_(Mat::LAMP, d, track - s * (far - 0.14), 2.45, 0.1, 0.03, 0.62, 0xfff3dc);
        }
    }

    /// Tactile tiles. Only the airport railway and the Goldline were measured.
    fn studs(&self) -> Mat {
        if self.gold_line || self.arex_line { Mat::OCHRE_BUMPS } else { Mat::BUMPS }
    }
    fn guides(&self) -> Mat {
        if self.gold_line || self.arex_line { Mat::OCHRE_RIBS } else { Mat::RIBS }
    }
    /// Lines of Korail with one row of studs before the doors.
    fn korail(&self) -> bool {
        matches!(&*self.b.course.line.code, "Kd" | "Kh")
    }
    /// Golden studs at each door, joined by one guide line along the platform.
    fn door_pads(&self, edge: f64, s: f64) {
        let &Self { b, st, fit, a, z, f, ref gates, gold_line, arex_line, .. } = self;
        let at = |u: f64| edge + s * u;
        for &d in gates {
            if gold_line {
                door_marks(b, d, &at, f);
                continue;
            }
            let pad = tint(fit.pad, 0.9);
            if arex_line {
                door_studs(b, d, &at, f, st.stop.code == "A042", pad);
            } else {
                b.sweep(self.studs(), d - 0.98, d + 0.98, &[P(at(0.44), f + 0.0105), P(at(1.02), f + 0.0105)], pad, 0.29, 2.);
            }
            for o in if arex_line { &[][..] } else { &[-1., 0., 1.] } {
                let q = d + o * 0.8;
                b.sweep_with(
                    Mat::PAINT,
                    q - 0.13,
                    q + 0.13,
                    &[P(0., f + 0.012), P(-s * 0.2, f + 0.012)],
                    0x26272a,
                    1.,
                    0.13,
                    Sweep {
                        shift: Some(&|_| at(1.02)),
                        stretch: Some(&|t| js::max(0., 1. - js::abs(t - q) / 0.13)),
                        ..Default::default()
                    },
                );
            }
            if fit.feet {
                // Discs 0.36 m across, the pair of soles towards the doors.
                for (o, u) in [-1.62, -1.18, 1.18, 1.62].into_iter().flat_map(|o| [1.35, 1.95].map(|u| (o, u))) {
                    floor_print::disc(b, Mat::PAINT, [d + o, at(u)], f + SHEET, 0.18, 0xf2cf1c);
                    for k in [-0.055, 0.055] {
                        floor_print::strip(b, Mat::PAINT, d + o + k, at(u - 0.03), f + SHEET + PRINT, 0.11, 0.066, 0., 0x2a2822);
                        floor_print::strip(b, Mat::PAINT, d + o + k, at(u + 0.075), f + SHEET + PRINT, 0.06, 0.052, 0., 0x2a2822);
                    }
                }
            }
            if fit.pads {
                continue;
            }
            let near = at(if arex_line { 0.93 } else { 1.04 });
            b.sweep(self.guides(), d - 0.15, d + 0.15, &[P(near, f + 0.0105), P(at(1.46), f + 0.0105)], tint(0xfff0dc, 0.9), 0.29, 3.2);
        }
        if !fit.pads {
            b.sweep(self.guides(), a + 1.2, z - 1.2, &[P(at(1.46), f + 0.0095), P(at(1.76), f + 0.0095)], tint(0xfff0dc, 0.9), 0.29, 3.2);
        }
    }
    /// Six studded slabs (seven at Gosaek and Omokcheon) in one row before each door, with three triangles: the
    /// middle one points away from the train, the outer two at it (Gaepo-dong,
    /// Jeongja, Bojeong, Maegyo and twenty more). The distance from the edge is
    /// that of the stations on the surface, an estimate.
    fn korail_row(&self, edge: f64, s: f64) {
        const NEAR: f64 = 0.45;
        const FAR: f64 = 0.754;
        let &Self { b, st, fit, a, z, f, .. } = self;
        let c = &b.course;
        let at = |u: f64| edge + s * u;
        let pad = tint(fit.pad, 0.9);
        let [wing, half] = fit.wings;
        if &*st.stop.code == "K409" {
            // Pangyo has a ribbed line of its own farther in.
            b.sweep(self.guides(), a + 1.2, z - 1.2, &[P(at(1.46), f + 0.0095), P(at(1.76), f + 0.0095)], tint(0xfff0dc, 0.9), 0.29, 3.2);
        } else if !fit.pads {
            b.sweep(self.studs(), a + 1.2, z - 1.2, &[P(at(NEAR), f + 0.0095), P(at(FAR), f + 0.0095)], pad, 0.3, 3.2);
        }
        // Doors of the road on the other side stand apart from ours on a bend.
        let far = edge > gap_at(c, st.d) / 2.;
        let train = &c.line.train;
        let back = if fit.behind { FAR - NEAR } else { 0. };
        for i in js::range(0., train.count) {
            let centre = if far { c.car_beside(st.d, i) } else { c.car(st.d, i) };
            for off in &train.doors {
                let d = if far { c.shift_beside(centre, -off) } else { c.shift(centre, -off) };
                let row = [P(at(NEAR), f + 0.0105), P(at(FAR), f + 0.0105)];
                if fit.red {
                    b.sweep(mat("door-studs"), d - half, d + half, &row, 0xb9626b, 0.304, 2.);
                } else {
                    b.sweep(self.studs(), d - half, d + half, &row, pad, 0.3, 2.);
                }
                for o in [-1., 0., 1.] {
                    let q = d + o * wing;
                    let (base, tip) = if o == 0. { (NEAR, 0.21) } else { (FAR, -0.21) };
                    b.sweep_with(
                        Mat::PAINT,
                        q - 0.13,
                        q + 0.13,
                        &[P(0., f + 0.012), P(s * tip, f + 0.012)],
                        0x26272a,
                        1.,
                        0.13,
                        Sweep {
                            shift: Some(&|_| at(base + back)),
                            stretch: Some(&|t| js::max(0., 1. - js::abs(t - q) / 0.13)),
                            ..Default::default()
                        },
                    );
                }
            }
        }
    }
    fn door_side(&self, edge: f64, s: f64) {
        let &Self { b, st, fit, a, z, f, y, roof, ref gates, gold_line, arex_line, .. } = self;
        let at = |u: f64| edge + s * u;
        if let Some(bore) = fit.bore {
            self.lining(edge, s, bore);
        }
        if let Some((length, color, blocks)) = fit.blind {
            for o in [-1., 1.] {
                let e = if o < 0. { a } else { z };
                let q = e + o * length;
                let (lo, hi) = (js::min(e, q), js::max(e, q));
                let (key, tile) = if blocks { (Wall::Brick.material(), Wall::Brick.pitch() * 2.) } else { (Mat::CEMENT, 2.) };
                b.sweep(key, lo, hi, &[P3(at(0.1), -0.41, 0.7), P(at(0.1), y)], color, tile, 3.2);
                // A kerb along the foot, and the end of the wall facing the tunnel.
                let kerb = [P3(at(0.), -0.41, 0.6), P3(at(0.), f - 0.75, 0.9), P3(at(0.1), f - 0.75, 1.)];
                b.sweep(Mat::CEMENT, lo, hi, &kerb, tint(color, 0.8), 2., 3.2);
                b.box_(Mat::CEMENT, q - o * 0.15, at(0.5), (y - 0.41) / 2., 0.8, y + 0.41, 0.3, color);
            }
        }
        // The enamel leans out from the door heads up to the ceiling.
        let foot = f + 2.94;
        let lip = 1.02;
        let enamel = fit.lining.unwrap_or(0xb9bcbe);
        // The default lining is ribbed.
        let plain = fit.lining.is_some();
        if let Some(shell) = fit.shell {
            b.sweep(Mat::CEMENT, a, z, &[P3(at(0.16), foot - 0.02, 0.8), P(at(0.16), y)], shell, 2., 3.2);
            // Joints between the cast bays of the slab.
            for u in [-0.9, -2.3] {
                b.sweep(Mat::BASE, a, z, &[P(at(u) - 0.02, y - 0.006), P(at(u) + 0.02, y - 0.006)], tint(shell, 0.42), 1., 3.2);
            }
        }
        if !self.hall {
            b.sweep(Mat::LIGHT, a, z, &[P3(at(0.31), foot, 0.8), P3(at(0.42), foot + 0.1, 0.92), P3(at(lip), roof, 1.06)], enamel, 1., 3.2);
        }
        if plain && !self.hall {
            for d in self.marks(2.4, 0.) {
                b.rod(Mat::LIGHT, b.coord(d, at(0.44), foot + 0.1), b.coord(d, at(lip), roof - 0.01), 0.004, tint(enamel, 0.62), 0.02);
            }
        }
        if fit.row {
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(at(1.12), roof - 0.004), P(at(1.12), roof - 0.05), P(at(1.34), roof - 0.05), P(at(1.34), roof - 0.004)],
                0x8d9194,
                1.,
                3.2,
            );
            b.sweep(Mat::STRIP, a, z, &[P(at(1.15), roof - 0.054), P(at(1.31), roof - 0.054)], 0xfafcfa, 1., 3.2);
        }
        if !plain {
            for i in (1..9).map(f64::from) {
                let t = i / 9.;
                let u = 0.42 + (lip - 0.42) * t;
                let h = foot + 0.1 + (roof - foot - 0.1) * t;
                b.sweep(Mat::LIGHT, a, z, &[P(at(u + 0.004), h - 0.006), P(at(u + 0.018), h + 0.008)], 0x83878a, 1., 3.2);
            }
        }
        if let Some(slate) = fit.slate {
            b.sweep(GLOSS_PAVING, a, z, &[P(at(0.32), f + 0.006), P(at(1.62), f + 0.006)], slate, PAVING_PITCH, 3.2);
        }
        if fit.glow_door {
            b.sweep(Mat::STRIP, a, z, &[P(at(lip), roof - 0.012), P(at(lip + 0.26), roof - 0.012)], 0xf6f8f6, 1., 3.2);
        }
        if self.korail() {
            self.korail_row(edge, s);
        } else {
            self.door_pads(edge, s);
        }
        for &(u, kind, pitch) in fit.lights {
            if kind == Lamp::Spot && u > 0. && u < 1.7 {
                for d in self.marks(pitch, pitch / 2.) {
                    b.pole(Mat::STEEL, d, at(u), roof - 0.012, 0.105, 0.03, 0xd8dadb);
                    b.pole(Mat::LAMP, d, at(u), roof - 0.026, 0.078, 0.016, 0xfffaf0);
                }
            }
        }
    }

    /// Ceiling section across a side platform, before lights and openings.
    fn section(&self, width: f64) -> Vec<ProfilePoint> {
        let &Self { fit, f, roof, .. } = self;
        let lip = 1.02;
        let w = width;
        if fit.form == Some(Form::Vault) {
            let lo = 1.95;
            let hi = w - 1.2;
            let mut points = vec![[lip, roof, 1.02], [lo, roof, 0.95]];
            for i in (0..=12).map(f64::from) {
                let t = i / 12.;
                points.push([
                    lo + (hi - lo) * t,
                    roof + (if i > 0. && i < 12. { 0.1 } else { 0. }) + 0.92 * js::sin(PI * t),
                    1.24 - 0.46 * js::sin(PI * t),
                ]);
            }
            points.extend([[hi, roof, 0.95], [w, roof, 0.98]]);
            return points;
        }
        if fit.form == Some(Form::Fold) {
            return vec![
                [lip, roof, 1.08],
                [1.5, roof + 0.28, 0.86],
                [w - 2.2, roof + 0.28, 0.95],
                [w - 1.7, roof - 0.02, 1.12],
                [w - 1.05, roof - 0.02, 1.],
                [w - 1., roof + 0.34, 1.2],
                [w - 0.62, roof + 0.34, 0.9],
                [w, roof - 0.62, 1.05],
            ];
        }
        if fit.form == Some(Form::Slats) {
            return vec![
                [lip, roof, 1.04],
                [lip + 0.18, roof, 1.04],
                [lip + 0.19, roof + 0.42, 0.16],
                [lip + 1.86, roof + 0.42, 0.16],
                [lip + 1.87, roof, 0.95],
                [w, roof, 1.],
            ];
        }
        if fit.form == Some(Form::Arch) {
            return vec![
                [lip, roof, 1.04],
                [w * 0.5, roof, 0.95],
                [w - 1.5, roof, 1.],
                [w - 0.85, roof - 0.13, 1.1],
                [w - 0.4, roof - 0.44, 1.24],
                [w - 0.13, roof - 0.8, 1.4],
                [w - 0.03, f + 2.2, 1.5],
            ];
        }
        if fit.form == Some(Form::Round) {
            return vec![
                [lip, roof, 1.05],
                [w * 0.5, roof, 0.95],
                [w - 0.75, roof, 0.98],
                [w - 0.36, roof - 0.08, 0.96],
                [w - 0.1, roof - 0.32, 0.94],
                [w, roof - 0.7, 0.92],
            ];
        }
        if fit.form == Some(Form::Battens) {
            return vec![[lip, roof, 1.2], [w * 0.5, roof, 0.92], [w * 0.5 + 0.01, roof + 0.3, 0.5], [w, roof + 0.3, 0.5]];
        }
        vec![[lip, roof, 1.06], [w * 0.45, roof, 0.93], [w, roof, 1.03]]
    }

    fn aisle(&self, edge: f64, s: f64, width: f64) {
        let &Self { b, fit, a, z, f, y, mid, roof, end, joint, ref flights, .. } = self;
        let at = &|u: f64| edge + s * u;
        let x = at(width);
        let points = self.section(width);
        let well = flights[0][0];
        let open = width - 2.72;
        let ceiling = |lo: f64, hi: f64, from: f64, to: f64| {
            let part: Vec<_> = cut(&points, lo, hi).into_iter().map(|[u, h, k]| [at(u), h, k]).collect();
            b.sweep_with(
                Mat::LIGHT,
                js::min(from, to),
                js::max(from, to),
                &part,
                tint(fit.ceiling, 0.78),
                1.,
                0.8,
                Sweep { lum: Some(&|d, _, _| 0.96 - 0.05 * js::cos((d - mid) * PI / 1.6)), ..Default::default() },
            );
        };
        for [u, v] in self.outside() {
            ceiling(1.02, open, u, v);
        }
        let mut from = a;
        for [lo, hi] in self.openings(self.tall.and(fit.tall).map_or(1.35, |long| -long)) {
            if lo > from + 0.2 {
                ceiling(open, width, from, lo);
            }
            from = hi;
        }
        if z > from + 0.2 {
            ceiling(open, width, from, z);
        }
        if let Some(ends) = self.tall {
            self.tall_room(at, width, open, ends);
        }
        // The joints end beside the openings, clear of the people on the stairs.
        let wells = self.openings(1.35);
        for d in self.marks(1.2, 0.) {
            if self.in_tall(d, 0.) {
                continue;
            }
            let to = if wells.iter().any(|[lo, hi]| d > lo - 0.01 && d < hi + 0.01) { open } else { width };
            b.box_(
                Mat::LIGHT,
                d,
                at((1.05 + (if fit.form.is_some() { 1.7 } else { to })) / 2.),
                roof - 0.004,
                if fit.form.is_some() { 0.7 } else { to - 1.1 },
                0.008,
                0.01,
                0x74787b,
            );
        }
        if !fit.form.is_some() {
            for u in js::upto(2.2, open, 1.2) {
                for [l, r] in self.outside() {
                    b.sweep(Mat::LIGHT, l, r, &[P(at(u), roof - 0.005), P(at(u) + 0.012, roof - 0.005)], 0x7c8083, 1., 3.2);
                }
            }
        }
        if fit.form == Some(Form::Vault) {
            // Shallow arch ribs across the vault, in shade on one edge: 521, 30571.
            let arc = &points[2..points.len() - 2];
            let (lit, shade) = (tint(fit.ceiling, 0.98), tint(fit.ceiling, 0.47));
            for d in self.marks(1.7, 0.) {
                if self.in_well(d, 0.3) {
                    continue;
                }
                for i in (2..arc.len()).step_by(2) {
                    let (p, q) = (arc[i - 2], arc[i]);
                    let on = |o: f64, [u, h, _]: ProfilePoint, low: f64| b.coord(d + o, at(u), h - low);
                    b.quad(Mat::LIGHT, on(-0.05, p, 0.05), on(0.13, p, 0.05), on(0.13, q, 0.05), on(-0.05, q, 0.05), lit, 1.);
                    b.quad(Mat::LIGHT, on(-0.05, p, 0.05), on(-0.05, p, -0.03), on(-0.05, q, -0.03), on(-0.05, q, 0.05), shade, 1.);
                }
            }
        }
        if !fit.lower {
            self.wall_face(x, -s, width);
        }
        if fit.form == Some(Form::Fold) && !WEB_LOOK {
            self.folds(x, -s);
        }
        if fit.form == Some(Form::Slats) {
            for u in js::upto(1.24, 2.86, 0.17) {
                b.sweep(
                    Mat::LIGHT,
                    a,
                    z,
                    &[P3(at(u), roof + 0.12, 0.5), P(at(u), roof - 0.01), P(at(u + 0.05), roof - 0.01), P3(at(u + 0.05), roof + 0.12, 0.5)],
                    0x3a3d42,
                    1.,
                    3.2,
                );
            }
        }
        if fit.form == Some(Form::Battens) {
            // They stop at the stair well, which lies on the side of `end`.
            let edge = js::min(z, js::max(a, well));
            let (from, to) = if end > 0. { (a, edge) } else { (edge, z) };
            for u in js::upto(width * 0.5 + 0.12, width - 0.05, 0.2) {
                b.sweep(
                    Mat::LIGHT,
                    from,
                    to,
                    &[P3(at(u), roof + 0.12, 0.7), P(at(u), roof), P(at(u + 0.09), roof), P3(at(u + 0.09), roof + 0.12, 0.7)],
                    0xaaa9a4,
                    1.,
                    3.2,
                );
            }
        }
        self.crossings(at, 1.05, width - 0.03);
        self.fittings(at, width);
        if (self.gold_line || self.arex_line) && !WEB_LOOK {
            let post = fit.columns.as_ref().map_or(99., |c| c.u);
            self.overhead([edge, x], s, &points, post);
        }
        if let Some((timber, long)) = fit.timber {
            for &[q, e, _] in flights {
                let (lo, hi) = (js::min(q - e * long, q + e * 1.3), js::max(q - e * long, q + e * 1.3));
                for u in js::upto(width - 2.7, width - 0.06, 0.2) {
                    b.sweep(
                        Mat::LIGHT,
                        js::max(a, lo),
                        js::min(z, hi),
                        &[
                            P3(at(u), roof, 0.25),
                            P3(at(u), roof - 0.16, 0.4),
                            P(at(u), roof - 0.16),
                            P(at(u + 0.08), roof - 0.16),
                            P3(at(u + 0.08), roof - 0.16, 0.4),
                            P3(at(u + 0.08), roof, 0.25),
                        ],
                        timber,
                        1.,
                        3.2,
                    );
                }
            }
        }
        for &flight in flights {
            self.descent(at, width, flight);
            self.core_foot(at, width, flight);
            self.exit_corner(at, width, flight);
        }
        self.furniture(at, x, s, well);
        if let Some((color, panel)) = fit.ribs {
            self.ribs(at, width, color, panel);
        }
        if fit.smoke {
            for [well, e, _] in flights {
                smoke_glass(b, well - e * 2.3, at, 1.1, width - 0.04, roof);
            }
        }
        if fit.guide {
            for &flight in flights {
                self.guide(at, width, flight);
            }
        }
        self.inlay(at, width, 1.9, width - 0.3);
        if let Some(columns) = &fit.columns {
            for (i, d) in self.marks(columns.pitch, columns.pitch / 2.).into_iter().enumerate() {
                let i = i as f64;
                let near = self.in_well(d, columns.pitch + 1.2);
                if !self.in_well(d, 1.2) && (near || !columns.sparse) {
                    self.column(columns, d, at(columns.u), i, s, near);
                }
            }
        }
        // Panels, a grey door and a green lamp on the plain end of the platform.
        let back = if end > 0. { a } else { z };
        let q = back + end * 0.2;
        self.clad(q, at((width + 0.3) / 2.), (f + y) / 2., [width - 0.3, y - f, 0.05], fit.wall, 1.56);
        let shut = if fit.wells.is_some() { width } else { open };
        self.clad((if end > 0. { z } else { a }) - end * 0.2, at(shut / 2. + 0.15), (f + y) / 2., [shut - 0.3, y - f, 0.05], fit.wall, 1.56);
        for h in [0.86, 1.75, 2.62] {
            b.box_(Mat::BASE, q + end * 0.03, at((width + 0.3) / 2.), f + h, width - 0.3, 0.012, 0.012, joint);
        }
        b.box_(Mat::PAINT, q + end * 0.04, at(width * 0.56), f + 1.06, 1.02, 2.12, 0.05, tint(0xbcc2c2, 1.14));
        b.box_(Mat::LIGHT, q + end * 0.06, at(width * 0.56), f + 2.34, 0.36, 0.17, 0.05, 0x42a874);
    }

    /// Louvres, loudspeakers, detectors and cameras: 405, 519 to 524 and 6400 on
    /// the Goldline, 971 on the airport railway. How far apart is an estimate.
    fn overhead(&self, [edge, back]: [f64; 2], s: f64, points: &[ProfilePoint], post: f64) {
        let &Self { b, st, fit, a, z, mid, roof, gold_line, .. } = self;
        let width = js::abs(back - edge);
        let level = |x: f64| {
            let u = (x - edge) * s;
            points.windows(2).find(|p| u >= p[0][0] && u <= p[1][0]).map_or(roof, |p| {
                let long = p[1][0] - p[0][0];
                p[0][1] + (p[1][1] - p[0][1]) * if long > 0. { (u - p[0][0]) / long } else { 0. }
            })
        };
        // Lamps this near the doors are not drawn.
        let lamps: Vec<f64> = fit
            .lights
            .iter()
            .filter(|&&(row, kind, _)| kind != Lamp::Cross && !(kind == Lamp::Spot && (0. ..1.7).contains(&row)))
            .map(|&(row, ..)| edge + s * if row < 0. { width + row } else { row })
            .collect();
        // Slats, battens and the curve of a vault have nothing hanging from them.
        let bare = match fit.form {
            Some(Form::Slats) => [1.1, 3.],
            Some(Form::Battens) => [width * 0.5, width],
            Some(Form::Vault) => [1.95, width - 1.2],
            _ => [0., 0.],
        };
        // Those that lie across the platform leave room between them.
        let crossed = |d: f64, u: f64, m: f64| {
            fit.lights.iter().filter(|l| l.1 == Lamp::Cross).any(|&(row, _, pitch)| {
                let row = if row < 0. { width + row } else { row };
                let away = js::abs(d - mid - pitch / 2. - js::round((d - mid) / pitch - 0.5) * pitch);
                js::abs(u - row) < 0.68 + m && away < 0.18 + m
            })
        };
        let aisle = Aisle {
            a,
            z,
            centre: mid,
            edge,
            back,
            s: -s,
            rim: 1.05,
            post,
            lamps: &lamps,
            pitch: 0.1,
            vented: !gold_line,
            spots: false,
            eye: eye_of(&b.course.line.code, &st.stop.code),
            whole: None,
        };
        ceiling_props(b, &aisle, level, |d, x, m| {
            let u = (x - edge) * s;
            crossed(d, u, m) || u < 1.05 + m || u > width - m || u > bare[0] - m && u < bare[1] + m || self.in_tall(d, m + 0.2) || u > width - 2.75 - m && self.in_well(d, 1.4 + m)
        });
    }

    /// Panelled room in front of the flight, open to the slab of the hall, with
    /// round floodlights on its walls. Gimpo Airport, photos 6390, 41332, 41473
    /// and 43647. The real room is taller still.
    fn tall_room(&self, at: At, width: f64, open: f64, [lo, hi]: [f64; 2]) {
        let &Self { b, fit, y, roof, end: e, white, joint, .. } = self;
        let lid = y - 0.05;
        let (mouth, back) = if e > 0. { (lo, hi) } else { (hi, lo) };
        let rib = 0.5;
        let [length, course] = fit.panel;
        b.sweep(Mat::LIGHT, lo, hi, &[P(at(1.02), lid), P(at(width), lid)], tint(fit.ceiling, 0.8), 1., 0.8);
        // Wall above the enamel over the doors, and above the platform wall.
        let sides = [(1.03, 1.), (width - 0.014, -1.)];
        for (u, k) in sides {
            b.sweep(Mat::PAINT, lo, hi, &[P(at(u), roof - 0.01), P(at(u), lid)], white, 1.02, 1.8);
            let on = at(u + k * 0.006);
            for h in js::upto(roof + course, lid, course) {
                b.sweep(Mat::BASE, lo, hi, &[P(on, h - 0.006), P(on, h + 0.006)], joint, 1., 3.2);
            }
            for d in self.marks(length, 0.) {
                if self.in_tall(d, 0.) {
                    b.box_(Mat::BASE, d, on, (roof + lid) / 2., 0.01, lid - roof, 0.012, joint);
                }
            }
        }
        // The low ceiling ends in a rounded edge below a panelled front.
        let p = |u: f64, t: f64| b.coord(mouth - e * (rib - rib * js::sin(t)), at(u), roof + rib - rib * js::cos(t));
        for i in (0..6).map(f64::from) {
            let (t, v) = (i * HALF / 6., (i + 1.) * HALF / 6.);
            b.quad(Mat::PAINT, p(1.02, t), p(width, t), p(width, v), p(1.02, v), tint(fit.wall, 1.2 + 0.13 * i), 1.);
        }
        let (middle, high) = (at((1.02 + width) / 2.), (roof + rib + lid) / 2.);
        b.box_(Mat::PAINT, mouth, middle, high, width - 1.02, lid - roof - rib, 0.03, white);
        for u in js::upto(1.02 + length, width, length) {
            b.box_(Mat::PAINT, mouth + e * 0.018, at(u), high, 0.012, lid - roof - rib, 0.01, joint);
        }
        b.box_(Mat::PAINT, mouth + e * 0.018, middle, roof + rib + 0.01, width - 1.02, 0.014, 0.01, joint);
        // Above the walkway beside the flight.
        b.box_(Mat::PAINT, back, at((1.02 + open) / 2.), (roof + lid) / 2., open - 1.02, lid - roof, 0.03, white);
        for d in [mouth + e * 1.1, back - e * 1.6] {
            for (u, k) in sides {
                let p = |o: f64| b.coord(d, at(u + k * o), roof + 0.55);
                b.rod(Mat::STEEL, b.coord(d, at(u), roof + 0.55), p(0.2), 0.03, 0xaeb2b4, 0.);
                b.rod(Mat::BASE, p(0.18), p(0.3), 0.17, 0xc6cacc, 0.);
                b.rod(Mat::LAMP, p(0.3), p(0.31), 0.15, 0xffffff, 0.);
            }
        }
    }

    /// Upright name plate. Its arrow follows the train on the side it faces.
    fn plate(&self, d: f64, x: f64, s: f64) {
        let &Self { b, f, st, labels, .. } = self;
        b.box_(Mat::STEEL, d, x + s * 0.025, f + 1.62, 0.05, 1.26, 0.94, 0xb4b8ba);
        let plate = if s == -st.side { labels.pole } else { labels.far_pole };
        b.face(plate, d, x + s * (0.056 + b.print_gap(d)), f + 1.62, 0.88, 1.2, s * HALF, WHITE, 0.);
    }

    fn fittings(&self, at: At, width: f64) {
        let &Self { b, fit, a, z, roof, ref flights, .. } = self;
        let [well, e, _] = flights[0];
        let slim = super::ka_airport::slim_tubes(b, &self.st.stop.code);
        for &(row, kind, pitch) in fit.lights {
            let u = if row < 0. { width + row } else { row };
            if kind == Lamp::Spot && u < 1.7 {
                continue;
            }
            let level = roof
                + (if fit.form == Some(Form::Fold) && u < width - 2. {
                    0.28
                } else if fit.form == Some(Form::Slats) && u < 2.8 {
                    0.1
                } else if fit.form == Some(Form::Battens) && u > width * 0.5 {
                    0.02
                } else {
                    0.
                });
            let clear = |d: f64| u < width - 2.8 || !self.in_well(d, -0.9);
            if kind == Lamp::Line {
                let from = if e > 0. { a } else { z };
                let last = if fit.wells.is_some() || u < width - 2.8 { if e > 0. { z } else { a } } else { well + e * 0.8 };
                b.sweep(
                    Mat::STRIP,
                    js::max(a, js::min(from, last)),
                    js::min(z, js::max(from, last)),
                    &[P(at(u - 0.09), level - 0.012), P(at(u + 0.09), level - 0.012)],
                    0xf8faf8,
                    1.,
                    3.2,
                );
                continue;
            }
            for d in self.marks(pitch, pitch / 2.) {
                if !clear(d) || self.in_tall(d, 0.3) {
                    continue;
                }
                if kind == Lamp::Spot {
                    b.pole(Mat::LAMP, d, at(u), level - 0.02, 0.08, 0.02, 0xfffaf0);
                    continue;
                }
                let [w, l] = if kind == Lamp::Panel {
                    [0.58, 0.58]
                } else if kind == Lamp::Cross && slim {
                    [1.2, 0.09]
                } else if kind == Lamp::Cross {
                    [1.16, 0.26]
                } else {
                    [0.24, 1.16]
                };
                b.box_(Mat::LIGHT, d, at(u), level - 0.008, w + 0.06, 0.02, l + 0.06, 0x9fa3a5);
                b.box_(Mat::STRIP, d, at(u), level - 0.02, w, 0.014, l, 0xfafcfa);
            }
        }
    }

    /// Slabs of speckled granite between the joints, the foot in the colour of
    /// `dado`. The grain does not line up from one course to the next.
    fn slabs(&self, x: f64, top: f64) {
        let &Self { b, fit, a, z, f, .. } = self;
        let [length, course] = fit.panel;
        let mut cuts = vec![a];
        cuts.extend(self.marks(length, 0.).into_iter().filter(|d| *d > a + 0.01 && *d < z - 0.01));
        cuts.push(z);
        // The light falls off towards the floor as on the plain wall behind.
        let light = |h: f64| if h < 1.5 { 0.78 + 0.28 * h / 1.5 } else { 1.06 + 0.06 * (h - 1.5) / js::max(top - f - 1.5, 0.1) };
        let (foot, low) = fit.dado.unwrap_or((0., fit.wall));
        for (row, h) in js::upto(fit.skirt, top - f, course).enumerate() {
            let high = js::min(h + course, top - f);
            let split = js::min(js::max(foot, h), high);
            for (from, to, color) in [(h, split, low), (split, high, fit.wall)] {
                if to - from < 0.004 {
                    continue;
                }
                let points = [P3(x, f + from, light(from)), P3(x, f + to, light(to))];
                for (i, pair) in cuts.windows(2).enumerate() {
                    let shade = 1. + ((i * 37 + row * 59 + i * row * 5) % 7) as f64 * 0.016 - 0.048;
                    let origin = Sweep { uv_origin: a - row as f64 * 0.57, ..Sweep::default() };
                    b.sweep_with(WALL_GRAIN, pair[0], pair[1], &points, tint(color, 1.98 * GRAIN_LIGHT * shade), GRAIN_PITCH, 3.2, origin);
                }
            }
        }
    }
    /// A thin upright panel of the wall stone round the stairs. The picture of
    /// the grain would be stretched over a box, so the stone lies on its faces.
    fn clad(&self, d: f64, x: f64, y: f64, [w, h, l]: [f64; 3], color: u32, light: f64) {
        let &Self { b, fit, .. } = self;
        b.box_(Mat::PAINT, d, x, y, w, h, l, tint(color, light));
        if !fit.grain {
            return;
        }
        let color = tint(color, light * GRAIN_LIGHT);
        let (low, high) = (y - h / 2., y + h / 2.);
        for k in [-1., 1.] {
            let p = |t: f64, h: f64| {
                if w < l { b.coord(d + t * l / 2., x + k * (w / 2. + 0.003), h) } else { b.coord(d + k * (l / 2. + 0.003), x + t * w / 2., h) }
            };
            b.quad(WALL_GRAIN, p(-1., low), p(1., low), p(1., high), p(-1., high), color, GRAIN_PITCH);
        }
    }
    /// White sheets folded out of the top of the wall, one to a bay. Each is deep
    /// at the end away from the stairs and runs back into the wall: photos 520,
    /// 32866 and 30567. The depths and the bay are estimates.
    fn folds(&self, x: f64, s: f64) {
        const BAY: f64 = 2.4;
        let &Self { b, fit, f, end, z, .. } = self;
        for d in self.marks(BAY, 0.) {
            if d + BAY > z - 0.2 || self.in_well(d, 0.3) || self.in_well(d + BAY, 0.3) || self.in_tall(d, BAY) {
                continue;
            }
            let (near, far) = if end > 0. { (d + 0.02, d + BAY - 0.02) } else { (d + BAY - 0.02, d + 0.02) };
            let at = |t: f64, out: f64, h: f64| b.coord(t, x + s * out, f + h);
            // Foot on the wall, the folded edge and the top, at either end.
            let [foot, edge, top] = [at(near, 0.01, 2.27), at(near, 0.52, 2.52), at(near, 0.3, 3.)];
            let [low, fold, high] = [at(far, 0.01, 2.34), at(far, 0.1, 2.56), at(far, 0.08, 3.)];
            let shade = |k: f64| tint(fit.wall, 1.98 * k);
            b.quad(Mat::PAINT, foot, low, fold, edge, shade(0.62), 1.);
            b.quad(Mat::PAINT, edge, fold, high, top, shade(1.), 1.);
            // The open end shows the side of the sheet.
            b.quad(Mat::PAINT, foot, edge, top, at(near, 0.01, 3.), shade(0.8), 1.);
        }
    }

    fn wall_face(&self, x: f64, s: f64, width: f64) {
        let &Self { b, fit, labels, a, z, f, y, roof, dir, gold_line, white, joint, .. } = self;
        let (key, tile) = match fit.tile {
            _ if fit.ribbed => (ROOF_DECK, 0.8),
            Some(wall) => (wall.material(), wall.pitch()),
            None => (Mat::PAINT, 1.8),
        };
        let top = if fit.form == Some(Form::Fold) {
            roof - 0.62
        } else if fit.form == Some(Form::Battens) {
            roof + 0.3
        } else if fit.form == Some(Form::Arch) {
            f + 2.2
        } else if fit.form == Some(Form::Round) {
            roof - 0.68
        } else {
            roof
        };
        b.sweep(
            key,
            a,
            z,
            &[P3(x, -0.41, 0.2), P3(x, f, 0.78), P3(x, f + 1.5, 1.06), P3(x, top, 1.12), P3(x, y, 0.3)],
            match fit.tile {
                Some(Wall::Clay | Wall::Herringbone) => geom::color(0xffffff),
                Some(_) => tint(fit.wall, 1.5),
                None => white,
            },
            tile,
            3.2,
        );
        let face = x + s * 0.012;
        let [length, course] = fit.panel;
        b.sweep(Mat::GRANITE, a, z, &[P(x + s * 0.022, f), P(x + s * 0.022, f + fit.skirt)], 0x2b2d30, 1., 3.2);
        if fit.grain {
            self.slabs(x + s * 0.005, top);
        }
        if fit.escape {
            let (low, high) = (f + fit.skirt, f + fit.skirt + 0.075);
            b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.024, low), P(x + s * 0.024, high)], tint(0xe3da9c, 1.6), 1., 3.2);
            for d in self.marks(0.8, 0.4) {
                let away = |q: f64| js::abs(q - d);
                let Some(foot) = self.flights.iter().map(|w| w[0]).reduce(|p, q| if away(q) < away(p) { q } else { p }) else { break };
                let e = if foot > d { 1. } else { -1. };
                let p = |o: f64, h: f64| b.coord(d + e * o, x + s * 0.027, (low + high) / 2. + h);
                b.quad(Mat::PAINT, p(-0.07, -0.007), p(0.03, -0.007), p(0.03, 0.007), p(-0.07, 0.007), 0x1d5a34, 1.);
                b.quad(Mat::PAINT, p(0.02, -0.026), p(0.07, 0.), p(0.07, 0.), p(0.02, 0.026), 0x1d5a34, 1.);
            }
        }
        if let Some((h, color)) = fit.dado.filter(|_| !fit.grain) {
            b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.006, f + fit.skirt), P(x + s * 0.006, f + h)], tint(color, 1.98), 1., 3.2);
        }
        if let Some((h, color)) = fit.vents {
            let low = top - h;
            b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.016, low), P(x + s * 0.016, top - 0.03)], tint(color, 0.95), 1., 3.2);
            for i in (1..5).map(f64::from) {
                let up = low + h * i / 5.;
                b.sweep(Mat::STEEL, a, z, &[P(x + s * 0.018, up), P(x + s * 0.045, up + 0.02)], color, 1., 3.2);
            }
            for d in self.marks(length, 0.) {
                b.box_(Mat::PAINT, d, x + s * 0.03, low + h / 2., 0.04, h, 0.12, tint(fit.wall, 1.6));
            }
        }
        if let Some(second) = fit.second {
            for d in self.marks(length * 2., 0.) {
                b.box_(Mat::PAINT, d + length / 2., x + s * 0.006, (f + top) / 2., 0.01, top - f, length, tint(second, 1.98));
            }
        }
        if let Some(Stripe { width, pitch, color, caps: [cap, low] }) = fit.stripe {
            for d in self.marks(pitch, pitch / 2.) {
                if fit.tile == Some(Wall::Square) {
                    let points = [P(x + s * 0.012, f + fit.skirt), P(x + s * 0.012, top)];
                    b.sweep(Wall::Square.material(), d - width / 2., d + width / 2., &points, tint(color, 1.5), Wall::Square.pitch(), 3.2);
                    continue;
                }
                b.box_(Mat::PAINT, d, x + s * 0.006, (f + top) / 2., 0.01, top - f, width, tint(color, 1.98));
                b.box_(Mat::PAINT, d, x + s * 0.009, f + 2.94, 0.01, 0.6, width, tint(cap, 1.98));
                b.box_(Mat::PAINT, d, x + s * 0.009, f + 2.53, 0.01, 0.24, width, tint(low, 1.98));
            }
        }
        if fit.form == Some(Form::Arch) {
            // Fluted grey band under the lit cove, level with the name boards.
            b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.02, f + 1.62), P(x + s * 0.02, f + 2.18)], tint(0x8d9194, 1.02), 1., 3.2);
            for h in js::upto(1.66, 2.16, 0.075) {
                b.sweep(Mat::BASE, a, z, &[P(x + s * 0.05, f + h), P(x + s * 0.05, f + h + 0.03)], 0x5f6367, 1., 3.2);
            }
            b.sweep(Mat::STRIP, a, z, &[P(x + s * 0.03, f + 2.19), P(x + s * 0.12, f + 2.19)], 0xf4f7f4, 1., 3.2);
        }
        if fit.form == Some(Form::Round) && fit.pilaster != Pilaster::None {
            let flat = if let Pilaster::Flat(color) = fit.pilaster { Some(color) } else { None };
            for d in if flat.is_some() { self.marks(8., 4.) } else { self.marks(7.2, 0.) } {
                // Charcoal bands run up the wall and over the ceiling. Pilasters end with the curve.
                if self.in_well(d, 0.4) {
                    continue;
                }
                let across = |u: f64| x + s * u;
                let shade = flat.map_or(geom::color(0x55585c), |c| tint(c, 1.8));
                b.box_(Mat::PAINT, d, across(0.012), (f + top) / 2., 0.024, top - f, 0.34, shade);
                let section = self.section(width);
                let arc: Vec<_> = section[2..].iter().map(|&[u, h, _]| b.coord(d, across(width - u + 0.012), h - 0.012)).collect();
                for pair in arc.windows(2) {
                    b.rod(Mat::LIGHT, pair[0], pair[1], 0.006, flat.unwrap_or(0x4c4f53), 0.34);
                }
                if flat.is_some() {
                    continue;
                }
                let near = section[1][0];
                b.box_(
                    Mat::LIGHT,
                    d,
                    across((width - near + width - 1.4) / 2. + 0.01),
                    roof - 0.012,
                    width - 1.4 - (width - near) + 0.02,
                    0.012,
                    0.34,
                    0x4c4f53,
                );
            }
        }
        if fit.form == Some(Form::Round) && fit.pilaster == Pilaster::None {
            // The upright joints follow the bend up to the flat ceiling.
            let section = self.section(width);
            let flat = section.len() - 4;
            for d in self.marks(length, 0.) {
                if self.in_well(d, 0.1) {
                    continue;
                }
                let bend: Vec<_> = section[flat..].iter().map(|&[u, h, _]| b.coord(d, x + s * (width - u + 0.006), h - 0.006)).collect();
                for pair in bend.windows(2) {
                    b.rod(Mat::BASE, pair[0], pair[1], 0.004, joint, 0.012);
                }
            }
            for (u, h) in [(0.75, roof - 0.008), (0.014, roof - 0.7)] {
                b.sweep(Mat::BASE, a, z, &[P(x + s * u, h), P(x + s * (u + 0.004), h + 0.012)], joint, 1., 3.2);
            }
        }
        for &(h, size, color) in fit.bands {
            // Coloured courses are laid in the same small tiles below the printed strip.
            let points = [P(x + s * 0.018, f + h - size / 2.), P(x + s * 0.018, f + h + size / 2.)];
            if let Some(tile @ (Wall::Square | Wall::Upright)) = fit.tile
                && h < 2.7
            {
                b.sweep(tile.material(), a, z, &points, tint(color, 1.5), tile.pitch(), 3.2);
            } else {
                b.sweep(Mat::PAINT, a, z, &points, tint(color, 1.8), 1., 3.2);
            }
        }
        for (row, h) in js::upto(fit.skirt, top - f, course).enumerate() {
            if fit.ribbed || fit.tile.is_some() {
                break;
            }
            if row > 0 {
                b.sweep(Mat::BASE, a, z, &[P(face, f + h - 0.006), P(face, f + h + 0.006)], joint, 1., 3.2);
            }
            let high = js::min(course, top - f - h);
            if fit.bond || row == 0 {
                for d in self.marks(length, if fit.bond && row % 2 != 0 { length / 2. } else { 0. }) {
                    b.box_(
                        Mat::BASE,
                        d,
                        face,
                        if fit.bond { f + h + high / 2. } else { (f + fit.skirt + top) / 2. },
                        0.01,
                        if fit.bond { high } else { top - f - fit.skirt },
                        0.012,
                        joint,
                    );
                }
            }
        }
        if fit.glow_wall {
            for [u, v] in self.outside() {
                b.sweep(Mat::STRIP, u, v, &[P(x + s * 0.02, top - 0.2), P(x + s * 0.02, top - 0.13)], 0xf4f7f4, 1., 3.2);
            }
        }
        // Eight metres apart they are flush slabs under the amber course and the
        // name boards, as at Guryong.
        if let Some([wide, 8.]) = fit.strips {
            for d in self.marks(8., 0.) {
                for (u, v) in [(f, f + 1.71), (f + 2.05, top)] {
                    b.box_(self.stone, d, x + s * 0.008, (u + v) / 2., 0.016, v - u, wide, 0x26282b);
                }
            }
        } else if let Some([wide, pitch]) = fit.strips {
            for d in self.marks(pitch, pitch / 2.) {
                b.box_(Mat::PAINT, d, x + s * 0.03, (f + top) / 2., 0.06, top - f, wide, fit.strip_color.unwrap_or(0x33363b));
                if fit.strip_color.is_some() {
                    continue;
                }
                for i in (0..5).map(f64::from) {
                    b.box_(Mat::RUBBER, d + (i - 2.) * wide / 5., x + s * 0.066, (f + top) / 2., 0.02, top - f, 0.05, 0x1d1f22);
                }
            }
        }
        if fit.frames {
            // A row of small pictures under the ceiling and loose groups below it.
            // Photos 523, 6714 and 6718. The pictures themselves are not copied.
            let shades = [0x2f3a44, 0x51606b, 0x3b3029, 0x6d7f86, 0x28332d, 0x7a6a55];
            for (n, d) in self.marks(9.4, 1.2).into_iter().enumerate() {
                if self.in_well(d, 3.) {
                    continue;
                }
                for i in 0..14 {
                    let k = i as f64;
                    let h = 2.5 - 0.1 * js::sin(k * 0.45 + n as f64);
                    b.box_(Mat::PAINT, d - 2.1 + k * 0.32, x + s * 0.02, f + h, 0.02, 0.2, 0.13, shades[(i + n) % 6]);
                }
                for i in 0..7 {
                    let h = if i % 2 > 0 { 1.95 } else { 2.12 };
                    let low = if i > 3 { 0.42 } else { 0. };
                    b.box_(Mat::PAINT, d - 2.4 + i as f64 * 0.42, x + s * 0.02, f + h - low, 0.02, 0.27, 0.19, shades[(i * 2 + n) % 6]);
                }
            }
        }
        // Timber screens and the lit name boards, facing the doors.
        if !gold_line {
            self.airport(x, s);
            return;
        }
        for d in self.marks(9.4, 4.7 * dir) {
            let h = f + 1.62;
            if fit.niche {
                b.box_(Mat::LAMP, d, x + s * 0.02, f + 1.32, 0.02, 2.5, 3.3, 0x9a5b1d);
                b.box_(Mat::PAINT, d, x + s * 0.045, f + 1.32, 0.05, 2.44, 3.1, if fit.plate_bench && self.st.stop.code == "G105" { tint(0xd6bd8f, 1.25) } else { tint(0xa98d5e, 1.05) });
                for o in [-0.78, 0.78] {
                    b.box_(Mat::BASE, d + o, x + s * 0.072, f + 1.32, 0.006, 2.44, 0.01, 0x5d4a2c);
                }
                if fit.plate_bench {
                    // Geolpo Bukbyeon (53820) and Sau (35417).
                    b.box_(Mat::STEEL, d, x + s * 0.29, f + 0.435, 0.44, 0.03, 3.06, 0xb4b2ae);
                    b.box_(Mat::BASE, d, x + s * 0.27, f + 0.22, 0.38, 0.4, 3., tint(0xb4b3b0, 1.5));
                    let front = |o: f64| b.coord(d + o, x + s * 0.5, f + 0.4);
                    b.rod(Mat::STEEL, front(-1.53), front(1.53), 0.05, tint(0xc4c3c0, 1.5), 0.);
                    for o in [-0.8, 0., 0.8] {
                        b.box_(Mat::STEEL, d + o, x + s * 0.3, f + 0.54, 0.27, 0.022, 0.022, 0xd2d3d3);
                        for q in [0.175, 0.425] {
                            b.box_(Mat::STEEL, d + o, x + s * q, f + 0.495, 0.022, 0.09, 0.022, 0xd2d3d3);
                        }
                    }
                    b.face(Mat::SHADOW, d, x + s * 0.3, f + 0.026, 0.9, 3.5, 0., 0xffffff, -HALF);
                }
            }
            b.box_(Mat::PAINT, d, x + s * 0.09, h, 0.07, 0.74, 1.42, 0x55472d);
            b.face(labels.name_for(s < 0.), d, x + s * (0.13 + b.print_gap(d)), h, 1.34, 0.66, s * HALF, WHITE, 0.);
        }
        if width < 3. {
            return;
        }
        // Fire cabinet, notice cases and an emergency telephone between them.
        for (k, d) in self.marks(9.4, 0.).into_iter().enumerate() {
            let k = k as f64;
            let h = f + 1.35;
            if !WEB_LOOK {
                if k % 2. != 0. {
                    hydrant(b, d, x, s, f);
                } else {
                    telephone(b, d - 0.7, x, s, f);
                    notice(b, d + 0.5, x, s, f);
                }
                continue;
            }
            if k % 2. != 0. {
                b.box_(Mat::STEEL, d, x + s * 0.03, f + 0.95, 0.06, 1.3, 0.92, 0xc6c8c8);
                b.box_(Mat::RED, d + 0.28, x + s * 0.05, f + 2.02, 0.08, 0.09, 0.09, 0x9c2a22);
            } else {
                b.box_(Mat::PAINT, d, x + s * 0.045, h, 0.09, 1.86, 1.7, 0x3a3e44);
                for o in [-0.4, 0.4] {
                    b.box_(Mat::LIGHT, d + o, x + s * 0.095, h + 0.12, 0.014, 1.1, 0.7, 0xaeb4b6);
                }
                b.box_(Mat::LIGHT, d, x + s * 0.095, h + 0.8, 0.014, 0.09, 0.5, 0xb9912f);
            }
        }
    }

    fn inlay(&self, at: At, width: f64, from: f64, to: f64) {
        let &Self { b, fit, a, z, f, stone, .. } = self;
        let Some((kind, color)) = fit.inlay else {
            return;
        };
        let middle = (from + to) / 2.;
        if kind == Inlay::Bands {
            for d in self.marks(4.2, 0.) {
                b.box_(stone, d, at(middle), f + 0.004, to - from, 0.007, 0.42, color);
            }
            b.sweep(stone, a, z, &[P(at(width - 0.36), f + 0.005), P(at(width - 0.02), f + 0.005)], color, 1., 3.2);
            return;
        }
        if kind == Inlay::Long {
            // One bar in line with every column, across the aisle behind it
            // (#407, #960, #994, #1002, #579, #581). Migeum has them without
            // columns (#961). Lengths are estimates from the columns.
            let (pitch, first, last) = match &fit.columns {
                _ if from < 0. => (9.6, middle - 1.25, middle + 1.25),
                Some(c) => (c.pitch, c.u + c.r + 0.45, width - 0.3),
                None => (9.6, width - 3.2, width - 0.7),
            };
            for d in self.marks(pitch, pitch / 2.) {
                if !self.in_well(d, 2.) {
                    b.box_(stone, d, at((first + last) / 2.), f + 0.004, last - first, 0.007, 0.2, color);
                }
            }
            return;
        }
        if kind == Inlay::Hoops {
            // Moran (#87): grey granite in the shape of a U, open to the doors.
            // The spacing is an estimate.
            for d in self.marks(7.2, 1.8) {
                if self.in_well(d, 1.8) {
                    continue;
                }
                for o in [-1.2, 1.2] {
                    b.box_(stone, d + o, at(middle), f + 0.004, to - from, 0.007, 0.6, color);
                }
                b.box_(stone, d, at(to - 0.3), f + 0.004, 0.6, 0.007, 1.8, color);
            }
            return;
        }
        if kind == Inlay::Stagger {
            // Photos 24887, 18826 and 19681. The spacing is an estimate.
            for (i, d) in self.marks(2.4, 0.).into_iter().enumerate() {
                let (u, v, c) = if i % 2 == 0 { (from, js::min(to, width * 0.72), color) } else { (js::min(to, width * 0.52), to, 0x5a5a5b) };
                if v - u > 0.3 {
                    b.box_(stone, d, at((u + v) / 2.), f + 0.004, v - u, 0.007, 0.42, c);
                }
            }
            return;
        }
        let slab = |d: f64, u: f64, w: f64, l: f64, c: u32| {
            if u - w / 2. > from - 0.05 && u + w / 2. < to + 0.05 {
                b.box_(stone, d, at(u), f + 0.004, w, 0.007, l, c);
            }
        };
        let numbered = |pitch: f64| self.marks(pitch, 0.).into_iter().enumerate().map(|(i, d)| (i as f64, d));
        match kind {
            Inlay::Weave => {
                // Dark slabs laid crosswise and lengthwise in turn.
                for (i, d) in numbered(1.8) {
                    for j in (0..6).map(f64::from) {
                        let u = from + 0.6 + j * 1.2;
                        if (i + j) % 2. != 0. {
                            slab(d, u, 1.16, 0.58, color);
                            slab(d + 0.6, u + 0.3, 0.56, 0.56, 0x8f8c88);
                        } else {
                            slab(d + 0.9, u, 0.58, 1.16, color);
                        }
                    }
                }
                return;
            }
            Inlay::Lines => {
                // Thin slate courses across the platform. On the island of Incheon they
                // are two slabs long and stop short of the middle (photographs 383,
                // 27991 and 42226).
                let island = from < 0.;
                let parts = if island { vec![[from, from + 2.3], [to - 2.3, to]] } else { vec![[from, to]] };
                for d in self.marks(1.8, 0.) {
                    if !island && self.in_well(d, 0.1) {
                        continue;
                    }
                    for &[lo, hi] in &parts {
                        b.box_(stone, d, at((lo + hi) / 2.), f + 0.004, hi - lo, 0.007, 0.16, color);
                    }
                }
                return;
            }
            Inlay::Frames => {
                // Hanti, photographs 941 and 2069 laid flat: a dark course right across
                // every eight slabs, and between two of them a dark frame, open at one
                // corner, round three by three slabs with rose ones among them.
                let size = js::min(0.6, (to - from - 0.45) / 7.);
                let near = from + 0.45;
                b.sweep(stone, a, z, &[P(at(from - 0.05), f + 0.004), P(at(near), f + 0.004)], color, 1., 3.2);
                let piece = |d: f64, column: f64, wide: f64, long: f64, c: u32| {
                    b.box_(stone, d, at(near + (column + wide / 2.) * size), f + 0.004, wide * size - 0.006, 0.007, long * size - 0.006, c);
                };
                for d in self.marks(size * 8., 0.) {
                    let row = |i: f64| d + (i - 3.5) * size;
                    if !self.in_well(row(0.), 0.1) {
                        piece(row(0.), 0., 7., 1., color);
                    }
                    if self.in_well(d, size * 3.) {
                        continue;
                    }
                    piece(row(2.), 1., 1., 1., color);
                    piece(row(3.), 2., 5., 1., color);
                    piece(row(7.), 1., 5., 1., color);
                    for column in [2., 6.] {
                        piece(row(5.), column, 1., 3., color);
                    }
                    for (i, j) in [(4., 3.), (5., 4.), (6., 3.), (4., 5.), (6., 5.)] {
                        piece(row(i), j, 1., 1., 0xcdb3a2);
                    }
                }
                return;
            }
            Inlay::Grid => {
                // Seohyeon, photographs 6020 and 33977: one course on each side of the
                // columns, a third near the wall and crosspieces between them.
                let u = fit.columns.as_ref().map_or(middle, |c| c.u);
                let (wall, wide) = (to - 0.75, 0.42);
                for o in [-0.82, 0.82] {
                    b.sweep(stone, a, z, &[P(at(u + o - wide / 2.), f + 0.005), P(at(u + o + wide / 2.), f + 0.005)], color, 1., 3.2);
                }
                for d in self.marks(4., 0.) {
                    if wall < u + 1.6 {
                        break;
                    }
                    if !self.in_well(d, 0.3) {
                        b.box_(stone, d, at((u + 1.03 + wall) / 2.), f + 0.004, wall - u - 1.03, 0.007, wide, color);
                    }
                    if !self.in_well(d + 2., 2.) {
                        b.box_(stone, d + 2., at(wall), f + 0.004, wide, 0.007, 4. - wide, color);
                    }
                }
                return;
            }
            Inlay::Planks => {
                // Dark slabs lengthwise, four abreast, between pale courses.
                for d in self.marks(3.3, 0.) {
                    for j in (0..4).map(f64::from) {
                        slab(d, from + (to - from) * (j + 0.5) / 4., 0.3, 2.2, color);
                    }
                    slab(d + 1.65, middle, to - from, 0.28, 0xdedbd4);
                }
                return;
            }
            Inlay::Staves => {
                // Long slabs along the platform in two greys, each row half a step on.
                let pale = tint(color, 1.35).get_hex() as u32;
                for (i, d) in numbered(1.6) {
                    for j in (0..4).map(f64::from) {
                        if (i + j) % 2. != 0. {
                            slab(d, from + (to - from) * (j + 0.5) / 4., 0.58, 1.76, if (i + j) % 4. == 1. { color } else { pale });
                        }
                    }
                }
                return;
            }
            Inlay::Blocks => {
                // Dark rings of three by three 0.4 m slabs round a pale one, four to a
                // group. The corner of each that faces the middle of the group is pale.
                let size = 0.4;
                let near = from + 0.15;
                for g in self.marks(4., 0.) {
                    for (o, q) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                        for [row, column, wide] in [[3., 2., 3.], [2., 1., 1.], [2., 3., 1.], [1., 2.5, 2.]] {
                            let l = g + o * row * size;
                            let v = near + (3.5 + q * column) * size;
                            let w = wide * size / 2. - 0.004;
                            if self.in_well(l, 0.2) || v + w > to {
                                continue;
                            }
                            let p = |i: f64, k: f64| b.coord(l + i * (size / 2. - 0.004), at(v + k * w), f + 0.008);
                            b.quad(stone, p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.), color, 1.);
                        }
                    }
                }
                return;
            }
            Inlay::Checker => {
                // Two columns of small slabs in turn all along the wall, and at
                // intervals a field of three by four inside the doors (#562, #30458).
                // How far apart the fields lie is an estimate.
                const SLAB: f64 = 0.4;
                let square = |l: f64, u: f64| {
                    if !self.in_well(l, 0.7) {
                        let p = |o: f64, k: f64| b.coord(l + o * SLAB / 2., at(u + k * SLAB / 2.), f + 0.008);
                        b.quad(stone, p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.), color, 1.);
                    }
                };
                for (i, d) in numbered(SLAB) {
                    square(d, to - 0.1 - i % 2. * SLAB);
                }
                for d in self.marks(12., 3.) {
                    for i in 0..4 {
                        for j in (0..3).filter(|j| (i + j) % 2 == 0) {
                            square(d + (f64::from(i) - 1.5) * SLAB, from + 0.3 + f64::from(j) * SLAB);
                        }
                    }
                }
                return;
            }
            Inlay::Rows => {
                // A row of four squares, black at the ends and straw in the middle,
                // then a thin black bar and two black squares apart, every 1.2 m.
                for (i, d) in numbered(1.2) {
                    if i % 3. == 1. {
                        slab(d, middle, 2.4, 0.12, color);
                        continue;
                    }
                    if i % 3. == 2. {
                        for o in [-0.6, 0.6] {
                            slab(d, middle + o, 0.58, 0.58, color);
                        }
                        continue;
                    }
                    for (j, c) in [color, 0xb9a566, 0xb9a566, color].into_iter().enumerate() {
                        slab(d, middle - 0.9 + j as f64 * 0.6, 0.58, 0.58, c);
                    }
                }
                return;
            }
            Inlay::Chevron => {
                // Two nested arrows across the platform, pointing at the wall.
                let way = js::sign(at(1.) - at(0.));
                for d in self.marks(9., 4.5) {
                    for (tip, reach) in [(to - 0.35, 3.6), (to - 1.45, 2.3)] {
                        if tip - from < 0.8 {
                            continue;
                        }
                        for o in [-1., 1.] {
                            let p = |l: f64, u: f64| b.coord(d + o * l, at(u), f + 0.0085);
                            let (q, v) = (p(0., tip), p(0.42, tip));
                            let (g, h) = (p(reach, from), p(reach + 0.42, from));
                            if o * way > 0. {
                                b.quad(stone, q, g, h, v, color, 1.);
                            } else {
                                b.quad(stone, v, h, g, q, color, 1.);
                            }
                        }
                    }
                }
                return;
            }
            Inlay::Line => {
                // One line of squares down the middle, a little to either side in turn.
                for (i, d) in numbered(1.2) {
                    slab(d, middle + if i % 2. != 0. { 0.12 } else { -0.12 }, 0.6, 0.6, color);
                }
                return;
            }
            _ => {}
        }
        for (i, d) in numbered(if kind == Inlay::Squares { 1.8 } else { 1.5 }) {
            let u = from + (to - from) * [0.16, 0.62, 0.36, 0.84, 0.5][(i % 5.) as usize];
            if kind == Inlay::Squares {
                b.box_(stone, d, at(u), f + 0.004, 0.58, 0.007, 0.58, color);
            } else {
                b.box_(stone, d, at(u), f + 0.004, 1.18, 0.007, 0.15, color);
            }
        }
    }

    /// Two escalators beside the wall and a stair next to them, all rising
    /// through an opening in the ceiling. Rise and pitch are estimated.
    fn descent(&self, at: At, width: f64, [start, e, shaft]: [f64; 3]) {
        let &Self { b, fit, labels, f, y, roof, joint, .. } = self;
        let core = fit.core.unwrap_or(fit.wall);
        let along = |t: f64| start + e * t;
        let lane = |u: f64| at(width - u);
        let up = rises(self.upper, e);
        let top = if up { y } else { self.lid() };
        for u in [0.02, 2.72] {
            if u > 1. {
                self.clad(along((shaft + 1.35) / 2.), lane(u), (roof + top) / 2., [0.06, top - roof, shaft - 1.35], fit.wall, 1.98);
            }
            b.box_(
                Mat::LIGHT,
                along((shaft + 1.35) / 2.),
                lane(if u == 0.02 { 0.1 } else { 2.6 }),
                roof + 0.62,
                0.03,
                0.07,
                shaft - 1.5,
                0xf2f4f2,
            );
        }
        if self.tall.is_none() {
            self.clad(along(1.35), lane(1.37), (roof + top) / 2., [2.7, top - roof, 0.06], fit.wall, 1.98);
        }
        if !up {
            b.box_(Mat::LIGHT, along((shaft + 1.35) / 2.), lane(1.37), top, 2.7, 0.04, shaft - 1.35, 0xa3a6a8);
        }
        let (run, rise) = (GOING, RISE);
        // Terminal 1 has the stairs between the escalators (413, 26836, 28007).
        let split = self.hall && !WEB_LOOK;
        let flight = if split { 1.37 } else { 2.08 };
        let belts = if split { [0.415, 2.325] } else { [0.415, 1.085] };
        let steps = js::min(if self.hall || up { CLIMB } else { SHORT }, js::floor(shaft / run));
        for i in js::range(0., steps) {
            let h = rise * (i + 1.);
            let t = (i + 0.5) * run;
            b.box_(Mat::LIGHT, along(t), lane(flight), f + h / 2., 1.14, h, run + 0.002, if i % 2. != 0. { 0x8b8a85 } else { 0x93928c });
            b.box_(Mat::PAINT, along(t - 0.13), lane(flight), f + h + 0.002, 1.14, 0.012, 0.04, 0x55585a);
            for u in belts {
                b.box_(Mat::RUBBER, along(t), lane(u), f + h / 2. - 0.01, 0.62, h - 0.02, run + 0.002, 0x24272a);
            }
        }
        // Escalators between green panes (24887, 41320, 581, 29521).
        let climb = Climb { b, d: start, way: e, f, steps, run, rise, drift: 0., crest: false };
        for u in belts {
            climb.treads(lane(u), 0.54);
            climb.plate(lane(u), 0.55);
        }
        for &u in if split { &[0.08, 0.75, 1.99, 2.66][..] } else { &[0.08, 0.75, 1.42] } {
            climb.side(lane(u), Side::Tint(0x2f7a62));
        }
        if split {
            self.bollards(&along, &lane, belts);
        } else {
            climb.post(lane(0.08), true);
            climb.post(lane(1.42), false);
            climb.rig(|r| prints(r, &[lane(0.415), lane(1.085)], 1.9));
        }
        // Two round rails on posts over the side of the stairs. They end level
        // before the first step.
        for &side in if split { &[0.84, 1.9][..] } else { &[2.7] } {
            const PIPE: u32 = 0xb4b8ba;
            let line = |t: f64| f + rise * js::max(0., t) / run;
            let bay = (steps * run - 0.3) / js::max(1., js::round((steps * run - 0.3) / 1.5));
            let mut ends: Vec<f64> = vec![-0.3];
            ends.extend(js::upto(0.3, steps * run + 0.01, bay));
            for (i, &t) in ends.iter().enumerate() {
                b.rod(Mat::STEEL, b.coord(along(t), lane(side), line(t) + if t > 0. { 0.1 } else { 0. }), b.coord(along(t), lane(side), line(t) + 0.93), 0.02, PIPE, 0.);
                if i > 0 {
                    // From level to sloping at the first step.
                    let from = ends[i - 1];
                    let mut parts = vec![from, t];
                    if from < 0. {
                        parts.insert(1, 0.);
                    }
                    for p in parts.windows(2) {
                        for h in [0.5, 0.93] {
                            b.rod(Mat::STEEL, b.coord(along(p[0]), lane(side), line(p[0]) + h), b.coord(along(p[1]), lane(side), line(p[1]) + h), 0.022, PIPE, 0.);
                        }
                    }
                }
            }
        }
        b.sweep(
            self.studs(),
            js::min(along(-1.75), along(-1.45)),
            js::max(along(-1.75), along(-1.45)),
            &[P(lane(0.1), f + 0.0105), P(lane(2.65), f + 0.0105)],
            tint(0xfff0dc, 0.9),
            0.3,
            3.2,
        );
        // The board hangs before the first step, or it would be in the way of heads.
        let exit = super::kx_gtx::exits(b, &self.st.stop.code).unwrap_or(labels.exit);
        self.hang(along(-0.35), lane(1.6), exit, 2.2, 0.4);
        // Cladding below the flight, following the slope of the steps.
        let (foot, peak) = (steps * run, steps * rise);
        let (skin, glow, pitch) = if fit.grain { (WALL_GRAIN, GRAIN_LIGHT, GRAIN_PITCH) } else { (Mat::PAINT, 1., 1.) };
        let (cladding, black) = (tint(core, 1.5 * glow), 0x2b2d30);
        for u in [-0.01, 2.75] {
            let p = |t: f64, h: f64| b.coord(along(t), lane(u), f + h);
            b.quad(skin, p(0., 0.), p(foot, 0.), p(foot, peak + 0.12), p(0., 0.12), cladding, pitch);
            b.quad(Mat::STEEL, p(0., 0.12), p(foot, peak + 0.12), p(foot, peak + 0.2), p(0., 0.2), 0xb4b8ba, 1.);
            if shaft - foot > 0.05 {
                b.quad(skin, p(foot, 0.), p(shaft, 0.), p(shaft, top - f), p(foot, top - f), cladding, pitch);
            }
            // The skirting lies over the cladding and ends with it at the first step.
            let low = |t: f64, h: f64| b.coord(along(t), lane(u + if u < 0. { -0.005 } else { 0.005 }), f + h);
            let t = js::max(0., (fit.skirt - 0.12) * run / rise);
            b.quad(Mat::BASE, low(0., 0.), low(t, 0.), low(t, fit.skirt), low(0., js::min(0.12, fit.skirt)), black, 1.);
            b.quad(Mat::BASE, low(t, 0.), low(shaft, 0.), low(shaft, fit.skirt), low(t, fit.skirt), black, 1.);
            for t in js::upto(1.2, foot, 1.2) {
                let h = rise * t / run + 0.12;
                b.box_(Mat::PAINT, along(t), lane(u), f + h / 2., 0.008, h, 0.012, joint);
            }
        }
        // Panelled back of the shaft with the doors of a store room and a grille.
        self.clad(along(shaft), lane(1.37), (f + top) / 2., [2.77, top - f, 0.06], core, 1.62);
        let back = along(shaft) + e * 0.034;
        for u in [0.5, 2.24] {
            b.box_(Mat::PAINT, back, lane(u), (f + top) / 2., 0.012, top - f, 0.008, joint);
        }
        let [_, course] = fit.panel;
        for h in js::upto(course, top - f, course) {
            b.box_(Mat::PAINT, back, lane(1.37), f + h, 2.77, 0.012, 0.008, joint);
        }
        b.box_(Mat::BASE, back, lane(1.37), f + fit.skirt / 2., 2.77, fit.skirt, 0.02, black);
        b.box_(Mat::STEEL, back, lane(1.37), f + 1.07, 1.7, 2.14, 0.02, 0x9a9fa2);
        for o in [-1., 1.] {
            b.box_(Mat::PAINT, back + e * 0.012, lane(1.37 + o * 0.4), f + 1.05, 0.77, 2.04, 0.02, 0xc3c5c4);
            b.box_(Mat::STEEL, back + e * 0.045, lane(1.37 + o * 0.09), f + 1.05, 0.03, 0.2, 0.05, 0x6f7477);
        }
        for i in (0..5).map(f64::from) {
            b.box_(Mat::STEEL, back + e * 0.012, lane(1.37), f + 2.32 + i * 0.06, 1.1, 0.034, 0.02, 0x8d9295);
        }
    }

    /// White posts with a black foot before the escalators of Terminal 1, and a round sign on
    /// the floor before either: a blue arrow to go up, a red bar to stay out (413, 28007).
    fn bollards(&self, along: &dyn Fn(f64) -> f64, lane: &dyn Fn(f64) -> f64, belts: [f64; 2]) {
        let &Self { b, f, .. } = self;
        for u in [0.02, 0.8, 2.7] {
            let (d, x) = (along(-1.25), lane(u));
            b.pole(Mat::PAINT, d, x, f + 0.6, 0.075, 0.76, 0xeeeeea);
            b.pole(Mat::RUBBER, d, x, f + 0.11, 0.078, 0.22, 0x1c1e20);
            b.pole(Mat::RUBBER, d, x, f + 1.02, 0.078, 0.08, 0x2b3a4c);
        }
        for (u, color, up) in [(belts[0], 0x2b4fa0, true), (belts[1], 0xc8302c, false)] {
            let (d, x) = (along(-2.2), lane(u));
            b.pole(Mat::PAINT, d, x, f + 0.004, 0.3, 0.008, color);
            b.pole(Mat::PAINT, d, x, f + 0.006, 0.25, 0.008, 0xf4f4f0);
            let [wide, long] = if up { [0.07, 0.3] } else { [0.34, 0.08] };
            b.box_(Mat::PAINT, d, x, f + 0.008, wide, 0.008, long, color);
            if up {
                b.box_(Mat::PAINT, along(-2.08), x, f + 0.008, 0.2, 0.008, 0.06, color);
            }
        }
    }

    /// The darker foot of the panels round a flight, laid over them.
    fn core_foot(&self, at: At, width: f64, [start, e, shaft]: [f64; 3]) {
        let &Self { b, fit, f, .. } = self;
        if let Some(trim) = fit.trim {
            let (from, to) = (start + e * 0.6, start + e * (shaft + 0.6));
            for u in if width < 3. { &[3.24, -0.66][..] } else { &[3.24] } {
                let line = [P(at(width - u - 0.16), f + 0.007), P(at(width - u), f + 0.007)];
                b.sweep(GLOSS_PAVING, js::min(from, to), js::max(from, to), &line, trim, PAVING_PITCH, 3.2);
            }
        }
        let Some((h, color)) = fit.core_dado else { return };
        let shade = tint(color, 1.5);
        let low = fit.skirt;
        // The cladding rises with the steps from 0.12 m.
        let slope = 0.163 / 0.3;
        let (near, full) = ((low - 0.12) / slope, (h - 0.12) / slope);
        for [u, o] in [[-0.01, -0.006], [2.75, 0.006]] {
            let p = |t: f64, v: f64| b.coord(start + e * t, at(width - u - o), f + v);
            b.quad(Mat::PAINT, p(near, low), p(full, low), p(full, h), p(near, low), shade, 1.);
            b.quad(Mat::PAINT, p(full, low), p(shaft, low), p(shaft, h), p(full, h), shade, 1.);
        }
        let back = start + e * (shaft + 0.036);
        for u in [0.26, 2.48] {
            b.box_(Mat::PAINT, back, at(width - u), f + (low + h) / 2., 0.5, h - low, 0.016, tint(color, 1.62));
        }
    }

    /// Coloured panel that wraps the corner behind a flight, on every side open to an aisle.
    fn exit_corner(&self, at: At, width: f64, [start, e, shaft]: [f64; 3]) {
        let &Self { b, fit, f, roof, .. } = self;
        let Some(color) = fit.exit_corner else { return };
        let low = f + fit.skirt;
        let (h, back, color) = (roof - low, start + e * shaft, tint(color, 1.5));
        for o in if width < 3. { &[-1., 1.][..] } else { &[1.] } {
            let u = if *o > 0. { 2.75 } else { -0.01 };
            b.box_(Mat::PAINT, back - e * 0.42, at(width - u - o * 0.012), low + h / 2., 0.024, h, 0.92, color);
            b.box_(Mat::PAINT, back + e * 0.052, at(width - u + o * 0.21), low + h / 2., 0.44, h, 0.024, color);
            let side = [back - e * 0.42, at(width - u - o * 0.012), -o * (at(1.) - at(0.))];
            super::kn_survey::way_out(b, side, [back + e * 0.052, at(width - u + o * 0.21), e], [low, h]);
        }
    }

    fn screen(&self, d: f64, x: f64, led: SignKey) {
        let lid = if self.in_tall(d, 0.) { self.y - 0.05 } else { self.roof };
        hang_board(self.b, self.st, led, d, x, self.f, lid, 0.);
    }
    /// The screen and direction sign of the track nearest to a platform edge.
    fn above(&self, edge: f64) -> [SignKey; 2] {
        let labels = self.labels;
        if js::abs(edge) > js::abs(edge - gap_at(&self.b.course, self.st.d)) {
            [labels.far_led.unwrap_or(labels.led), labels.far_platform.unwrap_or(labels.platform)]
        } else {
            [labels.led, labels.platform]
        }
    }

    /// Yellow ribs from the doorway next to the stairs, across and up to the
    /// studs that `descent` lays in front of them.
    fn guide(&self, at: At, width: f64, [well, e, _]: [f64; 3]) {
        let &Self { b, fit, f, a, z, .. } = self;
        let foot = well - e * 1.76;
        let want = foot - e * 1.5;
        let lane = width - 1.37;
        let Some(d) = self.door_near(want) else { return };
        if (foot - d) * e < 0.6 || d < a + 0.5 || d > z - 0.5 {
            return;
        }
        let yellow = tint(0xfff0dc, 0.9);
        let row = self.korail() && &*self.st.stop.code != "K409";
        let from = at(if row { 0.77 } else if fit.pads { 1.04 } else { 1.76 });
        b.sweep(self.guides(), d - 0.15, d + 0.15, &[P(from, f + 0.0105), P(at(lane + 0.15), f + 0.0105)], yellow, 0.29, 3.2);
        let turn = d + e * 0.15;
        let ribs = [P(at(lane - 0.15), f + 0.0105), P(at(lane + 0.15), f + 0.0105)];
        b.sweep(self.guides(), js::min(turn, foot), js::max(turn, foot), &ribs, yellow, 0.29, 3.2);
    }
    /// The train door nearest to `want`, the first of two as near.
    fn door_near(&self, want: f64) -> Option<f64> {
        let away = |q: f64| js::abs(q - want);
        self.gates.iter().copied().reduce(|p, q| if away(q) < away(p) { q } else { p })
    }

    /// Black sign case on two black hangers.
    fn hang(&self, d: f64, x: f64, label: SignKey, w: f64, h: f64) {
        let &Self { b, f, y, roof, .. } = self;
        let level = f + 2.62;
        let lid = if self.in_tall(d, 0.) { y - 0.05 } else { roof };
        b.box_(Mat::RUBBER, d, x, level, w + 0.06, h + 0.06, 0.13, 0x202226);
        let labels = self.labels;
        let [front, back] = match labels.far_platform {
            // The arrow points to the doors on both faces (4463).
            Some(left) if !WEB_LOOK && self.gold_line && (label == labels.platform || label == left) => {
                // The other platform names the other end of the line.
                let (track, right, left) = if label == labels.platform {
                    (0., labels.platform, left)
                } else {
                    let right = labels.back_platform.unwrap_or(labels.platform);
                    (gap_at(&b.course, self.st.d), right, labels.far_back_platform.unwrap_or(left))
                };
                if (track - x) * b.layout_sign(d) > 0. { [right, left] } else { [left, right] }
            }
            _ => {
                let near = label == labels.platform;
                let boards = labels.hubs_at(near).filter(|_| near || Some(label) == labels.far_platform);
                match boards {
                    Some([left, right]) => {
                        let track = if near { 0. } else { gap_at(&b.course, self.st.d) };
                        if (track - x) * b.layout_sign(d) > 0. { [right, left] } else { [left, right] }
                    }
                    None => super::kh_survey::ways(b, self.st, labels, label, d, x),
                }
            }
        };
        let out = 0.069 + b.print_gap(d);
        b.face(front, d - out, x, level, w, h, 0., WHITE, 0.);
        b.face(back, d + out, x, level, w, h, PI, WHITE, 0.);
        for o in [-1., 1.] {
            b.box_(Mat::RUBBER, d, x + o * w * 0.36, (lid + level + h / 2.) / 2., 0.045, lid - level - h / 2. + 0.05, 0.045, 0x26282b);
        }
    }

    fn furniture(&self, at: At, x: f64, s: f64, well: f64) {
        let &Self { fit, mid, end, .. } = self;
        let e = end;
        let w = js::abs(x - at(0.));
        let [led, guide] = self.above(at(0.));
        if fit.wells.is_some() {
            // The stairs stand against the wall.
            let inner = w * 0.58 - 1.37;
            for d in self.marks(26., -6.) {
                let d = self.before_stairs(d, inner, board_at(&self.b.course, self.st).width);
                self.screen(d, at(w * 0.42), led);
            }
            for d in self.marks(26., 7.) {
                self.hang(self.before_stairs(d, inner, 2.36), at(w * 0.42), guide, 2.3, 0.46);
            }
            let hung: Vec<f64> = self.marks(26., -6.).into_iter().chain(self.marks(26., 7.)).collect();
            for (from, inward) in [(self.a, 1.), (self.z, -1.)] {
                // Clear of the screens and of the boards to the trains.
                let d = [6., 8.5, 11.].map(|o| from + inward * o).into_iter().find(|d| hung.iter().all(|q| js::abs(q - d) > 2.));
                if let Some(d) = d {
                    super::kx_gtx::refuge(self.b, &self.st.stop.code, [d, at(w * 0.55), self.f, self.roof], s);
                }
            }
            if fit.pairs.is_some() || fit.lower {
                return;
            }
            // Sinnonhyeon and the Suji-gu Office have them on both sides of each
            // name panel instead (2238, 35523).
            if super::kn_survey::seats_by_names(self.b, &self.st.stop.code) {
                for name in self.marks(16., 8. * self.dir) {
                    for o in [-1.6, 1.6] {
                        let d = name + o;
                        // The steel bin of the Suji-gu Office keeps its place, see under_c.rs.
                        let taken = &*self.st.stop.code == "D15" && js::abs(d - mid + 38.4) < 1.3;
                        if !taken && !self.in_well(d, 1.2) {
                            self.stool(d, x - s * 0.36);
                        }
                    }
                }
                return;
            }
            for d in self.marks(13., 3.) {
                if !self.in_well(d, 2.5) {
                    if fit.cubes {
                        for o in [-1.7, -0.85, 0., 0.85, 1.7] {
                            self.cube(d + o, x - s * 0.42);
                        }
                    } else if !super::kn_survey::wall_seat(self.b, &self.st.stop.code, [mid, d, x, self.f], s) {
                        self.stool(d, x - s * 0.36);
                        super::kx_gtx::bins(self.b, &self.st.stop.code, [d - 1.55, x, self.f], -s);
                    }
                }
            }
            return;
        }
        self.screen(mid - e * 3.1, at(w * 0.52), led);
        self.screen(mid + e * 7.4, at(w * 0.5), led);
        self.hang(mid - e * 9.8, at(w * 0.5), guide, 2.3, 0.46);
        for d in [-13.2, -7.1, 2.3, 7.] {
            let q = mid + e * d;
            if (well - q) * e < 2.4 {
                continue;
            }
            self.stool(q, x - s * 0.36);
        }
        if fit.purifier {
            for d in [-11.3, -2.3] {
                purifier(self.b, mid + e * d, x, -s, self.f);
            }
        }
        if fit.cabinet_bench {
            // Gochon: photo 524.
            let (b, f) = (self.b, self.f);
            let d = mid - e * 2.4;
            let q = x - s * 0.36;
            b.box_(Mat::BASE, d, x - s * 0.33, f + 0.88, 0.6, 1.68, 0.78, 0x2f3235);
            b.box_(Mat::BASE, d, x - s * 0.33, f + 0.03, 0.52, 0.06, 0.7, 0x17181a);
            b.box_(Mat::LIGHT, d, x - s * 0.635, f + 1.42, 0.012, 0.34, 0.46, 0x55606a);
            b.box_(Mat::BASE, d, x - s * 0.635, f + 0.62, 0.012, 0.6, 0.56, 0x1d2022);
            b.box_(Mat::STEEL, d - e * 1.45, q, f + 0.24, 0.5, 0.48, 0.62, 0xb9b7b0);
            for o in [-0.17, -0.06, 0.05, 0.16] {
                b.box_(Mat::STEEL, d - e * 2.7, q + o, f + 0.42, 0.07, 0.05, 1.9, 0xc2c4c5);
            }
            b.box_(Mat::STEEL, d - e * 3.6, q, f + 0.2, 0.44, 0.4, 0.06, 0xa8abad);
        }
    }

    /// Timber seat between two black end blocks, with thin steel dividers.
    fn stool(&self, d: f64, x: f64) {
        let &Self { b, st, fit, f, dir, .. } = self;
        if fit.plate_bench {
            return;
        }
        // A seat photographed on one side is not repeated on the other.
        let seen = if st.layout.as_deref() == Some("side") {
            platform_details(&b.course.line.code, &st.stop.code, if x < 0. { dir } else { -dir }).bench
        } else {
            None
        };
        if fit.forest && seen.is_none() {
            return;
        }
        if super::kn_survey::bench(b, &st.stop.code, [d, x, f]) {
            return;
        }
        let (key, wood, frame) = match fit.bench {
            Some([wood, frame]) => (Mat::PAINT, geom::color(seen.unwrap_or(wood)), frame),
            None => (Mat::RUBBER, tint(0xa87443, 0.9), 0x26282c),
        };
        for o in [-1., 1.] {
            b.box_(key, d + o * 0.86, x, f + 0.23, 0.47, 0.46, 0.09, frame);
        }
        b.box_(Mat::PAINT, d, x, f + 0.435, 0.44, 0.05, 1.64, wood);
        b.box_(key, d, x, f + 0.18, 0.3, 0.06, 1.64, frame);
        if fit.bench.is_some() {
            b.face(Mat::SHADOW, d, x, f + 0.026, 0.9, 2.2, 0., 0xffffff, -HALF);
            return;
        }
        for o in [-0.29, 0.29] {
            for k in [-1., 1.] {
                b.box_(Mat::STEEL, d + o, x + k * 0.12, f + 0.5, 0.02, 0.1, 0.02, 0xc3c6c7);
            }
        }
        b.face(Mat::SHADOW, d, x, f + 0.026, 0.9, 2.2, 0., 0xffffff, -HALF);
    }

    /// Concrete or steel column with a dark plinth and the station plate.
    fn column(&self, columns: &Columns, d: f64, x: f64, i: f64, face: f64, near: bool) {
        let &Self { b, st, fit, labels, f, roof, .. } = self;
        let &Columns { r, base, style, bare, square, ring, seat, .. } = columns;
        let h = if self.hall { 2.95 } else { roof - f };
        if self.hall {
            b.pole(Mat::STEEL, d, x, f + h, r + 0.13, 0.15, 0xb4b8ba);
        }
        let color = columns.exit.filter(|_| near).or(columns.other.filter(|_| i % 2. != 0.)).unwrap_or(columns.color);
        let shaft = |key: Mat, y: f64, extra: f64, h: f64, color: Color| {
            if square {
                b.box_(key, d, x, y, (r + extra) * 2., h, (r + extra) * 2., color);
            } else {
                b.pole(key, d, x, y, r + extra, h, color);
            }
        };
        if style == Shaft::Clay {
            shaft(mat("post-clay"), f + h / 2., 0., h, geom::color(0xffffff));
        } else {
            shaft(Mat::PAINT, f + h / 2., 0., h, tint(color, 1.8));
        }
        shaft(Mat::BASE, f + 0.07, 0.012, 0.14, geom::color(base));
        if let Some(disc) = columns.disc {
            b.pole(Mat::GRANITE, d, x, f + 0.005, r * 1.62, 0.01, disc);
        }
        // Columns in the colour of the stairs are plain.
        if let Some((y, h, color)) = ring.filter(|_| Some(color) != columns.exit) {
            shaft(Mat::PAINT, f + y, 0.008, h, tint(color, 1.8));
        }
        if let Some(seat) = seat {
            b.pole(Mat::PAINT, d, x, f + 0.2, r + 0.1, 0.4, tint(0x6d5c4b, 0.9));
            b.pole(Mat::PAINT, d, x, f + 0.43, r + 0.52, 0.07, seat);
            b.pole(Mat::PAINT, d, x, f + 0.76, r + 0.07, 0.17, seat);
        }
        b.face(Mat::SHADOW, d, x, f + 0.027, r * 4., r * 4., 0., 0xffffff, -HALF);
        super::kn_survey::column(b, &st.stop.code, [d, x, f], r, i);
        if style == Shaft::Steel {
            // Brushed casing below a louvred grille.
            b.pole(Mat::STEEL, d, x, f + 0.98, r + 0.03, 1.7, 0xc4c8ca);
            for k in (0..9).map(f64::from) {
                b.pole(Mat::STEEL, d, x, f + 1.9 + k * 0.09, r + 0.02, 0.035, 0x8d9295);
            }
            b.pole(Mat::STEEL, d, x, f + 2.75, r + 0.05, 0.09, 0xc9cccd);
        } else if near && columns.mosaic {
            // Glazed mosaic of 3 cm tiles, dark at the foot and paler towards the
            // ceiling with single tiles in other shades. Commons photograph 673 of
            // Chowol shows the run of the colours. The places are not surveyed.
            // The flat sides must clear the round shaft inside them.
            let n = 16.;
            let q = (r + 0.006) / js::cos(PI / n);
            let chord = 2. * q * js::sin(PI / n);
            let (low, rows) = (f + 0.14, 20.);
            let tall = (roof - low) / rows;
            let p = |k: f64, y: f64, o: f64| {
                let e = js::floor(k);
                let u = k - e;
                let at = |m: f64| [js::sin(m * 2. * PI / n) * (q + o), js::cos(m * 2. * PI / n) * (q + o)];
                let ([v, w], [g, h]) = (at(e), at(e + 1.));
                b.coord(d + v + (g - v) * u, x + w + (h - w) * u, y)
            };
            let (pale, dark) = (geom::color(0xa3b0a8), geom::color(color));
            let shade = |t: f64| tint(*dark.clone().lerp(pale, js::max(0., t - 0.3) / 0.7), 1.5);
            for k in js::range(0., n) {
                for j in js::range(0., rows) {
                    let (y, top) = (low + j * tall, low + (j + 1.) * tall);
                    let corners = [p(k, y, 0.), p(k + 1., y, 0.), p(k + 1., top, 0.), p(k, top, 0.)];
                    b.quad(Wall::Square.material(), corners[0], corners[1], corners[2], corners[3], shade((j + 0.5) / rows), chord / 2.);
                }
            }
            let size = 1. / 8.;
            let rng = random(673.);
            for _ in 0..640 {
                // Most of the odd tiles lie in the middle of the shaft.
                let t = 0.28 + 0.68 * (rng.next() + rng.next()) / 2.;
                let k = js::floor(rng.next() * n * 8.) * size;
                let y = low + js::floor(t * (roof - low) / (chord * size)) * chord * size;
                let c = if rng.next() < 0.5 { tint(dark, if rng.next() < 0.4 { 0.6 } else { 1.7 }) } else { tint(pale, 1.2) };
                let (left, right) = (k + 0.012, k + size - 0.012);
                let (foot, head) = (y + 0.003, y + chord * size - 0.003);
                b.quad(Mat::PAINT, p(left, foot, 0.003), p(right, foot, 0.003), p(right, head, 0.003), p(left, head, 0.003), c, 1.);
            }
            b.pole(Mat::STEEL, d, x, f + 0.08, r + 0.03, 0.16, 0x9da1a2);
            b.pole(Mat::PAINT, d, x, roof - 0.05, r + 0.42, 0.1, tint(pale, 1.2));
            b.pole(Mat::GRANITE, d, x, f + 0.006, r + 0.3, 0.012, 0x6a6b6c);
        } else if style == Shaft::Fluted {
            // Narrow upright grooves all round the shaft, with no level joints.
            let n = js::round(2. * PI * r / 0.13);
            let q = r + 0.004;
            let half = 0.009 / q;
            let p = |t: f64, y: f64| b.coord(d + js::sin(t) * q, x + js::cos(t) * q, y);
            for k in js::range(0., n) {
                let t = 2. * PI * k / n;
                b.quad(Mat::PAINT, p(t - half, f + 0.14), p(t + half, f + 0.14), p(t + half, f + h), p(t - half, f + h), tint(color, 1.38), 1.);
            }
        } else if style == Shaft::Rings {
            if !WEB_LOOK && b.course.line.code == "Kg" {
                // Five courses as high as those of the wall over a steel foot, under a thin
                // rim (407, 960, 994, 1002, 581).
                let mut k = fit.skirt + fit.panel[1];
                while k < h - 0.2 {
                    b.pole(Mat::BASE, d, x, f + k, r + 0.004, 0.01, 0x9b9da0);
                    k += fit.panel[1];
                }
                b.pole(Mat::STEEL, d, x, f + 0.06, r + 0.016, 0.12, 0xc4c7ca);
                b.pole(Mat::PAINT, d, x, f + h - 0.012, r + 0.02, 0.024, 0xb4b6b8);
            } else {
                for k in [0.9, 1.8, 2.7] {
                    b.pole(Mat::BASE, d, x, f + k, r + 0.004, 0.012, 0x6c7073);
                }
            }
            super::kn_survey::seams(b, &st.stop.code, [d, x, f], r, h);
        } else if style == Shaft::Clay {
            // Narrow stainless bands divide the tiled shaft.
            for k in [0.86, 1.72, 2.58] {
                b.pole(Mat::STEEL, d, x, f + k, r + 0.012, 0.05, 0xb9bdbf);
            }
        } else if style == Shaft::Tiled {
            // The glazed wall tiles run round the shaft, some courses in colour.
            let glaze = |lo: f64, hi: f64, q: f64, c: u32| {
                let (n, o) = if square { (4., 0.5) } else { (16., 0.) };
                let e = q / js::cos(PI / n);
                let p = |k: f64, y: f64| {
                    let turn = (k + o) * 2. * PI / n;
                    b.coord(d + js::sin(turn) * e, x + js::cos(turn) * e, y)
                };
                for k in js::range(0., n) {
                    let (tile, wall) = (Wall::Square.pitch(), Wall::Square.material());
                    b.quad(wall, p(k, lo), p(k + 1., lo), p(k + 1., hi), p(k, hi), tint(c, 1.5), tile);
                }
            };
            glaze(f + 0.14, roof, r + 0.01, color);
            for &(y, tall, c) in columns.hoops {
                glaze(f + y - tall / 2., f + y + tall / 2., r + 0.018, c);
            }
        } else {
            for k in [1.42, 2.84] {
                if k < h {
                    b.pole(Mat::BASE, d, x, f + k, r + 0.003, 0.008, 0x7f8386);
                }
            }
        }
        if let Some((mid, tall, colors)) = columns.slats {
            let n = js::round(r * PI / 0.13);
            let q = r + 0.012;
            let half = 0.26 * PI / n;
            let p = |t: f64, y: f64| b.coord(d + js::sin(t) * q, x + js::cos(t) * q, y);
            let paint = tint(colors[js::floor(i / 4.) as usize % colors.len()], 1.5);
            let (low, high) = (f + mid - tall / 2., f + mid + tall / 2.);
            for k in js::range(0., n) {
                let t = 2. * PI * k / n;
                b.quad(Mat::PAINT, p(t - half * 2., low), p(t + half * 2., low), p(t + half * 2., high), p(t - half * 2., high), paint, 1.);
            }
        }
        if i % 2. != 0. || bare {
            return;
        }
        for o in if js::truthy(face) { vec![-face] } else { vec![-1., 1.] } {
            if super::ka_airport::column_sheet(b, &st.stop.code, [d, x, f], r, o) {
                continue;
            }
            let q = x + o * (r + (if style == Shaft::Steel { 0.06 } else { 0.03 }));
            let face = if o == -st.side { labels.pole } else { labels.far_pole };
            if let Some(plate) = labels.column.as_ref().filter(|_| !square) {
                // The plate follows the curve of the shaft.
                let h = js::min(1.7, (r + 0.02) * WRAP_ANGLE * plate.height / plate.width);
                b.wrap(Mat::STEEL, d, x, f + 1.62, r + 0.014, h + 0.04, o * HALF, 0x6d7275);
                b.wrap(face, d, x, f + 1.62, r + 0.02, h, o * HALF, WHITE);
                continue;
            }
            b.box_(Mat::PAINT, d, q, f + 1.6, 0.05, 0.9, 0.68, 0x343b43);
            b.face(face, d, q + o * 0.028, f + 1.6, 0.66, 0.88, o * HALF, WHITE, 0.);
        }
    }

    /// Stone cube with a timber lid.
    fn cube(&self, d: f64, x: f64) {
        let &Self { b, f, .. } = self;
        b.box_(Mat::PAINT, d, x, f + 0.2, 0.46, 0.4, 0.46, tint(0xb9b9b5, 1.32));
        b.box_(Mat::PAINT, d, x, f + 0.425, 0.48, 0.05, 0.48, tint(0x8a4f35, 0.9));
    }

    /// Airport railway: name boards, notice cases and call points on the wall.
    fn airport(&self, x: f64, s: f64) {
        let &Self { b, fit, labels, f, dir, .. } = self;
        let (w, h) = labels.plaque.as_ref().map_or((1.6, 0.8), |p| (p.width, p.height));
        let framed = labels.plaque.as_ref().is_none_or(|p| p.edge.is_some());
        crate::scene::props::placing::platform::under::back_wall(b, self.st, x, s, f);
        // Full-height glass panels fill the wall from the skirting to the ceiling.
        let level = if h > 2. {
            f + (fit.skirt + fit.roof) / 2.
        } else if fit.form == Some(Form::Arch) {
            f + 1.9
        } else {
            f + fit.level + labels.plaque.as_ref().and_then(|p| p.lift).unwrap_or(0.)
        };
        if fit.wave {
            migeum_wave(b, x, s, f, self.a, self.z, &|d| self.in_well(d, -1.4));
        }
        if fit.arcs {
            for d in self.marks(16., 8. * dir) {
                suseo_bay(b, d, x, s, f, self.a, self.z);
            }
        }
        if fit.steps {
            for (i, d) in self.marks(16., 8. * dir).into_iter().enumerate() {
                seohyeon_bay(b, d, x, s, f, i % 2 > 0, self.a, self.z);
            }
        }
        for d in self.marks(16., 8. * dir) {
            if self.in_well(d, w / 2. + 0.3) {
                continue;
            }
            if fit.veins {
                let strip = |o: f64, wide: f64, low: f64, high: f64, color: u32| {
                    let points = [P(x + s * 0.009, low), P(x + s * 0.009, high)];
                    b.sweep(WALL_GRAIN, d + o - wide / 2., d + o + wide / 2., &points, tint(color, 1.9 * GRAIN_LIGHT), GRAIN_PITCH, 3.2);
                };
                let (foot, roof) = (f + fit.skirt, self.roof);
                if s * dir < 0. {
                    // Towards Wangsimni (photograph 5916).
                    strip(0., 0.5, foot, roof, 0xc0a896);
                    for o in [-1., 1.] {
                        strip(o * 0.315, 0.13, foot, roof, 0x9a6954);
                        strip(o * 1.25, 0.15, level, roof - 0.45, 0x9a6954);
                        strip(o * 1.25, 0.15, foot, level, 0xb7a392);
                    }
                } else {
                    // Towards Incheon (photograph 6082).
                    strip(0., 0.16, level, roof - 0.4, 0x8a7b6e);
                    strip(0., 0.16, foot, level, 0xaaa196);
                }
            }
            if let Some(flare) = fit.flare {
                let p = |q: f64, h: f64| b.coord(d + q, x + s * 0.016, h);
                let roof = self.roof;
                b.box_(self.stone, d, x + s * 0.008, (f + roof) / 2., 0.014, roof - f, 0.96, flare);
                for o in [-1., 1.] {
                    b.quad(self.stone, p(o * 0.48, roof - 0.62), p(o * 0.48, roof), p(o * 1.2, roof), p(o * 1.2, roof - 0.02), flare, 1.);
                }
            }
            if fit.stems {
                for o in [-1., 1.] {
                    b.box_(Mat::RUBBER, d + o * 1.2, x + s * 0.012, (f + 0.1 + level - 0.18) / 2., 0.024, level - 0.28 - f, 0.06, 0x1d1f22);
                }
            }
            if !WEB_LOOK && self.st.stop.code == "K237" {
                // An olive strip behind the name from the skirting to the ceiling (3531, 46440). Its
                // width is an estimate.
                for (low, high, color) in [(f + 1.08, level, 0x9a9a55), (level, self.roof, 0xc0c98c)] {
                    b.box_(Mat::PAINT, d, x + s * 0.006, (low + high) / 2., 0.012, high - low, 0.9, tint(color, 1.5));
                }
            }
            if let Some((long, high, color)) = fit.tab {
                b.box_(Mat::PAINT, d, x + s * 0.008, level, 0.014, high, long, tint(color, 1.5));
            }
            if fit.upright {
                self.plate(d, x, s);
            } else {
                if fit.form != Some(Form::Arch) && framed {
                    b.box_(Mat::PAINT, d, x + s * 0.03, level, 0.05, h + 0.03, w + 0.03, 0x3a4148);
                }
                b.face(labels.name_for(s < 0.), d, x + s * 0.066, level, w, h, s * HALF, WHITE, 0.);
            }
            super::kx_gtx::name_doors(b, &self.st.stop.code, [self.mid, d, x, f], s, crate::scene::props::placing::platform::under::Way::Down.here(b, self.st, x));
            if let Some(brick) = fit.arches {
                let p = |t: f64, k: f64| b.coord(d - js::cos(t * PI) * (2.35 + k), x + s * 0.03, f + 1.5 + js::sin(t * PI) * (1.02 + k));
                for i in js::range(0., 12.) {
                    let shade = if i % 2. != 0. { geom::color(brick) } else { tint(brick, 0.86) };
                    let (t, u) = (i / 12., (i + 1.) / 12.);
                    b.quad(Mat::PAINT, p(t, 0.), p(u, 0.), p(u, 0.22), p(t, 0.22), shade, 1.);
                }
                for o in [-1., 1.] {
                    let y = (f + 1.5 + fit.skirt + f) / 2.;
                    b.box_(Mat::PAINT, d + o * 2.46, x + s * 0.015, y, 0.03, 1.5 - fit.skirt, 0.22, brick);
                }
            }
            if let Some(pairs) = fit.pairs {
                if !self.in_well(d - 2.5, 1.2) {
                    super::kh_survey::basket(b, &self.st.stop.code, d - 2.5, x, s, f);
                }
                for o in [-1.2, 1.2] {
                    if self.in_well(d + o, 1.2) {
                        continue;
                    }
                    self.stool(d + o, x + s * 0.4);
                    if pairs == Pairs::Back {
                        let wood = fit.bench.map_or(0x9a5a34, |b| b[0]);
                        b.box_(Mat::PAINT, d + o, x + s * 0.05, f + 0.86, 0.045, 0.16, 1.72, wood);
                    }
                }
            }
        }
        for (k, d) in self.marks(16., 0.).into_iter().enumerate() {
            let k = k as f64;
            if self.in_well(d, 1.4) {
                continue;
            }
            if fit.shops {
                if k % 2. != 0. {
                    self.notices(d, x, s);
                } else if !self.in_well(d, 2.2) {
                    self.machines(d, x, s);
                }
                continue;
            }
            if fit.forest {
                forest_bay(b, d, x, s, f, if k % 2. != 0. { 1. } else { -1. });
                continue;
            }
            if let Some(cabinet) = fit.cabinet.filter(|_| k % 2. != 0.) {
                b.box_(Mat::PAINT, d, x + s * 0.05, f + 0.95, 0.1, 1.5, 1.1, cabinet);
                for o in [-0.27, 0.27] {
                    b.box_(Mat::STEEL, d + o, x + s * 0.104, f + 0.95, 0.008, 0.16, 0.03, 0x3b3d40);
                }
                // Yellow way-out panel beside the cabinet.
                b.box_(Mat::PAINT, d + 1.5, x + s * 0.03, f + 1.25, 0.05, 2.1, 0.9, 0xf0bd16);
                super::kx_gtx::cabinet_words(b, [d, x, f], s);
            } else if k % 2. != 0. {
                b.box_(Mat::LIGHT, d, x + s * 0.05, f + 1.2, 0.08, 1.5, 1.1, 0xaeb6ba);
                b.box_(Mat::STEEL, d, x + s * 0.03, f + 1.2, 0.05, 1.62, 1.22, 0x4b4f53);
            } else if !super::kx_gtx::wall_board(b, &self.st.stop.code, [d, x, f], s) {
                fire_case(b, d - 0.5, x, s, f, Coat::Steel, [0.8, 1.3, 0.3]);
                b.box_(Mat::STEEL, d + 0.5, x + s * 0.03, f + 0.95, 0.05, 1.2, 0.8, 0xb9bcbd);
                // Emergency telephone sign: a white handset on a red plate.
                b.box_(Mat::PAINT, d + 1.2, x + s * 0.02, f + 2., 0.03, 0.28, 0.28, 0xb5332c);
                b.box_(Mat::PAINT, d + 1.2, x + s * 0.04, f + 2.03, 0.01, 0.04, 0.15, 0xf1efec);
                for o in [-0.06, 0.06] {
                    b.box_(Mat::PAINT, d + 1.2 + o, x + s * 0.04, f + 2., 0.01, 0.08, 0.04, 0xf1efec);
                }
            }
        }
    }

    /// Dark frame with four sheets of paper behind glass.
    fn notices(&self, d: f64, x: f64, s: f64) {
        let &Self { b, f, .. } = self;
        b.box_(Mat::PAINT, d, x + s * 0.03, f + 1.42, 0.06, 1.12, 3.1, 0x3c4146);
        for (i, color) in [0xdfe3e4, 0xd2dbe2, 0xe6e0cf, 0xdde4e0].into_iter().enumerate() {
            b.box_(Mat::PAINT, d + (i as f64 - 1.5) * 0.73, x + s * 0.063, f + 1.38, 0.008, 0.92, 0.68, color);
        }
    }

    /// Two drinks machines and a plain cabinet, 0.75 m deep, on the wall.
    fn machines(&self, d: f64, x: f64, s: f64) {
        let &Self { b, f, .. } = self;
        for (i, color) in [0xdcdedd, 0x5e666c, 0xd9d2a8].into_iter().enumerate() {
            let (q, front) = (d + (i as f64 - 1.) * 1.04, x + s * 0.76);
            b.box_(Mat::PAINT, q, x + s * 0.39, f + 0.94, 0.74, 1.84, 0.98, color);
            b.box_(Mat::BASE, q, x + s * 0.37, f + 0.04, 0.68, 0.08, 0.94, 0x26282a);
            if i == 2 {
                // Trolley store: a printed panel above a plain door.
                b.box_(Mat::PAINT, q, front, f + 1.34, 0.012, 0.62, 0.84, 0x93a3b2);
                b.box_(Mat::STEEL, q - 0.38, front, f + 0.8, 0.02, 0.2, 0.03, 0x55595c);
                continue;
            }
            if i == 0 {
                super::drinks_case::drinks(b, q, front, s, f, 0.98, 1);
            } else {
                super::drinks_case::spirals(b, q, front, s, f, 0.98, true);
            }
        }
        b.face(Mat::SHADOW, d, x + s * 0.5, f + 0.026, 1.7, 3.6, 0., WHITE, -HALF);
    }

    /// Island platform with central columns, stairs and two rows of light.
    /// A lower ceiling along the columns. Its curved edges catch the line of light
    /// beside them: photo 24642. The drop and the curve are estimates.
    fn soffit(&self, centre: f64, half: f64) {
        let &Self { b, a, z, roof, .. } = self;
        if half < 1.2 {
            return;
        }
        let curve = [(0., 0.005, 1.5), (0.1, 0.17, 1.36), (0.3, 0.31, 1.14), (0.6, 0.39, 0.94), (0.95, 0.41, 0.8)];
        let left = curve.iter().map(|&(u, h, k)| P3(centre - half + u, roof - h, k));
        let right = curve.iter().rev().map(|&(u, h, k)| P3(centre + half - u, roof - h, k));
        let points: Vec<_> = left.chain(right).collect();
        let part = |from: f64, to: f64| {
            if to - from < 2. {
                return;
            }
            b.sweep(Mat::LIGHT, from, to, &points, 0xb9b39c, 1., 3.2);
            for d in [from, to] {
                b.box_(Mat::LIGHT, d, centre, roof - 0.2, half * 2. - 0.5, 0.4, 0.03, 0x8f8c80);
            }
        };
        let mut from = a + 0.3;
        for [lo, hi] in self.openings(-1.4) {
            part(from, lo);
            from = hi + 0.2;
        }
        part(from, z - 0.3);
    }

    fn isle(&self, columns: &Columns, aprons: &[Apron], left: f64, right: f64) {
        let &Self { b, fit, labels, a, z, f, y, mid, roof, dir, ref flights, .. } = self;
        let centre = (left + right) / 2.;
        let half = (right - left) / 2.;
        let span = half - 1.02;
        let slab = |lo: f64, hi: f64, from: f64, to: f64| {
            b.sweep_with(
                Mat::LIGHT,
                from,
                to,
                &[P3(centre + lo, roof, 1.02), P3(centre + (lo + hi) / 2., roof, 0.92), P3(centre + hi, roof, 1.02)],
                tint(fit.ceiling, 0.78),
                1.,
                0.8,
                Sweep { lum: Some(&|d, _, _| 0.96 - 0.05 * js::cos((d - mid) * PI / 1.6)), ..Default::default() },
            )
        };
        if self.hall {
            let shed = Shed { b, st: self.st, aprons, labels, a, z, f, gap: left + right, anchor: None, seat: None };
            let wells: Vec<_> = flights
                .iter()
                .map(|&[q, e, l]| ((q + e * 1.35 - mid) * dir, (q + e * l - mid) * dir))
                .map(|(p, o)| [js::min(p, o), js::max(p, o)])
                .collect();
            terminal_hall(&shed, roof, &wells, centre);
        } else {
            slab(-span, -1.5, a, z);
            slab(1.5, span, a, z);
            let mut from = a;
            for [lo, hi] in self.openings(1.35) {
                slab(-1.5, 1.5, from, lo);
                from = hi;
            }
            slab(-1.5, 1.5, from, z);
            for d in self.marks(1.35, 0.) {
                if !self.in_well(d, -1.3) {
                    b.box_(Mat::LIGHT, d, centre, roof - 0.004, span * 2., 0.008, 0.012, tint(fit.ceiling, 0.5));
                }
            }
            self.crossings(&|u| centre + u, -span, span);
        }
        if fit.soffit && !WEB_LOOK {
            self.soffit(centre, half - 3.52);
        }
        for s in [-1., 1.] {
            let at = |u: f64| centre + s * (half - u);
            if let Some((from, to, color)) = fit.border {
                b.sweep(Mat::LIGHT, a, z, &[P(at(from), roof - 0.006), P(at(to), roof - 0.006)], tint(color, 0.9), 1., 3.2);
            }
            if self.arex_line && !self.hall && !WEB_LOOK {
                // Speakers, detectors and cameras, clear of the columns and of what
                // hangs lower beside them: 18534, 24980.
                let width = if fit.soffit { 3.42 } else { half - 1.25 };
                self.overhead([at(0.), at(width)], -s, &[P(0., roof), P(width, roof)], 99.);
            }
            let slim = super::ka_airport::slim_tubes(b, &self.st.stop.code);
            for &(row, kind, pitch) in fit.lights {
                for d in self.marks(pitch, pitch / 2.) {
                    // Rows counted from the back wall belong to side platforms only.
                    if row < 0. || row >= half - 1.5 && self.in_well(d, -1.) || self.open(d, 0.2) {
                        continue;
                    }
                    if kind == Lamp::Spot {
                        b.pole(Mat::STEEL, d, at(row), roof + 0.02, 0.15, 0.08, 0x8f9395);
                        b.pole(Mat::LAMP, d, at(row), roof - 0.03, 0.115, 0.02, 0xfffaf0);
                        continue;
                    }
                    let [w, l] = if kind == Lamp::Panel {
                        [0.58, 0.58]
                    } else if kind == Lamp::Cross && slim {
                        [1.2, 0.09]
                    } else if kind == Lamp::Cross {
                        [1.3, 0.3]
                    } else {
                        [0.24, 1.2]
                    };
                    b.box_(Mat::LIGHT, d, at(row), roof - 0.008, w + 0.06, 0.02, l + 0.06, 0x9fa3a5);
                    b.box_(Mat::STRIP, d, at(row), roof - 0.02, w, 0.014, l, 0xfafcfa);
                }
            }
            let u = if fit.arcade {
                1.5
            } else if columns.twin.is_some() {
                1.6
            } else {
                2.2
            };
            let [led, guide] = self.above(at(0.));
            for d in self.marks(26., -6.).into_iter().filter(|&d| !self.open(d, 1.)) {
                let d = self.before_stairs(d, half - u, board_at(&b.course, self.st).width);
                self.screen(d, at(u), led);
            }
            for d in self.marks(26., 7.).into_iter().filter(|&d| !self.open(d, 1.)) {
                self.hang(self.before_stairs(d, half - u, 2.36), at(u), guide, 2.3, 0.46);
            }
        }
        if let Some(twin) = columns.twin {
            for (i, d) in self.marks(columns.pitch, columns.pitch / 2.).into_iter().enumerate() {
                for s in [-1., 1.] {
                    self.column(columns, d, centre + s * twin, i as f64, 0., self.in_well(d, 2.));
                }
            }
            for d in self.marks(4.8, 1.) {
                if !self.in_well(d, 2.6) {
                    self.stool(d, centre);
                }
            }
        }
        let single = if columns.twin.is_some() { vec![] } else { self.marks(columns.pitch, columns.pitch / 2.) };
        for (i, d) in single.into_iter().enumerate() {
            let i = i as f64;
            if self.in_well(d, columns.r + 0.5) || fit.arcade && js::abs(d - mid) < 12.6 {
                continue;
            }
            self.column(columns, d, centre, i, 0., self.in_well(d, columns.pitch + 1.2));
            crate::scene::props::placing::platform::under::pier(b, self.st, d, centre, columns.r, f);
            if columns.other.is_some() {
                let o = d + columns.pitch / 2.;
                if o < z - 2. && !self.in_well(o, 1.3) {
                    self.stool(o, centre);
                }
                continue;
            }
            if let Some(plinth) = fit.plinth {
                b.box_(self.stone, d, centre, f + 0.006, 2.9, 0.009, 2.9, plinth);
            }
            if self.hall && !WEB_LOOK {
                // Incheon Airport Terminal 1: four in a row, photo 28488.
                let row = if i % 2. == 0. { 4 } else { 0 };
                for at in (0..row).map(|k| d - columns.r - 0.75 - 0.88 * f64::from(k)) {
                    if at > a + 1. && !self.in_well(at, 0.6) {
                        self.cube(at, centre);
                    }
                }
                continue;
            }
            if i % 2. == 0. && columns.seat.is_none() {
                for o in [-1., 1.] {
                    if super::ka_airport::slatted_seat(b, &self.st.stop.code) {
                        let at = d + o * (columns.r + 1.35);
                        if !self.in_well(at, 1.) {
                            super::ka_airport::slatted(b, [at, centre, f]);
                        }
                        continue;
                    }
                    for k in [-0.36, 0.36] {
                        if !self.in_well(d + o * (columns.r + 1.2), 0.6) {
                            self.cube(d + o * (columns.r + 1.1), centre + k);
                        }
                    }
                }
            }
        }
        if fit.machine {
            // Digital Media City: photo 24642. No maker's mark is copied.
            let posts = self.marks(columns.pitch, columns.pitch / 2.);
            let free = |(i, d): &(usize, f64)| i % 2 > 0 && *d > mid - 2. * columns.pitch && !self.in_well(*d, 4.);
            if let Some((_, c)) = posts.into_iter().enumerate().find(free) {
                let d = c + columns.r + 0.75;
                b.box_(Mat::PAINT, d, centre, f + 0.93, 0.8, 1.82, 1.12, 0xa8232a);
                for o in [-1., 1.] {
                    b.box_(Mat::LIGHT, d - 0.14, centre + o * 0.405, f + 1.28, 0.012, 0.92, 0.7, 0xdfe6e4);
                    for (i, c) in [0x9c4a3f, 0x4a7f9c, 0xb98f3e].into_iter().enumerate() {
                        b.box_(Mat::BASE, d - 0.14, centre + o * 0.413, f + 0.98 + 0.29 * i as f64, 0.012, 0.13, 0.64, c);
                    }
                    b.box_(Mat::RUBBER, d - 0.1, centre + o * 0.405, f + 0.4, 0.012, 0.2, 0.62, 0x22262a);
                }
            }
        }
        if fit.arcade {
            for s in [-1., 1.] {
                self.arcade(centre, s);
            }
        }
        if fit.smoke {
            for [well, e, _] in flights {
                smoke_glass(b, well - e * 2.3, &|u| centre + u, -half + 1.1, half - 1.1, roof);
            }
        }
        // The flights rise beside each other in the middle of the island.
        for &flight in flights {
            self.descent(&|u| centre - 1.37 + u, 2.74, flight);
            self.core_foot(&|u| centre - 1.37 + u, 2.74, flight);
            self.exit_corner(&|u| centre - 1.37 + u, 2.74, flight);
        }
        // Islands have no wall behind them. The plates hang on the stair panels.
        if fit.upright {
            for &[q, e, l] in flights {
                for o in [-1., 1.] {
                    self.plate(q + e * js::min(l - 0.8, 5.3), centre + o * 1.385, o);
                }
            }
        }
        self.inlay(&|u| centre + u, 2. * half, -half + 1.9, half - 1.9);
        // Incheon, photograph 383: a dark course follows the side of the stair.
        if let Some((Inlay::Lines, color)) = fit.inlay {
            for [q, e, l] in flights {
                for s in [-1., 1.] {
                    b.box_(self.stone, q + e * l / 2., centre + s * 1.86, f + 0.004, 0.1, 0.007, l + 0.96, color);
                }
            }
        }
        for d in [a + 0.2, z - 0.2] {
            b.box_(Mat::PAINT, d, centre, (f + y) / 2., 2. * half - 0.4, y - f, 0.05, tint(fit.wall, 1.32));
        }
    }

    /// Grey brick wall with six arches trimmed in red brick, a carved stone panel
    /// on every pier and a bench behind it. Incheon, Naver 220645849211 and
    /// Commons Q497898. Openings 1.9 m wide are estimated from the doors.
    fn arcade(&self, centre: f64, s: f64) {
        let &Self { b, f, mid, roof: top, .. } = self;
        let x = centre + s * 1.76;
        let (deep, open, spring, pitch) = (0.42, 0.95, 1.72, 3.8);
        let (grey, red) = (0x8a888d, 0xa8573c);
        let brick = Wall::Brick.material();
        let at = |d: f64, u: f64, h: f64| b.coord(d, x + u, f + h);
        let face = |p: [Vector3; 4], c: u32| {
            let [p, q, r, t] = p;
            b.quad(brick, p, q, r, t, c, Wall::Brick.pitch());
        };
        for i in js::range_to(0., 6.) {
            let d = mid + (i - 3.) * pitch;
            let l = pitch - open * 2.;
            for o in [-1., 1.] {
                let u = o * deep / 2.;
                face([at(d - l / 2., u, 0.), at(d - l / 2., u, spring), at(d + l / 2., u, spring), at(d + l / 2., u, 0.)], grey);
            }
            // Carved panel in a red frame towards the doors.
            let u = x + s * deep / 2.;
            b.box_(brick, d, u, f + 1.32, 0.05, 1.34, 1.02, red);
            b.box_(Mat::GRANITE, d, u + s * 0.022, f + 1.32, 0.03, 1.2, 0.88, 0x46464a);
            for k in js::range(0., 6.) {
                b.box_(Mat::GRANITE, d, u + s * 0.038, f + 0.86 + k * 0.185, 0.012, 0.035, 0.8, 0x5f5f63);
            }
            self.stool(d, x - s * 0.44);
            for o in [-1., 1.] {
                b.box_(brick, d + o * (l / 2. - 0.12), x, f + spring / 2., deep + 0.04, spring, 0.24, red);
            }
        }
        for i in js::range(0., 6.) {
            let d = mid + (i - 2.5) * pitch;
            let n = 12.;
            let arc = |k: f64, q: f64| (d - js::cos(k * PI / n) * q, spring + js::sin(k * PI / n) * q);
            for o in [-1., 1.] {
                let u = o * deep / 2.;
                let edge = o * (deep / 2. + 0.02);
                for k in js::range(0., n) {
                    let ((g, h), (m, v)) = (arc(k, open), arc(k + 1., open));
                    face([at(g, u, h), at(g, u, top - f), at(m, u, top - f), at(m, u, v)], grey);
                    let ((q, w), (e, j)) = (arc(k, open + 0.24), arc(k + 1., open + 0.24));
                    face([at(g, edge, h), at(q, edge, w), at(e, edge, j), at(m, edge, v)], red);
                }
                // Brickwork over the piers.
                for (q, e) in [(d - pitch / 2., d - open), (d + open, d + pitch / 2.)] {
                    face([at(q, u, spring), at(q, u, top - f), at(e, u, top - f), at(e, u, spring)], grey);
                }
            }
            for k in js::range(0., n) {
                let ((g, h), (m, v)) = (arc(k, open), arc(k + 1., open));
                let (near, far) = (-deep / 2. - 0.02, deep / 2. + 0.02);
                face([at(g, near, h), at(g, far, h), at(m, far, v), at(m, near, v)], red);
            }
        }
        // Plain ends of the wall.
        for o in [-1., 1.] {
            let d = mid + o * (3. * pitch + pitch / 2. - open);
            b.box_(brick, d, x, (f + top) / 2., deep + 0.02, top - f, 0.06, grey);
            let d = mid + o * (3. * pitch + (pitch / 2. - open) / 2.);
            b.box_(brick, d, x, (f + spring + top) / 2., deep, top - f - spring, pitch / 2. - open, grey);
        }
    }

    /// An island with a raised, wavy light well between two low ceilings.
    fn middle(&self, centre: f64, width: f64) {
        let &Self { b, st, fit, labels, a, z, f, mid, roof, .. } = self;
        let half = width / 2.;
        let lip = 1.02;
        let high = roof + 0.42;
        let island = Island { b, ends: [a, z], mid, centre, half, lip, floor: f, roof, high, ceiling: fit.ceiling, wall: fit.wall };
        let wave = |d: f64| island.wave(d);
        let flat = |d: f64| island.flat(d);
        let shade = |d: f64| 0.96 - 0.05 * js::cos((d - mid) * PI / 1.6);
        for s in [-1., 1.] {
            let n = 160.;
            for i in js::range(0., n) {
                let p = a + (z - a) * i / n;
                let q = a + (z - a) * (i + 1.) / n;
                let v = |d: f64, x: f64, h: f64| b.coord(d, centre + s * x, h);
                b.quad(
                    Mat::LIGHT,
                    v(p, half - lip, roof),
                    v(q, half - lip, roof),
                    v(q, wave(q), roof),
                    v(p, wave(p), roof),
                    tint(fit.ceiling, 0.76 * shade((p + q) / 2.)),
                    1.,
                );
                b.quad(
                    Mat::STRIP,
                    v(p, wave(p), roof),
                    v(q, wave(q), roof),
                    v(q, js::max(0., wave(q) - 0.02), roof + 0.16),
                    v(p, js::max(0., wave(p) - 0.02), roof + 0.16),
                    0xf4f6f4,
                    1.,
                );
                b.quad(
                    Mat::LIGHT,
                    v(p, js::max(0., wave(p) - 0.02), roof + 0.16),
                    v(q, js::max(0., wave(q) - 0.02), roof + 0.16),
                    v(q, flat(q), high),
                    v(p, flat(p), high),
                    tint(fit.ceiling, 1.02),
                    1.,
                );
                b.quad(
                    Mat::LIGHT,
                    v(p, flat(p), high),
                    v(q, flat(q), high),
                    v(q, 0., high),
                    v(p, 0., high),
                    tint(fit.ceiling, 0.8),
                    1.,
                );
            }
        }
        island.ceiling();
        island.board();
        for e in [-1., 1.] {
            // Charcoal totems with a name board on both faces.
            let d = mid + e * 6.2;
            b.box_(Mat::PAINT, d, centre, f + 1.3, 0.42, 2.6, 1.5, 0x4b4e54);
            for i in (0..14).map(f64::from) {
                b.box_(Mat::RUBBER, d, centre, f + 0.5 + i * 0.06, 0.43, 0.02, 1.42, 0x2f3236);
            }
            for o in [-1., 1.] {
                b.box_(Mat::LIGHT, d, centre + o * 0.215, f + 1.86, 0.02, 0.7, 1.4, 0x33363a);
                b.face(labels.name_inside(o > 0., !crate::material::WEB_LOOK), d, centre + o * 0.235, f + 1.86, 1.34, 0.66, o * HALF, WHITE, 0.);
            }
            b.face(Mat::SHADOW, d, centre, f + 0.026, 1.4, 2.4, 0., 0xffffff, -HALF);
            for o in [-1., 1.] {
                self.screen(mid + e * 3., centre + o * 1.6, self.above(centre + o * half)[0]);
            }
            island.call(e);
            self.stool(mid + e * 2.6, centre + 0.42);
            self.stool(mid + e * 2.6, centre - 0.42);
            // Fare gates across the end of the platform, then glass doors.
            let g = mid + e * (st.half - 3.4);
            let gates = Gates { b, gate: g, out: e, centre, right: b.course.dir, floor: f, half };
            gates.row();
            super::kw_gimpo::gurae(b, g, e, centre, width, f);
            gates.doors(3.05, roof - f, tint(fit.wall, 1.6));
            // One guide strip runs across from door to door outside the totem and
            // meets another from the fare gates. Photos 6363, 19298 and 30561.
            let away = |q: f64| js::abs(q - mid - e * 8.6);
            let cross = self.gates.iter().copied().reduce(|p, q| if away(q) < away(p) { q } else { p }).unwrap_or(mid);
            let (last, pad) = (mid + e * (st.half - 1.), tint(0xfff0dc, 0.9));
            let wide = [P(centre - half + 0.82, f + 0.0095), P(centre + half - 0.82, f + 0.0095)];
            b.sweep(self.guides(), cross - 0.15, cross + 0.15, &wide, pad, 0.29, 3.2);
            let (p, q) = (cross + e * 0.3, last);
            b.sweep(self.guides(), js::min(p, q), js::max(p, q), &[P(centre - 0.15, f + 0.0095), P(centre + 0.15, f + 0.0095)], pad, 0.29, 3.2);
            b.sweep(self.studs(), cross - 0.3, cross + 0.3, &[P(centre - 0.3, f + 0.0105), P(centre + 0.3, f + 0.0105)], pad, 0.3, 3.2);
        }
        self.inlay(&|u| centre + u, width, -half + 2., half - 2.);
    }
}

/// 짧은 계단의 마지막 단과 판 사이가 2 m보다 넓다. 땅속 역의 천장 높이마다 본다. 판의 두께는 0.04 m다.
#[test]
fn a_person_fits_on_the_last_tread_of_a_short_flight() {
    let (f, y) = (1.124, 6.04);
    for roof in [3.24, 3.3, 3.35, 3.4] {
        let tread = f + SHORT * RISE + 0.008;
        assert!(short_lid(f, y, f + roof) - 0.02 > tread + 2., "{roof}");
    }
    assert!(long_lid(f) - 0.02 > f + CLIMB * RISE + 0.008 + 2.);
}
