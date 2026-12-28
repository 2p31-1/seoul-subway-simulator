//! src/scene/platform-finish.ts
use super::geometry::{Batch, HALF, P, Random, random};
use super::korean_signs::{is_korail, station_font};
use super::open_concrete::tactile;
use super::stations::door_heads::{door_head, door_panes};
use super::stations::line2_finish::Tile;
use super::stations::marble::{SIZE, slabs};
use crate::canvas::{Align, Baseline, Bitmap, Cap, Font, Gradient, Join, Pen, canvas_map_later, css, hex, rgba};
use crate::geom::{self, BoxGeometry, Color, CylinderGeometry, Geometry, color, v2};
use crate::js;
use crate::lines::Line;
use crate::material::{Blending, Mat, Material, Surfaces, WEB_LOOK, mat};
use crate::scene::materials::maps;
use crate::texture::Texture;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Wall {
    Square,
    /// The same tile at half the size.
    Mosaic,
    /// Hexagons 6 cm across.
    Hex,
    Brick,
    /// Bonded tiles three times as long as high (Line 1).
    Slim,
    /// The same tile as `Brick` without a bond.
    Course,
    Upright,
    /// Narrow tiles on end, every other one half a tile higher.
    Stave,
    /// Three courses of 0.2 by 0.3 m tiles.
    Wide,
    Panel,
    /// Glazed metal sheets.
    Sheet,
    /// Folded steel sheet.
    Ribbed,
    Marble,
    /// Express Bus Terminal, app only.
    Folded,
    Granite,
    /// White lumps of feldspar a centimetre or two across in a dark net, app only.
    Coarse,
    Speckle,
    Board,
    Clay,
    Herringbone,
    /// Rough blocks of grey stone in courses.
    Ashlar,
    /// Brown and cream bricks in zigzags.
    Lozenge,
    /// Low tiles between upright brown strips.
    Pilaster,
}
impl Wall {
    pub fn material(self) -> Mat {
        match self {
            Wall::Square => mat("wall-square"),
            Wall::Mosaic => mat("wall-mosaic"),
            Wall::Hex => mat("wall-hex"),
            Wall::Brick => mat("wall-brick"),
            Wall::Slim => mat("wall-slim"),
            Wall::Course => mat("wall-course"),
            Wall::Upright => mat("wall-upright"),
            Wall::Stave => mat("wall-stave"),
            Wall::Wide => mat("wall-wide"),
            Wall::Panel => mat("wall-panel"),
            Wall::Sheet => mat("wall-sheet"),
            Wall::Ribbed => mat("wall-ribbed"),
            Wall::Marble => mat("wall-marble"),
            Wall::Folded => mat("wall-folded"),
            Wall::Granite => mat("wall-granite"),
            Wall::Coarse => mat("wall-coarse"),
            Wall::Speckle => mat("wall-speckle"),
            Wall::Board => mat("wall-board"),
            Wall::Clay => mat("wall-clay"),
            Wall::Herringbone => mat("wall-herringbone"),
            Wall::Ashlar => mat("wall-ashlar"),
            Wall::Lozenge => mat("wall-lozenge"),
            Wall::Pilaster => mat("wall-pilaster"),
        }
    }
    /// Length of one texture repeat in metres.
    pub fn pitch(self) -> f64 {
        match self {
            Wall::Square => 0.8,
            Wall::Mosaic => 0.4,
            Wall::Hex => 0.42,
            Wall::Brick | Wall::Slim => 0.4,
            Wall::Course => 0.4,
            Wall::Upright | Wall::Stave => 0.4,
            Wall::Wide => 0.6,
            Wall::Panel => 1.2,
            Wall::Sheet => 1.44,
            Wall::Ribbed => 0.48,
            Wall::Marble | Wall::Folded => 2.4,
            Wall::Granite => 1.6,
            Wall::Coarse => 1.8,
            Wall::Speckle => 1.2,
            Wall::Board => 0.9,
            Wall::Clay => 1.2,
            Wall::Herringbone => 0.374,
            Wall::Ashlar => 1.6,
            Wall::Lozenge => 2.4,
            Wall::Pilaster => 1.92,
        }
    }
}
pub const PAVING: Mat = mat("paving");
/// The same stone on open platforms, walked on in the rain.
pub const OPEN_PAVING: Mat = mat("paving-open");
/// The polished stone of the surface platforms of Line 1. Their roofless ends get wet.
pub const WORN_PAVING: Mat = mat("paving-worn");
/// The same stone polished like a mirror.
pub const GLOSS_PAVING: Mat = mat("paving-gloss");
/// The same stone worn by many feet, and as rough as fired tiles. For ticket halls.
pub const SOFT_PAVING: Mat = mat("paving-soft");
pub const MATT_PAVING: Mat = mat("paving-matt");
/// Speckled granite without joints. The walls draw their own slabs.
pub const WALL_GRAIN: Mat = mat("wall-grain");
pub const ROOF_DECK: Mat = mat("roof-deck");
/// Grey concrete blocks in a herringbone on the low platforms of Yangpyeong and Yongmun
/// (53659, 53825). The picture covers 1.6 m, a block is 0.2 by 0.1 m, est.
pub const BLOCK_PAVING: Mat = mat("paving-block");
/// Tubes under an open roof. The world switches them off by day.
pub const CANOPY_LAMP: Mat = mat("canopy-lamp");
pub const PAVING_PITCH: f64 = 1.6;
/// Granite of Line 9, whose dark grains show from several steps away
/// (photographs 730, 737, 27791). Slabs of 0.6 m, judged by the tactile pads.
pub const GRAIN_PAVING: Mat = mat("paving-grain");
pub const GRAIN_PITCH: f64 = 2.4;
/// The granite of Line 9 with its dark and white flecks: square slabs, and slabs laid in bond
/// across the platform.
pub const FLECK_PAVING: Mat = mat("paving-fleck");
pub const FLECK_BOND: Mat = mat("paving-fleck-bond");
/// Long narrow slabs of grey slate in the hall of Hanseong Baekje (19277, 24127,
/// 25715). Their size is judged by the tactile pads.
pub const PLANK_PAVING: Mat = mat("paving-plank");
/// Charcoal slate with a split face, slabs of 0.6 by 0.3 m in running bond, in the halls of the
/// airport railway in town and of the Gyeongui Line above it (25880, 24863, 26762).
pub const SLATE_PAVING: Mat = mat("paving-slate");
pub const CEILING: Mat = mat("ceiling-panel");
/// Share of the ceiling factors of Lines 5 to 8 that is still wanted. They
/// were set when a face that looks down had half of its present light.
pub fn ceiling_glow(own: f64) -> f64 {
    if WEB_LOOK || own == 1. { own } else { js::max(1., own * 0.56) }
}
/// The same share for the light on the ceilings of ticket halls. In photographs of 37 of them
/// the ceiling is darker than the floor (0.84 of its shade), the scene had 1.19.
pub const HALL_GLOW: f64 = if WEB_LOOK { 1. } else { 0.56 };
/// The same share for platform ceilings painted with their own light, on Line 9, the two Incheon
/// lines and the Seohae Line. The scene had them at 1.0 to 1.1 of the floor's shade,
/// photographs of the same stations at 0.74 to 0.89.
pub const OWN_GLOW: f64 = if WEB_LOOK { 1. } else { 0.56 };
pub const CEILING_PITCH: f64 = 1.2;
/// Lacquered boards across a platform ceiling, on the same repeat.
pub const CEILING_BOARD: Mat = mat("ceiling-board");
/// Pressed panels with one shallow round boss each.
pub const CEILING_BOSS: Mat = mat("ceiling-boss");
pub const BOSS_PITCH: f64 = 0.75;
/// Thin metal sheets with rows of small waves, 0.6 m square.
pub const CEILING_SCALE: Mat = mat("ceiling-scale");
pub const SCALE_PITCH: f64 = 0.6;
/// Soft-cornered panels between sunken grooves (Banghwa 808, 4549, 5661). The
/// side is estimated against the columns beside them.
pub const CEILING_CUSHION: Mat = mat("ceiling-cushion");
pub const CUSHION_PITCH: f64 = 0.94;
/// Mirror image of one ceiling tube in polished stone.
pub const GLINT: Mat = mat("glint");
/// Lamplight on the tiled columns of lines 5 and 6. Against the floor they
/// were a tenth darker than on six photographs.
pub const POST_LIGHT: f64 = 1.22;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Posts {
    All,
    Stairs,
    /// One square pier where the stairs land.
    Foot,
    None,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Clad {
    Tile,
    /// Upright tiles in pairs between dark joints, in ticket halls only.
    Slat,
    /// Small square tiles.
    Small,
    /// Narrow upright tiles, each file half a tile off the next.
    Bond,
    Brick,
    Panel,
    Steel,
    Marble,
    Stone,
    /// Glazed reeds around the shaft.
    Reed,
    /// Narrow upright flutes from foot to head, without joints.
    Rib,
}

/// Joints of the enamelled sheets round a column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelJoints {
    /// Sheets one over the other, and round the shaft.
    pub courses: f64,
    pub files: u32,
    pub tone: u32,
}
/// Counted on one photograph of each station named here. The files hidden behind
/// the shaft are an estimate, and so is the rule for the other stations.
pub fn panel_joints(route: &str, id: &str) -> PanelJoints {
    let sheets = |courses, files, tone| PanelJoints { courses, files, tone };
    match (route, id) {
        ("K6", "626") => sheets(3., 4, 0x2e2a20),              // #28020
        ("K6", "635") => sheets(4., 4, 0x2c2c2e),              // #26695
        ("K6", "636") => sheets(3., 4, 0x9a4a30),              // #24541
        ("K7", "717") => sheets(3., 4, 0x3c3c3a),              // #2995
        ("K8", "811") => sheets(5., 6, 0xa3a49f),              // #24682
        ("K8", "814") => sheets(3., 6, 0x2f5560),              // #28646
        ("K8", "815") => sheets(4., 4, 0x8c5a4c),              // #20173
        ("K8", "817") => sheets(6., 6, 0x3c3b22),              // #24768, #41522
        ("K8", "820") => sheets(5., 6, 0xa89c96),              // #18800
        ("K3", "309") => sheets(4., 4, 0xb4b4b2),              // #30278
        ("K3", "352") => sheets(3., 4, 0x9c9484),              // #28468
        _ if line(route).is_some_and(|n| n <= 8) => sheets(4., 4, 0x77767a),
        _ => sheets(4., 0, 0x77767a),
    }
}
/// Marking at the doors: red studs in the strip, yellow pads without one, or a
/// strip that stays yellow.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Doors {
    Studs,
    Pads,
    /// Only the arrows.
    Line,
    /// Only the arrows, on the stone of Incheon Lines 1 and 2.
    #[serde(skip)]
    Arrows,
    /// One row of pads, only drawn on Korail platforms.
    #[serde(skip)]
    Single,
}
/// A single row of columns down the middle of an island.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "serde_json::Value")]
pub enum Row {
    Single,
    /// The floor bands and the name sheets join the columns as well.
    Centre,
}
impl TryFrom<serde_json::Value> for Row {
    type Error = String;
    fn try_from(value: serde_json::Value) -> Result<Self, String> {
        match &value {
            v if v.as_u64() == Some(1) => Ok(Row::Single),
            v if v.as_str() == Some("centre") => Ok(Row::Centre),
            v => Err(format!("row {v}")),
        }
    }
}
/// Barrier on the platform edge where no train stops.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Barrier {
    Rail,
    /// Upright bars between two tubes.
    Bars,
    Glass,
    Mesh,
    Smoke,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation<'a> {
    route: &'a str,
    #[serde(borrow)]
    ids: Vec<&'a str>,
    wall: Option<Wall>,
    posts: Option<Posts>,
    /// Columns of the platform against the wall where a station has both an
    /// island and a side platform.
    facing: Option<Posts>,
    row: Option<Row>,
    clad: Option<Clad>,
    radius: Option<f64>,
    capital: Option<bool>,
    slab: Option<&'a str>,
    stripes: Option<Vec<&'a str>>,
    drum: Option<&'a str>,
    guide: Option<bool>,
    doors: Option<Doors>,
    patch: Option<bool>,
    lead: Option<bool>,
    trail: Option<bool>,
    floor: Option<Tile>,
    inlay: Option<&'a str>,
    seats: Option<Vec<&'a str>>,
    #[serde(rename = "seatsBack")]
    seats_back: Option<Vec<&'a str>>,
    ledge: Option<&'a str>,
    #[serde(rename = "ledgeTop")]
    ledge_top: Option<&'a str>,
    stools: Option<bool>,
    through: Option<Barrier>,
    vending: Option<&'a str>,
    hoops: Option<bool>,
    #[serde(rename = "bandHeight")]
    band_height: Option<f64>,
    collar: Option<bool>,
    seams: Option<bool>,
}
#[derive(Clone, Copy, Default)]
struct Known {
    wall: Option<Wall>,
    posts: Option<Posts>,
    facing: Option<Posts>,
    row: Option<Row>,
    clad: Option<Clad>,
    radius: Option<f64>,
    capital: Option<bool>,
    slab: Option<u32>,
    stripes: Option<&'static [u32]>,
    drum: Option<u32>,
    guide: Option<bool>,
    doors: Option<Doors>,
    patch: Option<bool>,
    lead: Option<bool>,
    trail: Option<bool>,
    floor: Option<Tile>,
    inlay: Option<u32>,
    seats: Option<&'static [u32]>,
    seats_back: Option<&'static [u32]>,
    ledge: Option<u32>,
    ledge_top: Option<u32>,
    stools: Option<bool>,
    through: Option<Barrier>,
    vending: Option<u32>,
    hoops: Option<bool>,
    band_height: Option<f64>,
    collar: Option<bool>,
    seams: Option<bool>,
}
impl Known {
    /// What `later` says goes before what is known so far.
    fn with(self, later: Known) -> Known {
        Known {
            wall: later.wall.or(self.wall),
            posts: later.posts.or(self.posts),
            facing: later.facing.or(self.facing),
            row: later.row.or(self.row),
            clad: later.clad.or(self.clad),
            radius: later.radius.or(self.radius),
            capital: later.capital.or(self.capital),
            slab: later.slab.or(self.slab),
            stripes: later.stripes.or(self.stripes),
            drum: later.drum.or(self.drum),
            guide: later.guide.or(self.guide),
            doors: later.doors.or(self.doors),
            patch: later.patch.or(self.patch),
            lead: later.lead.or(self.lead),
            trail: later.trail.or(self.trail),
            floor: later.floor.or(self.floor),
            inlay: later.inlay.or(self.inlay),
            seats: later.seats.or(self.seats),
            seats_back: later.seats_back.or(self.seats_back),
            ledge: later.ledge.or(self.ledge),
            ledge_top: later.ledge_top.or(self.ledge_top),
            stools: later.stools.or(self.stools),
            through: later.through.or(self.through),
            vending: later.vending.or(self.vending),
            hoops: later.hoops.or(self.hoops),
            band_height: later.band_height.or(self.band_height),
            collar: later.collar.or(self.collar),
            seams: later.seams.or(self.seams),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Finish {
    pub wall: Wall,
    pub posts: Posts,
    pub row: Option<Row>,
    pub clad: Clad,
    pub radius: f64,
    /// Square head that spreads under the ceiling.
    pub capital: bool,
    /// Colour of backless timber slab benches.
    pub slab: Option<u32>,
    /// Every third column is painted in the first colour, with upright bands of
    /// the others in turn.
    pub stripes: Option<&'static [u32]>,
    /// A stout round column stands at the foot of the stairs, with a painted
    /// hoop in this colour.
    pub drum: Option<u32>,
    pub round: Option<bool>,
    pub guide: bool,
    pub doors: Option<Doors>,
    /// A second row of yellow slabs behind the studs of every door.
    pub patch: bool,
    /// Ribbed slabs from the door nearest the stairs to their first step.
    pub lead: bool,
    /// A yellow tactile line runs inside the railing where no train stops.
    pub trail: bool,
    pub wood: bool,
    pub cabinet: bool,
    /// Lamplight on the ceiling.
    pub ceiling: f64,
    /// Tile floor in place of the stone paving.
    pub floor: Option<Tile>,
    /// Bands across the platform at every column.
    pub inlay: Option<u32>,
    /// Colours of moulded single seats on the wall ledge, in order.
    pub seats: Option<&'static [u32]>,
    /// The platform of trains towards the first stop, where it differs.
    pub seats_back: Option<&'static [u32]>,
    pub ledge: Option<u32>,
    pub ledge_top: Option<u32>,
    /// Separate stools of folded steel sheet instead of a bench.
    pub stools: bool,
    pub through: Option<Barrier>,
    /// Drinks machine of this colour and a glazed bottle bank by the wall.
    pub vending: Option<u32>,
    /// Two polished steel hoops round tiled columns.
    pub hoops: bool,
    /// Middle of the coloured band above the platform.
    pub band_height: f64,
    /// Raised rings under the ceiling.
    pub collar: bool,
    /// Glossy panels with four upright joints round a column.
    pub seams: bool,
    /// Width of the tiles round a column.
    pub tile_width: f64,
    /// Height of the metal foot of a column.
    pub plinth: Option<f64>,
}

// Several rows may describe one station. Later ones add to it.
static KNOWN: LazyLock<HashMap<(&str, &str), Known>> = LazyLock::new(|| {
    let rows: Vec<Observation<'static>> =
        serde_json::from_str(include_str!("../data/platform-finish.json")).unwrap();
    let mut known = HashMap::<_, Known>::new();
    let hex = |c: &str| u32::from_str_radix(&c[1..], 16).unwrap();
    // The table lives as long as the program, and so do its lists.
    let list = |colors: Vec<&str>| -> &'static [u32] { colors.into_iter().map(hex).collect::<Vec<_>>().leak() };
    for row in rows {
        let (seats, back, stripes) = (row.seats.map(list), row.seats_back.map(list), row.stripes.map(list));
        for id in row.ids {
            // A row that names a branch stays with that branch.
            let k = known.entry((row.route, id)).or_default();
            *k = k.with(Known {
                wall: row.wall,
                posts: row.posts,
                facing: row.facing,
                row: row.row,
                clad: row.clad,
                radius: row.radius,
                capital: row.capital,
                slab: row.slab.map(hex),
                stripes,
                drum: row.drum.map(hex),
                guide: row.guide,
                doors: row.doors,
                patch: row.patch,
                lead: row.lead,
                trail: row.trail,
                floor: row.floor,
                inlay: row.inlay.map(hex),
                seats,
                seats_back: back,
                ledge: row.ledge.map(hex),
                ledge_top: row.ledge_top.map(hex),
                stools: row.stools,
                through: row.through,
                vending: row.vending.map(hex),
                hoops: row.hoops,
                band_height: row.band_height,
                collar: row.collar,
                seams: row.seams,
            });
        }
    }
    // Yongsan had an unbroken yellow row with red studs at the doors until 2017
    // (26716, 27775). Since 2022 only yellow pads lie there (38166, 29854), as in the file.
    if WEB_LOOK && let Some(k) = known.get_mut(&("Kc", "K110")) {
        k.doors = None;
    }
    if !WEB_LOOK {
        known.entry(("K7", "734")).or_default().wall = Some(Wall::Folded);
    }
    known
});

/// Branch and express services share the stations of their line.
fn trunk(route: &str) -> &str {
    route.get(..2).unwrap_or(route)
}
/// The digit after `K`.
fn line(route: &str) -> Option<u8> {
    let [b'K', n, ..] = route.as_bytes() else { return None };
    n.is_ascii_digit().then(|| n - b'0')
}
/// Lines 5 to 8 opened between 1995 and 2001 with one kit of parts. The
/// later extensions to Hanam, Bucheon and Byeollae use large panels.
pub fn second_phase(route: &str, id: &str) -> bool {
    // Codes with a letter other than P or a dash are outside every range.
    let n = id.replacen('P', "", 1).parse::<u32>().unwrap_or(0);
    let within = |from, to| (from..=to).contains(&n);
    line(route) == Some(5) && (within(1, 553) || id.starts_with('P'))
        || route == "K6" && within(1, 647)
        || route == "K7" && within(709, 750)
        || route == "K8" && within(810, 827)
}
/// Gyeongui–Jungang, Suin–Bundang and Gyeongchun surface platforms share
/// folded roof decks, timber slab benches and red studs at the doors.
pub fn railway_open(route: &str) -> bool {
    matches!(route.as_bytes(), [b'K', b'c' | b'd' | b'f', ..])
}
/// Daytime photographs of these lines show the platform tubes switched off.
pub fn unlit_by_day(route: &str) -> bool {
    matches!(route.as_bytes(), [b'K', b'c' | b'f', ..])
}
/// Open platforms with orange pads at the doors and no line along them: the
/// Gyeonggang line, the Suin line outside its stretch shared with Line 4,
/// Cheongnyangni, Wangsimni and Gwanggyo. Photographs 362, 371 to 373, 583,
/// 4224, 6023, 18820, 29122, 30122, 30127, 39003, 40746 and 46508.
pub fn orange_pads(route: &str, id: &str) -> bool {
    match route {
        "Kh" => true,
        "Kg" => id == "D19",
        "Kd" => matches!(id[1..].parse(), Ok(209 | 210 | 248..=252 | 254 | 257..=267)),
        // Rebuilt with the screen doors (#18516, #24865, #42792, #18775).
        "K4" => matches!(id, "446" | "450" | "452" | "455" | "456"),
        _ => false,
    }
}
/// Surface platforms of Line 4 that keep the line along the edge and lay red
/// studs with dark arrows across each doorway (#19357, #6583, #19358, #38612, #18773,
/// #951, #294, #6692). At Hanyang University at Ansan the edge of the Suin line
/// has short pads, and so has track 1 of Ansan, which is not told apart here.
/// Dobongsan on Line 7 has the studs too (832, 6839, 41197).
pub fn red_doorways(route: &str, id: &str) -> bool {
    matches!((route, id), ("K4", "444" | "445" | "447" | "448" | "449" | "451" | "453" | "454") | ("Kd", "K253" | "K255" | "K256"))
        || !WEB_LOOK && route == "K7" && id == "710"
}
/// Orange pads in a single row, with the doors numbered on them. Gwanggyo has
/// two rows.
pub fn orange_row(route: &str, id: &str) -> bool {
    route != "Kg" && orange_pads(route, id)
}
/// Gyeonggang open platforms use the same slab benches in a redder varnish.
pub fn slab_route(route: &str) -> bool {
    railway_open(route) || route == "Kh"
}
/// Backless timber slab on two steel blocks, with a pair of low arm rests.
pub fn slab_bench(b: &Batch, d: f64, x: f64, f: f64, wood: u32) {
    // Dark blocks at Sangok and Seoknam (6655, 6658, 6360, 6357).
    let dark = !crate::material::WEB_LOOK && matches!(&*b.course.nearest(d).stop.code, "760" | "761") && b.course.line.code == "K7";
    let leg = if dark { 0x3a3b3d } else { 0xa3a7a8 };
    b.box_(Mat::PAINT, d, x, f + 0.415, 0.46, 0.07, 1.8, wood);
    for o in [-1., 1.] {
        b.box_(if dark { Mat::PAINT } else { Mat::STEEL }, d + o * 0.58, x, f + 0.19, 0.34, 0.38, 0.1, leg);
        for q in [-0.13, 0.13] {
            b.box_(Mat::STEEL, d + o * 0.3, x + q, f + 0.49, 0.024, 0.09, 0.024, 0xb9bdbe);
        }
        b.box_(Mat::STEEL, d + o * 0.3, x, f + 0.54, 0.284, 0.024, 0.03, 0xb9bdbe);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.3, 3., 0., 0xffffff, -HALF);
}
/// Bent tube rails beside a track where no train stops. Each length stops
/// short of the door positions, where the platform is left open. `s` points inwards.
#[allow(clippy::too_many_arguments)]
pub fn through_rail(b: &Batch, doors: &[f64], start: f64, end: f64, edge: f64, s: f64, f: f64, width: f64, kind: Barrier) {
    let x = edge + s * 0.21;
    let steel = 0xa9adad;
    let mut at = doors.to_vec();
    js::sort_by(&mut at, |p, q| p - q);
    // Carry the same rhythm to both ends of the platform.
    while at[0] - 4.9 > start {
        at.insert(0, at[0] - 4.9);
    }
    while at[at.len() - 1] + 4.9 < end {
        at.push(at[at.len() - 1] + 4.9);
    }
    let tube = |a: f64, z: f64, h: f64, r: f64| {
        let ring = [P(x - r, f + h - r), P(x - r, f + h + r), P(x + r, f + h + r), P(x + r, f + h - r), P(x - r, f + h - r)];
        b.sweep(Mat::STEEL, a, z, &ring, steel, 1., 3.2);
    };
    for pair in at.windows(2) {
        let a = pair[0] + width / 2. + 0.18;
        let z = pair[1] - width / 2. - 0.18;
        if z - a < 0.9 {
            continue;
        }
        tube(a + 0.12, z - 0.12, 1.16, 0.022);
        if kind == Barrier::Rail {
            for h in [0.42, 0.79] {
                tube(a, z, h, 0.014);
            }
        }
        for (d, o) in [(a, 1.), (z, -1.)] {
            b.pole(Mat::STEEL, d, x, f + 0.52, 0.023, 1.04, steel);
            b.rod(Mat::STEEL, b.coord(d, x, f + 1.03), b.coord(d + o * 0.13, x, f + 1.16), 0.044, steel, 0.);
            b.box_(Mat::STEEL, d, x, f + 0.012, 0.13, 0.024, 0.13, 0x8d9192);
        }
        if z - a > 2.4 {
            b.pole(Mat::STEEL, (a + z) / 2., x, f + 0.58, 0.021, 1.14, steel);
        }
        if kind == Barrier::Rail {
            continue;
        }
        tube(a, z, 0.17, 0.014);
        if kind == Barrier::Bars {
            // Upright bars between two tubes at Neunggok and Mangu (27939, 26728).
            let n = js::round((z - a) / 0.17);
            tube(a, z, 1.02, 0.012);
            for k in js::range(1., n) {
                b.box_(Mat::STEEL, a + (z - a) * k / n, x, f + 0.595, 0.018, 0.85, 0.018, steel);
            }
            continue;
        }
        let pane = match kind {
            Barrier::Rail | Barrier::Bars => continue,
            Barrier::Glass => 0xb9cfc6,
            Barrier::Smoke => 0x4d6063,
            Barrier::Mesh => 0x86b79a,
        };
        b.sweep(Mat::PAINT, a + 0.05, z - 0.05, &[P(x, f + 0.2), P(x, f + 1.08)], pane, 1., 3.2);
    }
}

/// Square column head, flared by `flare` from the shaft to a flat slab at `top`.
pub fn column_head(b: &Batch, d: f64, x: f64, top: f64, r: f64, flare: f64, color: u32) {
    let (low, high) = (r + 0.03, r + flare);
    let (y, h) = (top - 0.46, top - 0.13);
    let at = |k: usize, s: f64, v: f64| b.coord(d + [1., 1., -1., -1.][k % 4] * s, x + [-1., 1., 1., -1.][k % 4] * s, v);
    for k in 0..4 {
        b.quad(Mat::BASE, at(k, low, y), at(k + 1, low, y), at(k + 1, high, h), at(k, high, h), color, 1.);
    }
    b.box_(Mat::BASE, d, x, top - 0.065, high * 2., 0.13, high * 2., color);
}

/// Jonggak: only the platform towards Cheongnyangni has large panels (#53,
/// #62, 2024); the other one kept its bricks (#33742).
pub fn refaced(route: &str, id: &str, dir: f64) -> bool {
    route.starts_with("K1") && id == "131" && dir < 0.
}
/// None for the Tokyo lines, which keep their own finishes.
pub fn platform_finish(route: &str, id: &str, side: f64, dir: f64) -> Option<Finish> {
    if !route.starts_with('K') {
        return None;
    }
    let second = second_phase(route, id);
    let number = line(route).unwrap_or(0);
    let metro = (1..=4).contains(&number);
    let own = |route| KNOWN.get(&(route, id)).copied().unwrap_or_default();
    let known = if route.len() > 2 { own(trunk(route)).with(own(route)) } else { own(route) };
    Some(Finish {
        wall: known.wall.filter(|_| !refaced(route, id, dir)).unwrap_or(if refaced(route, id, dir) {
            Wall::Panel
        } else if number == 2 {
            Wall::Brick
        } else if route == "Kl" {
            Wall::Sheet
        } else if second || metro || route == "Ka" {
            Wall::Square
        } else {
            Wall::Panel
        }),
        // Side platforms only widen around columns where the stairs come down.
        posts: known.facing.filter(|_| side < 0.).or(known.posts).unwrap_or(if side < 0. { Posts::Stairs } else { Posts::All }),
        row: known.row,
        clad: known.clad.unwrap_or(if second || matches!(number, 3 | 4) { Clad::Tile } else { Clad::Panel }),
        radius: known.radius.unwrap_or(if second { 0.53 } else if metro { 0.48 } else { 0.44 }),
        capital: known.capital == Some(true),
        slab: known.slab,
        stripes: known.stripes,
        drum: known.drum,
        round: (second || route == "K3").then_some(true),
        guide: known.guide.unwrap_or(!second && !metro && !["Ka", "Ki", "Kl", "Kn"].contains(&route)),
        doors: known.doors.or(if second {
            Some(Doors::Studs)
        } else {
            ["Ki", "Kl", "Km", "Kn"].contains(&route).then_some(Doors::Pads)
        }),
        patch: known.patch == Some(true),
        lead: known.lead == Some(true),
        trail: known.trail == Some(true),
        wood: second,
        cabinet: second || metro,
        // The ceilings of lines 5 and 6 were read under lit lamps. The lamps of the
        // scene shine down on the floor, see docs/seoul-platform-form.md.
        // White metal panels, nearly as bright as the walls (30627, 30630).
        ceiling: if matches!(number, 5 | 6) {
            1.5
        } else if route == "Kl" {
            1.3
        } else {
            1.
        },
        floor: known.floor,
        inlay: known.inlay,
        seats: known.seats,
        seats_back: known.seats_back,
        ledge: known.ledge,
        ledge_top: known.ledge_top,
        stools: known.stools == Some(true),
        through: known.through,
        vending: known.vending,
        hoops: known.hoops == Some(true),
        band_height: known.band_height.unwrap_or(2.36),
        collar: known.collar == Some(true),
        seams: known.seams == Some(true),
        tile_width: TILE_WIDTH,
        // Columns of lines 7 and 8 stand on a low foot in every photograph.
        plinth: matches!(number, 7 | 8).then_some(0.1),
    })
}

/// Columns of narrow red bricks on end with courses of granite between them.
/// Their sheet carries its own colours. Seoul Grand Park (38690, 24672).
pub fn staves(route: &str, id: &str) -> bool {
    !WEB_LOOK && route.starts_with("K4") && id == "437"
}
/// One repeat of those columns: sixteen bricks of 0.067 by 0.17 m side by side, two
/// courses of them and one of granite 0.11 m high, 0.45 m in all. The lowest granite
/// lies 0.42 m above the floor. Measured against the girth of the shaft.
const STAVE_RISE: f64 = 0.45;
fn stave(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#5b534d"));
    c.fill_rect(0., 0., w, h);
    let up = |y: f64| h * (1. - y / STAVE_RISE);
    let rng = random(437.);
    let clay = ["#b07a67", "#a56f5d", "#b9836f", "#aa7462", "#9f6a59", "#c39480", "#b27d6a"].map(css);
    let file = w / 16.;
    for low in [0.025, 0.195] {
        for i in 0..16 {
            c.set_fill_style(clay[(rng.next() * 7.) as usize]);
            c.fill_rect(i as f64 * file + file * 0.03, up(low + 0.17) + 1.6, file * 0.94, h * 0.17 / STAVE_RISE - 3.2);
        }
    }
    // The granite runs on over the edge of the sheet.
    for (low, high) in [(0.365, 0.45), (0., 0.025)] {
        for i in 0..4 {
            c.set_fill_style(css("#c8c5be"));
            c.fill_rect(i as f64 * w / 4. + 1.4, up(high), w / 4. - 2.8, up(low) - up(high));
        }
        let grain = ["#8f8c8890", "#f0eeea90", "#6f6c6980"].map(css);
        for n in 0..(9000. * (high - low) / 0.11) as usize {
            c.set_fill_style(grain[n % 3]);
            let (x, y) = (rng.next() * w, up(low + rng.next() * (high - low)));
            c.fill_rect(x, y, 2.4, 1.8);
        }
    }
}
/// Usual width of the tiles round a column. They are three times as tall as wide:
/// 28531, 28601, 27504, 28424, 28019 and 20136 (Line 5), 18785, 20151 and 20149
/// (Line 6), 25404 and 25405 (Line 7), 24600, 28446 and 27944 (Line 3).
pub const TILE_WIDTH: f64 = if WEB_LOOK { 0.1 } else { 0.2 / 3. };
/// Unit post whose tiles keep their size whatever its girth and height. Whole
/// tiles go round it, so no seam shows.
pub fn tile_shaft(radius: f64, height: f64, round: bool, wide: f64) -> Arc<Geometry> {
    type Shafts = HashMap<(bool, i64, i64), Arc<Geometry>>;
    static SHAFTS: LazyLock<Mutex<Shafts>> = LazyLock::new(Default::default);
    let around = js::round(if round { 2. * js::PI * radius / wide } else { 2. * radius / wide });
    let up = js::round(height / 0.05);
    let make = || {
        let mut shape = if round { CylinderGeometry(&[0.5, 0.5, 1., 28., 1.]) } else { BoxGeometry(&[]) };
        for v in &mut shape.vertices {
            let [s, t] = v.uv;
            v.uv = [(s as f64 * (around / 4.)) as f32, (t as f64 * (up / 16.)) as f32];
        }
        Arc::new(shape.bound())
    };
    SHAFTS.lock().unwrap().entry((round, around as i64, up as i64)).or_insert_with(make).clone()
}
/// Lamplight on a wall as (height above the rail, level), from the skirting to
/// the slab. The walls of lines 5 and 6 are lit more evenly: on six platform
/// photographs the tiles low on the wall are as bright as those at eye level.
pub fn wall_light(route: &str, top: f64) -> [(f64, f64); 5] {
    if matches!(line(route), Some(5 | 6)) {
        [(-0.36, 0.3), (0.86, 0.8), (1.36, 1.12), (2.7, 1.4), (top, 0.8)]
    } else {
        [(-0.36, 0.19), (0.86, 0.52), (1.36, 0.83), (2.7, 1.19), (top, 0.53)]
    }
}

/// Multiplies the yellow tactile sheets. Matched to platform photographs by eye.
pub const TACTILE_TINT: u32 = 0xf6ecdc;
const TONE: [&str; 4] = ["#eeeeec", "#e6e6e4", "#ebebe9", "#e3e3e1"];
const SQUARE_GRID: usize = 4;
const PAVING_INSET: f64 = 1.; // Half the joint, in colour texels.

/// Signed UV distance to the nearest joint, including the seam of the sheet.
fn square_offset(t: f64) -> f64 {
    let tile = t * SQUARE_GRID as f64;
    (tile - tile.round()) / SQUARE_GRID as f64
}

/// A shallow V at the boundaries of four tiles in each direction. The inset
/// is half its width in UV and the grade is rise over run. On the floor a
/// groove is only half an output texel wide. Integrate over the half texel
/// covered by each sample of maps::normal, even at the wrap and at crossings.
fn square_normal(source: &Texture, size: u32, inset: f64, grade: f64) -> Arc<Texture> {
    let radius = 0.25 / f64::from(size);
    let profile = |t: f64| {
        let d = square_offset(t);
        if d.abs() >= inset + radius {
            return (1., 0.);
        }
        let height = |x: f64| (x.abs() / inset).min(1.);
        let integral = |x: f64| if x.abs() < inset { x * height(x) * 0.5 } else { x - x.signum() * inset * 0.5 };
        let (a, b) = (d - radius, d + radius);
        let mean = (integral(b) - integral(a)) / (2. * radius);
        (mean, (height(b) - height(a)) * grade * inset / (2. * radius))
    };
    maps::normal(source, size, size, |u, v| {
        // The height is a product so crossing grooves never double the depth.
        let ((x, dx), (y, dy)) = (profile(u), profile(v));
        [dx * y, dy * x]
    })
}

fn square_maps(source: &Texture, size: u32, inset: f64, grade: f64) -> (Option<Arc<Texture>>, Option<Arc<Texture>>) {
    if WEB_LOOK {
        return (None, None);
    }
    let normal = square_normal(source, size, inset, grade);
    // Estimated wear on the stone just beyond the joint. Keep the grout and
    // the broad flat faces at their original roughness. Taking only the nearer
    // edge keeps a crossing from receiving the polish of two separate edges.
    let roughness = maps::roughness(source, size, size, |u, v| {
        let from_edge = (square_offset(u).abs().min(square_offset(v).abs()) - inset) * f64::from(size);
        let wear = (1. - (from_edge - 1.5).abs()).max(0.);
        1. - 0.03 * wear
    });
    (Some(normal), Some(roughness))
}

// 16 stones on 512 px. Polished granite and terrazzo keep a fine speckle.
// The joints are twice as wide here as the 3 mm of the photographs (26802,
// 30121, 42796), and so drawn half as dark.
fn paving(c: &Pen, w: f64, h: f64) {
    if !WEB_LOOK {
        // 1.6 mm for each pixel: joints of 3 mm in their true tone, and chips close together
        // as in 25377, 28601, 29413 and 35261. The mean stays within 2 % of the coarse picture, so
        // the floor colours of the stations still hold. On the screen the chips keep a third of
        // their contrast. On platform photographs of Lines 3 to 6 they stand out of the floor by
        // 0.05 to 0.07 of its shade (20126, 20106, 18752), before by 0.024 in the scene.
        c.set_fill_style(css("#6b6761"));
        c.fill_rect(0., 0., w, h);
        let tone = ["#fffefd", "#f6f7f6", "#fdfbf8", "#f0eee9"].map(css);
        let (width, height) = (w / SQUARE_GRID as f64, h / SQUARE_GRID as f64);
        let gap = PAVING_INSET;
        for (i, j) in (0..SQUARE_GRID).flat_map(|i| (0..SQUARE_GRID).map(move |j| (i, j))) {
            c.set_fill_style(tone[(i * 3 + j * 2 + (i * j) % 3) % 4]);
            c.fill_rect(i as f64 * width + gap, j as f64 * height + gap, width - 2. * gap, height - 2. * gap);
        }
        // Worn floors are darker along some of the joints (28531, 18758).
        let rng = random(525.);
        c.set_fill_style(css("#4a443c08"));
        for _ in 0..44 {
            let (line, at, long) = ((rng.next() * 4.).floor() * w / 4., rng.next() * w, w / 4. * (0.3 + rng.next() * 1.2));
            let across = rng.next() < 0.5;
            for k in 1..=4 {
                let wide = k as f64 * (2. + rng.next() * 3.);
                // What runs over the edge comes in again on the other side.
                for (u, v) in [(line, at), (line, at - w), (line + w, at), (line + w, at - w)] {
                    let (x, y, a, b) = if across { (v, u - wide, long, 2. * wide) } else { (u - wide, v, 2. * wide, long) };
                    c.fill_rect(x, y, a, b);
                }
            }
        }
        return grains(c, w, h, 619., &["#3a3734b8", "#fffffff0", "#a49e9688", "#fbf9f6d8", "#5c585290"], 60000);
    }
    c.set_fill_style(css("#b4b2ae"));
    c.fill_rect(0., 0., w, h);
    let tone = TONE.map(css);
    for i in 0..4 {
        for j in 0..4 {
            c.set_fill_style(tone[(i * 3 + j * 2 + (i * j) % 3) % 4]);
            c.fill_rect(i as f64 * 128. + 1., j as f64 * 128. + 1., 126., 126.);
        }
    }
    let rng = random(619.);
    let speckle = ["#5552", "#fff4", "#7a6f6528"].map(css);
    for n in 0..6800 {
        c.set_fill_style(speckle[n % 3]);
        let (x, y) = (rng.next() * w, rng.next() * h);
        let (w, h) = (1. + rng.next(), 1. + rng.next());
        c.fill_rect(x, y, w, h);
    }
}
/// 지붕만 있는 승강장의 돌판. 비와 발길에 줄눈이 짙어지고 판마다 색이 다르며, 줄눈을 따라 때가 번진다(성균관대 283,
/// 신길온천 18774, 도심 6002, 신원 6004, 야목 372). 때의 자리와 세기는 추정이다. 64장을 그려 `paving`의 두 배 거리마다
/// 되풀이된다.
fn weathered(c: &Pen, w: f64, h: f64) {
    const N: usize = 8;
    let slab = w / N as f64;
    c.set_fill_style(css("#6a6661"));
    c.fill_rect(0., 0., w, h);
    let rng = random(283.);
    let tone = ["#f4f3f0", "#eae8e4", "#f0eeea", "#e3e1dd", "#efefee", "#eae7e1", "#f6f5f3"].map(css);
    for (i, j) in (0..N).flat_map(|i| (0..N).map(move |j| (i, j))) {
        c.set_fill_style(tone[(rng.next() * 7.) as usize % 7]);
        c.fill_rect(i as f64 * slab + 1., j as f64 * slab + 1., slab - 2., slab - 2.);
    }
    // Dirt spreads from some of the joints, softly over a few centimetres.
    let dirt = css("#4a443c0b");
    c.set_fill_style(dirt);
    for _ in 0..70 {
        let (line, at, long) = ((rng.next() * N as f64).floor() * slab, rng.next() * w, slab * (0.3 + rng.next() * 1.3));
        let across = rng.next() < 0.5;
        for k in 1..=4 {
            let wide = k as f64 * (2. + rng.next() * 2.);
            // What runs over the edge comes in again on the other side.
            for (u, v) in [(line, at), (line, at - w), (line - w, at), (line + w, at)] {
                let (x, y, a, b) = if across { (v, u - wide, long, 2. * wide) } else { (u - wide, v, 2. * wide, long) };
                c.fill_rect(x, y, a, b);
            }
        }
    }
    // Faint trodden and spilled patches.
    let patch = css("#3f3a3408");
    c.set_fill_style(patch);
    for _ in 0..18 {
        let (x, y, r) = (rng.next() * w, rng.next() * h, slab * (0.15 + rng.next() * 0.4));
        let (flat, turn) = (0.5 + rng.next() * 0.5, rng.next() * 3.);
        for k in 1..=5 {
            let r = r * k as f64 / 5.;
            for (dx, dy) in [(0., 0.), (w, 0.), (-w, 0.), (0., h), (0., -h)] {
                c.begin_path();
                c.ellipse(x + dx, y + dy, r, r * flat, turn, 0., 2. * std::f64::consts::PI);
                c.fill();
            }
        }
    }
    // Chips of 4 to 8 mm, as plain as at Anyang (281) and Hoegi (20181).
    let speckle = ["#36322e98", "#ffffffb0", "#665b5180"].map(css);
    for n in 0..60000 {
        c.set_fill_style(speckle[n % 3]);
        let (x, y) = (rng.next() * w, rng.next() * h);
        let (w, h) = (1.2 + rng.next() * 1.4, 1.2 + rng.next() * 1.4);
        c.fill_rect(x, y, w, h);
    }
}
/// 16 slabs on 1024 px, a faint grain of 2 to 5 mm on each pixel or two, as in
/// photographs 34752, 35212, 730 and 27791. The mean
/// stays near that of `paving`, so the floor colours still hold.
fn grained(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#8f8d88"));
    c.fill_rect(0., 0., w, h);
    let tone = ["#f2f1ee", "#ecebe8", "#efeeeb", "#e8e7e4"].map(css);
    for i in 0..4 {
        for j in 0..4 {
            c.set_fill_style(tone[(i * 3 + j * 2 + (i * j) % 3) % 4]);
            c.fill_rect(i as f64 * 256. + 1.5, j as f64 * 256. + 1.5, 253., 253.);
        }
    }
    let rng = random(733.);
    let grain = ["#4b48444c", "#ffffff80", "#8b847a50", "#ffffff60", "#6e6a6448"].map(css);
    for n in 0..104000 {
        c.set_fill_style(grain[n % 5]);
        let (x, y) = (rng.next() * w, rng.next() * h);
        let (w, h) = (1. + rng.next() * 1.2, 1. + rng.next() * 1.2);
        c.fill_rect(x, y, w, h);
    }
}
/// Granite with crystals of 4 to 9 mm. Two or three metres off, the grain stands out of the floor by
/// 0.12 to 0.15 of its shade on photographs (735, 733, 730), and by 0.03 with `grained`.
/// Slabs of 0.6 m, or in bond 0.6 m across the platform and 0.3 m along it (494, 495, 496).
fn flecked(c: &Pen, w: f64, h: f64, bond: bool) {
    c.set_fill_style(css("#8f8d88"));
    c.fill_rect(0., 0., w, h);
    let tone = ["#f2f1ee", "#ecebe8", "#efeeeb", "#e8e7e4"].map(css);
    let rows = if bond { 8 } else { 4 };
    let (wide, deep) = (w / 4., h / rows as f64);
    for j in 0..rows {
        let shift = if bond && j % 2 == 1 { wide / 2. } else { 0. };
        // The slab cut by the edge of the picture goes on at the other side.
        for i in 0..=4 {
            let k = (i + 3) % 4;
            c.set_fill_style(tone[(k * 3 + j * 2 + (k * j) % 3) % 4]);
            c.fill_rect((i as f64 - 1.) * wide + shift + 1.5, j as f64 * deep + 1.5, wide - 3., deep - 3.);
        }
    }
    let rng = random(735.);
    let grain = ["#4b484470", "#ffffffc0", "#8b847a80", "#ffffffb0", "#6e6a6470"].map(css);
    for n in 0..60000 {
        c.set_fill_style(grain[n % 5]);
        let (x, y) = (rng.next() * w, rng.next() * h);
        let (w, h) = (1.6 + rng.next() * 2.4, 1.6 + rng.next() * 2.4);
        c.fill_rect(x, y, w, h);
    }
}
/// U runs up the wall and V along the track.
/// Twelve rows of slabs, 0.2 m by 1.2 m where the sheet covers 2.4 m, each row
/// shifted against the last. Every slab has a grey of its own, some warmer.
fn planks(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#d2cfc8"));
    c.fill_rect(0., 0., w, h);
    let tone = ["#a3a5a6", "#8f9092", "#b1afab", "#9a9ba0", "#a69f98", "#878a8e", "#aaacae"].map(css);
    let row = h / 12.;
    let rng = random(935.);
    for i in 0..12 {
        let shift = (i * 5 % 12) as f64 / 12. * w / 2.;
        let first = (rng.next() * 7.) as usize;
        for j in 0..3 {
            // The slab cut by the edge of the sheet goes on at the other side.
            c.set_fill_style(tone[(first + j % 2 * 3) % 7]);
            c.fill_rect((j as f64 - 1.) * w / 2. + shift + 1.5, i as f64 * row + 1.5, w / 2. - 3., row - 3.);
        }
    }
    let streak = ["#ffffff18", "#2b2d3014"].map(css);
    for n in 0..5200 {
        c.set_fill_style(streak[n % 2]);
        let (x, y) = (rng.next() * w, rng.next() * h);
        c.fill_rect(x, y, 10. + rng.next() * 46., 1.);
    }
}
/// Drawn pale, the halls bring the grey. The picture covers `GRAIN_PITCH`. The slabs differ in
/// tone, and shallow steps where the stone was split run along them.
fn slates(c: &Pen, w: f64, h: f64) {
    const ROWS: usize = 8;
    const LONG: usize = 4;
    c.set_fill_style(css("#8d8b88"));
    c.fill_rect(0., 0., w, h);
    let rng = random(2486.);
    let (long, row) = (w / LONG as f64, h / ROWS as f64);
    let tone = ["#d6d4d0", "#cbc9c6", "#dedcd7", "#c3c2c1", "#d2cfc9", "#cdcccb", "#bebcb9"].map(css);
    let [rise, fall] = ["#ffffff20", "#35343222"].map(css);
    for i in 0..ROWS {
        let shift = if i % 2 == 1 { long / 2. } else { 0. };
        let row_tone: Vec<usize> = (0..LONG).map(|_| (rng.next() * 7.) as usize % 7).collect();
        for j in 0..=LONG {
            // The slab cut by the edge of the picture goes on at the other side.
            let (x, y) = ((j as f64 - 1.) * long + shift, i as f64 * row);
            c.set_fill_style(tone[row_tone[j % LONG]]);
            c.fill_rect(x + 1., y + 1., long - 2., row - 2.);
        }
    }
    for n in 0..2600 {
        let (x, y) = (rng.next() * w, rng.next() * h);
        let (wide, deep) = (8. + rng.next() * rng.next() * 90., 1. + rng.next() * 2.);
        for (off, ink) in [(0., rise), (deep, fall)] {
            c.set_fill_style(if n % 5 == 0 { fall } else { ink });
            c.fill_rect(x, y + off, wide, deep);
        }
    }
}
fn tiles(rows: usize, columns: usize, joint: f64, color: &'static str, bond: bool) -> Texture {
    jointed(rows, columns, [joint; 2], color, bond)
}
const JOINTED_SIZE: f64 = 256.;
/// Joints between the rows and between the tiles of a row.
fn jointed(rows: usize, columns: usize, [joint, bed]: [f64; 2], color: &'static str, bond: bool) -> Texture {
    canvas_map_later(JOINTED_SIZE, JOINTED_SIZE, move |c, w, h| {
        c.set_fill_style(css(color));
        c.fill_rect(0., 0., w, h);
        let tone = TONE.map(css);
        let (u, v) = (w / rows as f64, h / columns as f64);
        for i in 0..rows {
            let shift = if bond && i % 2 == 1 { v / 2. } else { 0. };
            // The first one is the last again, cut by the edge.
            for j in 0..=columns {
                c.set_fill_style(tone[(i * 3 + (j + columns - 1) % columns * 2) % 4]);
                let j = j as f64 - 1.;
                c.fill_rect(i as f64 * u + joint / 2., j * v + shift + bed / 2., u - joint, v - bed);
            }
        }
    })
    .repeating()
}

/// Two courses of six tiles on end. V runs along the wall, so every other
/// tile is moved by half its height in U (Sanggye, #27782).
fn tall_courses() -> Texture {
    canvas_map_later(256., 256., move |c, w, h| {
        c.set_fill_style(css("#4a4641"));
        c.fill_rect(0., 0., w, h);
        let tone = TONE.map(css);
        let (u, v) = (w / 2., h / 6.);
        for j in 0..6 {
            let shift = if j % 2 == 1 { u / 2. } else { 0. };
            // The first one is the last again, cut by the edge.
            for i in 0..=2 {
                c.set_fill_style(tone[(j * 3 + i % 2 * 2) % 4]);
                c.fill_rect((i as f64 - 1.) * u + shift + 1.4, j as f64 * v + 1.4, u - 2.8, v - 2.8);
            }
        }
    })
    .repeating()
}

/// Four embossed cement tiles of 0.4 m. Raised lines nest around the middle
/// of one edge, and the tiles are laid turned (#543, Gasan Digital Complex).
fn waves(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#77796f"));
    c.fill_rect(0., 0., w, h);
    for (i, turn) in [0., 1., 3., 2.].into_iter().enumerate() {
        c.save();
        c.translate(64. + (i % 2) as f64 * 128., 64. + (i / 2) as f64 * 128.);
        c.rotate(turn * js::PI / 2.);
        c.set_fill_style(css(TONE[i]));
        c.fill_rect(-62., -62., 124., 124.);
        c.set_line_width(5.);
        for r in js::upto(20., 62., 13.) {
            for (o, color) in [(1.6, "#8f928c"), (-1., "#fbfbf9")] {
                c.set_stroke_style(css(color));
                c.begin_path();
                for k in 0..5 {
                    let k = k as f64;
                    let end = if k < 1. { 1. } else if k > 3. { -1. } else { 0. };
                    let t = js::PI * (k + 0.5) / 5. - js::PI / 10. * end;
                    let (x, y) = (-js::cos(t) * r, -62. + js::sin(t) * r * 1.25);
                    if k == 0. { c.move_to(x, y + o) } else { c.line_to(x, y + o) }
                }
                c.stroke();
            }
        }
        c.restore();
    }
}

/// Three rows of slots along the pressed tray, 0.13 m apart
/// (Songnae #4332, Yeokgok #4337, Dongam #4321).
fn cable_tray(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#f4f3ef"));
    c.fill_rect(0., 0., w, h);
    c.set_fill_style(css("#4a453d"));
    for i in 0..3 {
        for j in 0..2 {
            c.fill_rect(((i * 18 + 37) % 64) as f64, (j * 32 + 8) as f64, 8., 17.);
        }
    }
}
/// Plates on the railings of the express roads (Jung-dong #4334).
fn caution_plate(c: &Pen, w: f64, h: f64) {
    let ink = css("#23211c");
    c.set_fill_style(css("#e8b91f"));
    c.fill_rect(0., 0., w, h);
    c.set_stroke_style(ink);
    c.set_line_width(9.);
    c.set_line_join(Join::Round);
    c.begin_path();
    c.move_to(52., 58.);
    c.line_to(88., 118.);
    c.line_to(16., 118.);
    c.close_path();
    c.stroke();
    c.set_fill_style(ink);
    c.fill_rect(48., 78., 8., 22.);
    c.fill_rect(48., 104., 8., 7.);
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    for (color, weight, size, text, x, y, wide) in [
        ("#a8291d", 800, 52., "열차접촉주의", 238., 92., 276.),
        ("#23211c", 600, 25., "급행열차가 통과합니다", w / 2., 170., 350.),
        ("#23211c", 600, 25., "난간에 기대지 마세요", w / 2., 212., 350.),
    ] {
        c.set_fill_style(css(color));
        c.set_font(Font::new(station_font(false, text), weight, size));
        c.fill_text(text, x, y, wide);
    }
}
/// White plate on the railing at the end of a platform (Oksu #655). Only the
/// red title can be read there. The two lines below it are made up.
fn no_entry(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#f4f4f1"));
    c.fill_rect(0., 0., w, h);
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    for (color, weight, size, text, y) in [
        ("#c3262b", 800, 68., "출입금지", 92.),
        ("#2b2c2e", 600, 25., "관계자 외 출입을 금합니다", 178.),
        ("#2b2c2e", 600, 25., "선로에 들어가지 마세요", 220.),
    ] {
        c.set_fill_style(css(color));
        c.set_font(Font::new(station_font(false, text), weight, size));
        c.fill_text(text, w / 2., y, w - 36.);
    }
}
/// Red plates over the emergency telephones (Nokcheon #29600, Sosa #274).
fn phone_plate(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#cf2c3c"));
    c.fill_rect(0., 0., w, h);
    c.set_stroke_style(css("#ffffff"));
    c.set_line_cap(Cap::Round);
    c.set_line_width(17.);
    c.begin_path();
    c.arc(118., 46., 58., js::PI * 0.58, js::PI * 1.02);
    c.stroke();
    c.set_line_width(27.);
    for [x, y, u, v] in [[58., 36., 68., 52.], [96., 94., 112., 102.]] {
        c.begin_path();
        c.move_to(x, y);
        c.line_to(u, v);
        c.stroke();
    }
    c.set_fill_style(css("#ffffff"));
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    c.set_font(Font::new(station_font(false, "SOS"), 800, 46.));
    c.fill_text("SOS", w / 2., 156., 150.);
}
/// Stone and metal panels of the station buildings, 1.2 × 0.8 m
/// (Dongam #24546, Baegun #25133, Singil #24478, Hoegi #25645).
fn front_panel(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#8b8a86"));
    c.fill_rect(0., 0., w, h);
    for i in 0..3 {
        for j in 0..2 {
            c.set_fill_style(css(["#f5f5f3", "#eeeeec", "#f1f1ef", "#ebebe9"][(i * 3 + j) % 4]));
            c.fill_rect(js::round(i as f64 * w / 3.) + 1., j as f64 * h / 2. + 1., js::round(w / 3.) - 2., h / 2. - 2.);
        }
    }
}

fn marble_map(folded: bool) -> Texture {
    let mut map = Texture::later(SIZE, SIZE, move || Bitmap { width: SIZE, height: SIZE, pixels: slabs(folded) });
    (map.srgb, map.anisotropy) = (true, 8.);
    map.repeating()
}
/// Speckled slabs of 0.4 × 0.8 m in running bond.
fn granite(c: &Pen, w: f64, h: f64) {
    let rng = random(645.);
    c.set_fill_style(css("#efeeec"));
    c.fill_rect(0., 0., w, h);
    if WEB_LOOK {
        let speckle = ["#8a898799", "#ffffff99", "#b9b7b399", "#5f5e5e99"].map(css);
        for n in 0..15000 {
            c.set_fill_style(speckle[n % 4]);
            let (x, y) = (rng.next() * w, rng.next() * h);
            let (w, h) = (1. + rng.next() * 2.4, 1. + rng.next() * 2.4);
            c.fill_rect(x, y, w, h);
        }
    } else {
        grains(c, w, h, 645., &["#8a898799", "#ffffff99", "#b9b7b399", "#5f5e5e80", "#d6d4d0a0"], 50000);
    }
    c.set_fill_style(css("#6d6b68"));
    let joint = w / 256.;
    for i in 0..4 {
        let x = i as f64 * w / 4.;
        c.fill_rect(x, 0., joint, h);
        for j in 0..2 {
            c.fill_rect(x, j as f64 * h / 2. + if i % 2 == 1 { h / 4. } else { 0. }, w / 4., joint);
        }
    }
}

/// Coarse granite of Gangdong in slabs of 0.6 by 0.9 m with hair-thin joints one above
/// another (31260, 34786, 36665, 36668). The size of the slabs is an estimate from the doors
/// beside them.
fn coarse(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#4a4948"));
    c.fill_rect(0., 0., w, h);
    c.save();
    // Grains of 8 to 25 mm.
    c.scale(3.1, 3.1);
    grains(c, w / 3.1, h / 3.1, 548., &["#e9e7e1", "#c9c6c1", "#605e5c", "#fdfcf8", "#b5b1ad"], 26000);
    c.restore();
    c.set_fill_style(css("#55534f"));
    let joint = w / 512.;
    for i in 0..3 {
        c.fill_rect(f64::from(i) * w / 3., 0., joint, h);
    }
    for j in 0..2 {
        c.fill_rect(0., f64::from(j) * h / 2., w, joint);
    }
}

/// Red bricks of Taepyeong (photograph 569), 0.055 x 0.147 m. Pairs lie
/// crosswise at 45 degrees and leave a small grey square at every corner. One
/// cell is half a pair's length and width, so the pattern repeats every two
/// cell diagonals, four of which make this square.
fn herringbone(c: &Pen, w: f64, _: f64) {
    c.set_fill_style(css("#6f6a62"));
    c.fill_rect(0., 0., w, w);
    let cell = w / (2. * js::sqrt(2.));
    let (long, wide, joint) = (cell * 1.114, cell * 0.886, w * 0.017);
    let (l, t) = (long - joint, wide / 2. - joint);
    let bricks = ["#7c4436", "#794134", "#7f4739", "#774033"].map(css);
    c.save();
    c.rotate(js::PI / 4.);
    for i in -1..5_i32 {
        for j in -4..4_i32 {
            let (p, q) = ((i - j).rem_euclid(4), (i + j).rem_euclid(4));
            let (u, v) = (f64::from(i) * cell, f64::from(j) * cell);
            for (o, turn) in [(-1., 0), (1., 2)] {
                c.set_fill_style(bricks[((p + q * 3 + turn) % 4) as usize]);
                if q % 2 == 1 {
                    c.fill_rect(u + o * wide / 4. - t / 2., v - l / 2., t, l);
                } else {
                    c.fill_rect(u - l / 2., v + o * wide / 4. - t / 2., l, t);
                }
            }
        }
    }
    c.restore();
}
/// Moulded concrete of Sindundoyechon in rows of lobed stones, about
/// 0.4 × 0.34 m, on 2 m panels. U runs up the wall and V along the track.
fn rubble(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#cbc6bf"));
    c.fill_rect(0., 0., w, h);
    let rng = random(416.);
    let (u, v) = (w / 6., h / 5.);
    let speckle = ["#5a554f2e", "#fff3"].map(css);
    for n in 0..5200 {
        c.set_fill_style(speckle[n % 2]);
        let (x, y) = (rng.next() * w, rng.next() * h);
        c.fill_rect(x, y, 2., 2.);
    }
    // Every stone hangs into the row below and leans to one side.
    let seam = |i: i32, j: i32| {
        let lean = [0.1, -0.13, 0.04, 0.16, -0.08][((i * 2 + j + 5) % 5) as usize];
        (f64::from(j) + f64::from(i % 2) * 0.46 + lean) * v
    };
    c.set_line_width(6.);
    for (shift, color) in [(2.5, "#e6e2dc"), (0., "#8b857d")] {
        c.set_stroke_style(css(color));
        for i in 0..6 {
            for j in -1..6 {
                let (a, b) = (seam(i, j) + shift, seam(i, j + 1) + shift);
                let x = f64::from(i) * u + shift;
                let sag = u * [0.3, 0.12, 0.24, 0.05][((i + j * 3 + 4) % 4) as usize];
                c.begin_path();
                c.move_to(x, a);
                c.quadratic_curve_to(x - sag, (a + b) / 2., x, b);
                c.move_to(x, a);
                c.bezier_curve_to(x + u * 0.34, a + v * 0.2, x + u * 0.6, a - v * 0.12, x + u, a + v * 0.05);
                c.stroke();
            }
        }
    }
    c.set_fill_style(css("#8b857d"));
    c.fill_rect(0., 0., 4., h);
    c.fill_rect(0., 0., w, 4.);
}
/// Hewn stone along the ticket hall of Gyeongbokgung in courses of 0.2 m, on
/// 1.6 m of wall (photographs 18880, 26317). U runs up the wall. The lengths of
/// the blocks are an estimate.
fn ashlar(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#6f6d68"));
    c.fill_rect(0., 0., w, h);
    let rng = random(327.);
    let tone = ["#d6d4ce", "#c3c1bb", "#e4e2dc", "#b3b1ab", "#cdcbc5"].map(css);
    let grit = ["#ffffff40", "#4a484438", "#8886813c"].map(css);
    let deep = w / 8.;
    for i in 0..8 {
        let cuts = [0., 0.17 + rng.next() * 0.06, 0.37 + rng.next() * 0.07, 0.59 + rng.next() * 0.06, 0.79 + rng.next() * 0.06, 1.];
        let (low, off) = (i as f64 * deep, (i % 2) as f64 * 0.11 * h);
        for (j, cut) in cuts.windows(2).enumerate() {
            let (from, long) = (cut[0] * h + off, (cut[1] - cut[0]) * h);
            let color = tone[(i * 3 + j * 2 + (rng.next() * 2.) as usize) % 5];
            let chips: Vec<[f64; 4]> = (0..46).map(|_| [0; 4].map(|_| rng.next())).collect();
            // A block across the edge goes on at the opposite one.
            for y in [from, from - h] {
                c.set_fill_style(color);
                c.fill_rect(low + 3., y + 3., deep - 6., long - 6.);
                c.set_fill_style(css("#ffffff55"));
                c.fill_rect(low + deep - 11., y + 6., 7., long - 12.);
                c.set_fill_style(css("#3a383444"));
                c.fill_rect(low + 3., y + 4., 8., long - 8.);
                for (n, &[p, q, u, v]) in chips.iter().enumerate() {
                    c.set_fill_style(grit[n % 3]);
                    let (tall, wide) = (3. + u * 12., 3. + v * 15.);
                    c.fill_rect(low + 4. + p * (deep - 8. - tall), y + 4. + q * (long - 8. - wide), tall, wide);
                }
            }
        }
    }
}
/// Bricks of 0.12 by 0.24 m at Gupabal, cream zigzags on brown (photographs
/// 25533, 36961 and 36963).
fn lozenge(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#51473f"));
    c.fill_rect(0., 0., w, h);
    let rng = random(320.);
    let brown = ["#9c6a4e", "#a87558", "#915f45"].map(css);
    let cream = ["#e6dac0", "#ddd0b4", "#ece2cc"].map(css);
    let (tall, long) = (w / 20., h / 10.);
    for i in 0..20 {
        for j in 0..10 {
            let off = j as f64 + 0.5 * (i % 2) as f64;
            let slope = js::abs(off / 5. - 1.);
            let place = i as f64 / 10. + slope;
            let tones = if place - js::floor(place) < 0.45 { cream } else { brown };
            c.set_fill_style(tones[(rng.next() * 3.) as usize]);
            // The last brick of every other course crosses the edge.
            for y in [off * long, off * long - h] {
                c.fill_rect(i as f64 * tall + 1.4, y + 1.4, tall - 2.8, long - 2.8);
            }
        }
    }
}
/// Tiles of 0.064 by 0.29 m without a bond at Maebong, a brown strip after
/// every third (photographs 28983, 32503 and 39522).
fn pilaster(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#5d5650"));
    c.fill_rect(0., 0., w, h);
    let rng = random(343.);
    let pale = ["#f2eee9", "#ece7e1", "#f6f3ef"].map(css);
    let brown = ["#b79372", "#b08c6c"].map(css);
    let (tall, metre) = (w / 30., h / 1.92);
    for i in 0..30 {
        let x = i as f64 * tall + 1.1;
        for bay in [0., 0.96] {
            for j in 0..3 {
                c.set_fill_style(pale[(rng.next() * 3.) as usize]);
                c.fill_rect(x, (bay + 0.09 + j as f64 * 0.29) * metre + 1., tall - 2.2, 0.29 * metre - 2.);
            }
            c.set_fill_style(brown[(rng.next() * 2.) as usize]);
            c.fill_rect(x - 0.5, bay * metre + 1., tall - 1.2, 0.09 * metre - 2.);
        }
    }
}
/// Clay strips of Sunae, 0.1 × 0.3 m, on the stair walls and round the
/// columns. A strip keeps its colour from row to row (photographs 365, 3478).
fn clay(c: &Pen, w: f64, h: f64, upright: bool) {
    c.set_fill_style(css("#6d655d"));
    c.fill_rect(0., 0., w, h);
    let rng = random(229.);
    let strips = [
        ["#7b4841", "#74443d", "#7f4f47"],
        ["#b8a988", "#b1a17f", "#bdb094"],
        ["#86745f", "#7d6c5a", "#8b7a68"],
        ["#6c5349", "#75594f", "#644c44"],
    ]
    .map(|tones| tones.map(css));
    let (wide, tall) = if upright { (h / 12., w / 4.) } else { (w / 12., h / 4.) };
    for i in 0..4 {
        for j in 0..12 {
            c.set_fill_style(strips[j % 4][(rng.next() * 3.) as usize]);
            let (u, v) = (i as f64 * tall + 1.6, j as f64 * wide + 1.2);
            if upright {
                c.fill_rect(u, v, tall - 3.2, wide - 2.4);
            } else {
                c.fill_rect(v, u, wide - 2.4, tall - 3.2);
            }
        }
    }
}
/// Grey granite of the Bundang line south of Seonjeongneung: quartz, feldspar
/// and mica 3 to 7 mm across, on 1.6 m of wall (photographs 3528, 942, 5916
/// and 2679).
fn grain(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#e6e7e9"));
    c.fill_rect(0., 0., w, h);
    grains(c, w, h, 3528., &["#6b6c709e", "#ffffffb2", "#a4a5a8b2", "#4648508c", "#c3c4c7cc"], 52000);
}
/// Pixels of a square of granite slabs.
const STONES: f64 = if WEB_LOOK { 512. } else { 1024. };
/// Uneven grains 2 to 7 mm across, at 1.2 to 1.6 mm for each pixel. Those that cross an edge go
/// on at the opposite one.
fn grains(c: &Pen, w: f64, h: f64, seed: f64, tone: &[&str; 5], count: usize) {
    let rng = random(seed);
    let tone = tone.map(css);
    for n in 0..count {
        c.set_fill_style(tone[n % 5]);
        let (x, y, r) = (rng.next() * w, rng.next() * h, 0.8 + rng.next() * 1.4);
        let (long, turn) = (r * (0.8 + rng.next() * 0.9), rng.next() * js::PI);
        for x in [x, x - w] {
            for y in [y, y - h] {
                if x < -8. || y < -8. {
                    continue;
                }
                c.begin_path();
                for k in 0..5 {
                    let t = turn + k as f64 * js::PI * 0.4;
                    let (px, py) = (x + long * js::cos(t), y + r * js::sin(t));
                    if k == 0 { c.move_to(px, py) } else { c.line_to(px, py) }
                }
                c.close_path();
                c.fill();
            }
        }
    }
}
/// Flamed granite slabs, 0.6 × 1.2 m, at Bucheon City Hall and Sang-dong.
fn flamed(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#e2dfdb"));
    c.fill_rect(0., 0., w, h);
    if WEB_LOOK {
        let rng = random(756.);
        let speckle = ["#8f898478", "#ffffff90", "#5f5a5668", "#c4b9ae80"].map(css);
        for n in 0..13000 {
            c.set_fill_style(speckle[n % 4]);
            let (x, y) = (rng.next() * w, rng.next() * h);
            let (w, h) = (1.5 + rng.next() * 2.6, 1.5 + rng.next() * 2.6);
            c.fill_rect(x, y, w, h);
        }
    } else {
        grains(c, w, h, 756., &["#8f898480", "#ffffff90", "#5f5a5670", "#c4b9ae90", "#a59d9670"], 46000);
    }
    c.set_fill_style(css("#4a4745"));
    let joint = w * 3. / 512.;
    for x in [0., w / 2.] {
        c.fill_rect(x, 0., joint, h);
    }
    c.fill_rect(0., 0., w / 2., joint);
    c.fill_rect(w / 2., h / 2., w / 2., joint);
}

/// Label of the rescue equipment locker, without the operator's mark.
fn locker(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#1c4f9c"));
    c.fill_rect(0., 0., w, h);
    c.set_stroke_style(css("#f1f4f6"));
    c.set_line_width(9.);
    c.begin_path();
    c.arc(64., 58., 43., 0., js::PI * 2.);
    c.stroke();
    c.set_fill_style(css("#f1f4f6"));
    c.fill_rect(55., 34., 18., 48.);
    c.fill_rect(40., 49., 48., 18.);
    c.fill_rect(38., 138., 52., 262.);
    c.set_fill_style(css("#b3292a"));
    c.set_font(Font::new(station_font(false, "구호장비함"), 700, 34.));
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    for (i, t) in ["구", "호", "장", "비", "함"].into_iter().enumerate() {
        c.fill_text(t, 64., 167. + i as f64 * 51., None);
    }
}
/// Green emergency exit sign: a man who runs through a white doorway.
fn exit_lamp(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#0f8a4b"));
    c.fill_rect(0., 0., w, h);
    c.set_fill_style(css("#f3f8f2"));
    c.fill_rect(62., 10., 46., 68.);
    c.set_fill_style(css("#0f8a4b"));
    c.begin_path();
    c.arc(82., 24., 6.5, 0., js::PI * 2.);
    c.fill();
    c.set_stroke_style(css("#0f8a4b"));
    c.set_line_width(7.);
    for line in [&[[80., 34.], [74., 52.], [88., 62.], [84., 78.]][..], &[[74., 52.], [68., 64.], [50., 66.]], &[[80., 36.], [94., 46.], [104., 42.]], &[[79., 36.], [66., 38.], [60., 48.]]] {
        c.begin_path();
        c.move_to(line[0][0], line[0][1]);
        for p in &line[1..] {
            c.line_to(p[0], p[1]);
        }
        c.stroke();
    }
    c.set_stroke_style(css("#f3f8f2"));
    c.begin_path();
    c.move_to(50., 66.);
    c.line_to(62., 65.);
    c.stroke();
    // The arrow to the door.
    c.set_fill_style(css("#f3f8f2"));
    c.fill_rect(30., 41., 18., 6.);
    c.begin_path();
    c.move_to(30., 32.);
    c.line_to(14., 44.);
    c.line_to(30., 56.);
    c.fill();
}
/// White plate with green arrows both ways and the running man between them.
fn guide_lamp(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#eef4ee"));
    c.fill_rect(0., 0., w, h);
    let green = css("#128a4d");
    c.set_fill_style(green);
    c.fill_rect(66., 8., 48., 48.);
    for s in [-1., 1.] {
        c.fill_rect(if s < 0. { 30. } else { 126. }, 28., 24., 8.);
        c.begin_path();
        c.move_to(90. + s * 80., 32.);
        c.line_to(90. + s * 60., 18.);
        c.line_to(90. + s * 60., 46.);
        c.fill();
    }
    c.set_fill_style(css("#eef4ee"));
    c.begin_path();
    c.arc(92., 18., 5., 0., js::PI * 2.);
    c.fill();
    c.set_stroke_style(css("#eef4ee"));
    c.set_line_width(5.);
    for line in [[[91., 25.], [87., 38.], [98., 50.]], [[87., 38.], [82., 46.], [72., 48.]], [[91., 26.], [101., 33.], [108., 30.]]] {
        c.begin_path();
        c.move_to(line[0][0], line[0][1]);
        c.line_to(line[1][0], line[1][1]);
        c.line_to(line[2][0], line[2][1]);
        c.stroke();
    }
}
/// The pale strip on the door of a fire hydrant box.
fn hydrant_name(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#dfe0cf"));
    c.fill_rect(0., 0., w, h);
    c.set_fill_style(css("#24251f"));
    c.set_font(Font::new(station_font(false, "소화전"), 700, 50.));
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    for (i, t) in ["소", "화", "전"].into_iter().enumerate() {
        c.fill_text(t, w / 2., 38. + i as f64 * 66., None);
    }
}

// Way out posts and wall panels of the Ui-Sinseol Line, black on yellow.
fn way_out_arrow(c: &Pen, x: f64, y: f64, r: f64, turn: f64) {
    c.save();
    c.translate(x, y);
    c.rotate(turn);
    c.set_stroke_style(css("#1d1e20"));
    c.set_line_width(r * 0.2);
    c.begin_path();
    c.move_to(0., r);
    c.line_to(0., -r);
    c.move_to(-r * 0.7, -r * 0.3);
    c.line_to(0., -r);
    c.line_to(r * 0.7, -r * 0.3);
    c.stroke();
    c.restore();
}
fn way_out_text(c: &Pen, x: f64, rows: &[(&str, u32, f64, f64)]) {
    for &(text, weight, size, y) in rows {
        c.set_font(Font::new(station_font(false, text), weight as _, size));
        c.fill_text(text, x, y, None);
    }
}
fn way_out_ground(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#ecb81c"));
    c.fill_rect(0., 0., w, h);
}
fn way_out_ink(c: &Pen) {
    c.set_fill_style(css("#1d1e20"));
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
}
fn exit_post(c: &Pen, w: f64, h: f64) {
    way_out_ground(c, w, h);
    way_out_arrow(c, 48., 52., 27., 0.);
    way_out_ink(c);
    c.set_font(Font::new(station_font(false, "나가는곳"), 700, 52.));
    for (i, t) in ["나", "가", "는", "곳"].into_iter().enumerate() {
        c.fill_text(t, 48., 138. + i as f64 * 62., None);
    }
    way_out_text(c, 48., &[("Exit", 600, 25., 384.), ("出口", 500, 21., 420.)]);
}
fn exit_panel(c: &Pen, w: f64, h: f64) {
    way_out_ground(c, w, h);
    way_out_arrow(c, 84., 70., 34., -js::PI / 4.);
    way_out_ink(c);
    way_out_text(c, 84., &[("나가는 곳", 700, 31., 168.)]);
    c.set_font(Font::new(station_font(false, "Exit"), 500, 21.));
    c.fill_text("Exit  出口", 84., 204., None);
}

/// Uncoloured warning studs, tinted where they are laid.
fn studs(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#d2d0ce"));
    c.fill_rect(0., 0., w, h);
    c.set_stroke_style(css("#8f8b89"));
    c.set_line_width(3.);
    c.stroke_rect(0., 0., w, h);
    for i in 0..6 {
        for j in 0..6 {
            c.begin_path();
            c.arc(w / 6. * (i as f64 + 0.5), h / 6. * (j as f64 + 0.5), 11., 0., js::PI * 2.);
            c.set_shadow(0., 4., 3., css("#4a3a3a"));
            c.set_fill_style(css("#f4f2f0"));
            c.fill();
        }
    }
}

/// The mirror image of one tube in polished stone: a bright core that breaks
/// up towards both ends, and a wide faint glow.
fn glint(c: &Pen, w: f64, h: f64) {
    for y in js::range(0., h) {
        let v = js::min(1., js::min(y, h - 1. - y) / (h * 0.2));
        let fade = v * v * (3. - 2. * v);
        let mut row = Gradient::linear(0., 0., w, 0.);
        for (at, k) in [(0., 0.), (0.25, 0.1), (0.38, 0.3), (0.46, 0.95), (0.54, 0.95), (0.62, 0.3), (0.75, 0.1), (1., 0.)] {
            row.add_color_stop(at, rgba(255., 255., 255., (js::round(k * fade * 1000.) / 1000.) as f32));
        }
        c.set_fill_style(row);
        c.fill_rect(0., y, w, 1.);
    }
}
/// Pressed ceiling panel with one shallow round boss, lit from the doors.
fn boss(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#8d8b88"));
    c.fill_rect(0., 0., w, h);
    c.set_fill_style(css("#e4e3e0"));
    c.fill_rect(1.5, 1.5, w - 3., h - 3.);
    for (r, from, to) in [(54., "#f0efed", "#cbc9c5"), (46., "#d6d4d1", "#ecebe9")] {
        let mut g = Gradient::linear(w / 2. - r, 0., w / 2. + r, 0.);
        g.add_color_stop(0., css(from));
        g.add_color_stop(1., css(to));
        c.set_fill_style(g);
        c.begin_path();
        c.arc(w / 2., h / 2., r, 0., js::PI * 2.);
        c.fill();
    }
}

/// Overlapping waves like the scales of a fish, five to a side. Each catches the lamps
/// on its near edge and falls into shade behind. The number and depth are estimates.
fn scales(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#cfcbc6"));
    c.fill_rect(0., 0., w, h);
    let step = w / 5.;
    // From the far row to the near one, so that each hangs over the next.
    for j in (0..12).rev() {
        let shift = if j % 2 == 1 { step / 2. } else { 0. };
        // Twelve half rows from edge to edge, so the sheet repeats.
        let y = f64::from(j) * h / 10. - h / 10.;
        for i in -1..6 {
            let x = f64::from(i) * step + shift + step / 2.;
            for (r, tone) in [(0.56, "#9d9791"), (0.53, "#f7f5f2"), (0.47, "#e4e1dd"), (0.34, "#d3cfca"), (0.18, "#c3beb8")] {
                c.set_fill_style(css(tone));
                c.begin_path();
                c.arc(x, y, step * r, 0., js::PI);
                c.fill();
            }
        }
    }
    // The butt joints between the sheets.
    c.set_fill_style(css("#8a857f"));
    c.fill_rect(0., 0., w, 1.6);
    c.fill_rect(0., 0., 1.6, h);
}
/// One square panel with soft corners. The groove around it is darkest in the
/// middle and catches light on the far lip.
fn cushion(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#aaa49d"));
    c.fill_rect(0., 0., w, h);
    for (inset, tone) in [(1.5, "#67625d"), (4.5, "#f6f5f3"), (7., "#e9e7e4")] {
        let r = 30. - inset;
        c.set_fill_style(css(tone));
        c.begin_path();
        for (x, y, turn) in [(w, h, 0.), (0., h, 0.5), (0., 0., 1.), (w, 0., 1.5)] {
            let (x, y) = ((x - w / 2.).signum() * (w / 2. - inset - r) + w / 2., (y - h / 2.).signum() * (h / 2. - inset - r) + h / 2.);
            for k in 0..=8 {
                let t = js::PI * (turn + f64::from(k) / 16.);
                let (x, y) = (x + r * js::cos(t), y + r * js::sin(t));
                if turn == 0. && k == 0 { c.move_to(x, y) } else { c.line_to(x, y) }
            }
        }
        c.fill();
    }
}

/// Materials set by `finish_materials`. `Surfaces::material` calls it when
/// one of them is asked for first.
pub const FINISH_KEYS: &[Mat] = &[
    mat("paving"),
    mat("paving-gloss"),
    mat("paving-soft"),
    mat("paving-matt"),
    mat("paving-open"),
    mat("paving-worn"),
    mat("paving-block"),
    mat("studs-open"),
    mat("paving-grain"),
    mat("paving-fleck"),
    mat("paving-fleck-bond"),
    mat("paving-plank"),
    mat("paving-slate"),
    mat("wall-square"),
    mat("wall-mosaic"),
    mat("wall-hex"),
    mat("wall-brick"),
    mat("wall-slim"),
    mat("wall-course"),
    mat("wall-upright"),
    #[cfg(any(feature = "app-look", not(any(test, feature = "oracle"))))]
    mat("wall-stave"),
    #[cfg(any(feature = "app-look", not(any(test, feature = "oracle"))))]
    mat("wall-ashlar"),
    #[cfg(any(feature = "app-look", not(any(test, feature = "oracle"))))]
    mat("wall-lozenge"),
    #[cfg(any(feature = "app-look", not(any(test, feature = "oracle"))))]
    mat("wall-pilaster"),
    mat("wall-clay"),
    mat("post-clay"),
    mat("wall-herringbone"),
    mat("wall-rubble"),
    mat("wall-panel"),
    mat("wall-ribbed"),
    mat("wall-marble"),
    mat("wall-folded"),
    mat("wall-granite"),
    mat("wall-coarse"),
    mat("wall-speckle"),
    mat("wall-board"),
    mat("ceiling-panel"),
    mat("ceiling-board"),
    mat("post-tile"),
    mat("post-tile-flat"),
    mat("post-tile-pale"),
    mat("post-stave"),
    mat("post-small"),
    mat("post-brick"),
    mat("post-brick-flat"),
    mat("post-marble"),
    mat("post-stone"),
    mat("post-reed"),
    mat("post-rib"),
    mat("locker"),
    mat("hydrant-name"),
    mat("no-entry"),
    mat("exit-lamp"),
    mat("guide-lamp"),
    mat("ui-exit"),
    mat("ui-way"),
    mat("door-studs"),
    mat("roof-deck"),
    mat("roof-deck-open"),
    mat("canopy-lamp"),
    mat("glint"),
    mat("gate-arm"),
    mat("ceiling-boss"),
    mat("ceiling-cushion"),
    mat("ceiling-scale"),
    mat("wave-tile"),
    mat("cable-tray"),
    mat("caution-plate"),
    mat("phone-plate"),
    mat("front-panel"),
    mat("wall-wide"),
    mat("wall-sheet"),
    mat("post-bond"),
    mat("wall-grain"),
];
/// Gangnam: hexagons 6 cm across. Seven in a row and eight rows fill a square
/// within one per cent.
fn hexagons(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#5a5853"));
    c.fill_rect(0., 0., w, h);
    let rng = random(222.);
    let (wide, tall) = (w / 7., h / 8.);
    let r = tall / 1.5 - 2.2;
    for j in 0..8 {
        for i in 0..7 {
            c.set_fill_style(css(TONE[(rng.next() * 4.) as usize]));
            let y = (j as f64 + 0.5) * tall;
            let shift = (j % 2) as f64 / 2.;
            // Tiles cut by an edge continue at the opposite one.
            for x in [(i as f64 + 0.5 + shift) * wide, (i as f64 - 6.5 + shift) * wide] {
                for v in [y, y - h, y + h] {
                    if x < -wide || v < -tall || v > h + tall {
                        continue;
                    }
                    c.begin_path();
                    for k in 0..6 {
                        let t = k as f64 * js::PI / 3.;
                        let (x, v) = (x + r * js::sin(t), v + r * js::cos(t));
                        if k == 0 { c.move_to(x, v) } else { c.line_to(x, v) }
                    }
                    c.fill();
                }
            }
        }
    }
}
struct Installed;
/// Install the maps on first use. Tokyo never draws them.
pub fn finish_materials(kit: &Surfaces) {
    // Another thread may be building the next station.
    kit.memo.peek(|| {
        let set = |name: &str, map: Texture, roughness: f64, metalness: f64| {
            kit.set(name, Material { map: Some(Arc::new(map)), roughness, metalness, ..Material::standard() });
        };
        // Trapezoidal ribs of a steel roof deck, 0.2 m apart. V runs along the track.
        let deck = canvas_map_later(64., 256., |c, w, _| {
            let ribs = [(0., 26., "#f3f3f1"), (26., 9., "#a9aaa9"), (35., 20., "#cfd0ce"), (55., 9., "#dfe0de")];
            for i in 0..4 {
                for (y, height, color) in ribs {
                    c.set_fill_style(css(color));
                    c.fill_rect(0., i as f64 * 64. + y, w, height);
                }
            }
        });
        let mut tube = Material::basic();
        tube.color.set_rgb(3.6, 3.56, 3.39);
        kit.set("canopy-lamp", tube);
        kit.set(
            "glint",
            Material {
                map: Some(Arc::new(canvas_map_later(64., 128., glint))),
                transparent: true,
                opacity: 0.34,
                depth_write: false,
                blending: Blending::Additive,
                ..Material::basic()
            },
        );
        // Arms and flaps of the fare gates. People walk through them.
        kit.set("gate-arm", Material { roughness: 0.3, metalness: 0.15, ..Material::standard() });
        set("roof-deck", deck.repeating(), 0.6, 0.1);
        if !WEB_LOOK {
            // For the upper side, where the snow lies.
            kit.set("roof-deck-open", kit.material(ROOF_DECK).plain_copy());
        }
        // Lacquered boards of a platform ceiling, 0.3 m wide with an open joint.
        let boards = canvas_map_later(64., 256., |c, w, _| {
            for (i, board) in ["#ecebe9", "#e2e0de", "#f0efed", "#e6e4e2"].into_iter().enumerate() {
                for (y, height, color) in [(0., 6., "#1d1a18"), (6., 3., "#a5a29f"), (9., 46., board), (55., 9., "#c4c2bf")] {
                    c.set_fill_style(css(color));
                    c.fill_rect(0., i as f64 * 64. + y, w, height);
                }
            }
        });
        set("ceiling-board", boards.repeating(), 0.34, 0.08);
        set("ceiling-boss", canvas_map_later(128., 128., boss).repeating(), 0.42, 0.);
        set("ceiling-scale", canvas_map_later(256., 256., scales).repeating(), 0.3, 0.25);
        set("ceiling-cushion", canvas_map_later(256., 256., cushion).repeating(), 0.5, 0.);
        let stone = Arc::new(canvas_map_later(STONES, STONES, paving).repeating());
        // Estimated recess of 0.5 mm across half a joint on the 1.6 m sheet.
        let (normal, wear) = square_maps(&stone, 256, PAVING_INSET / STONES, 0.32);
        let paved = |roughness| Material {
            map: Some(stone.clone()),
            normal_map: normal.clone(),
            roughness_map: wear.clone(),
            normal_scale: if WEB_LOOK { v2(1., 1.) } else { v2(0.5, 0.5) },
            roughness,
            ..Material::standard()
        };
        kit.set("paving", paved(0.33));
        // Mirror-polished granite of Shinbundang, Bundang and GTX-A. It throws
        // back the separate ceiling lights instead of a broad sheen.
        kit.set(
            "paving-gloss",
            Material { map: Some(stone.clone()), color: color(0xdcdbd9), roughness: 0.09, metalness: 0.05, ..Material::standard() },
        );
        for (name, roughness) in [("paving-soft", 0.5), ("paving-matt", 0.72)] {
            kit.set(name, Material { color: color(0xdcdbd9), ..paved(roughness) });
        }
        // Open platforms are walked on in the rain. The same stone has lost its polish.
        kit.set("paving-open", Material { map: Some(stone), color: color(0xd2d2d0), roughness: 0.74, ..Material::standard() });
        if !WEB_LOOK {
            let worn = Texture { repeat: v2(0.5, 0.5), ..canvas_map_later(1024., 1024., weathered).repeating() };
            kit.set("paving-open", Material { map: Some(Arc::new(worn)), color: color(0xd8d7d4), roughness: 0.74, ..Material::standard() });
            kit.set("paving-worn", kit.material(PAVING).plain_copy());
            let blocks = canvas_map_later(512., 512., |c, _, _| blocks(c)).repeating();
            kit.set("paving-block", Material { map: Some(Arc::new(blocks)), roughness: 0.88, ..Material::standard() });
            // Rougher than polished stone, or the light overhead leaves a white patch
            // on the floor that no photograph shows.
            set("paving-grain", canvas_map_later(1024., 1024., grained).repeating(), 0.5, 0.);
            set("paving-fleck", canvas_map_later(1024., 1024., |c, w, h| flecked(c, w, h, false)).repeating(), 0.5, 0.);
            set("paving-fleck-bond", canvas_map_later(1024., 1024., |c, w, h| flecked(c, w, h, true)).repeating(), 0.5, 0.);
            set("paving-plank", canvas_map_later(1024., 1024., planks).repeating(), 0.5, 0.);
            set("paving-slate", canvas_map_later(1024., 1024., slates).repeating(), 0.78, 0.);
        }
        set("wave-tile", canvas_map_later(256., 256., waves).repeating(), 0.78, 0.);
        set("cable-tray", canvas_map_later(64., 64., cable_tray).repeating(), 0.7, 0.);
        set("caution-plate", canvas_map_later(384., 288., caution_plate), 0.6, 0.);
        set("phone-plate", canvas_map_later(192., 192., phone_plate), 0.55, 0.);
        set("front-panel", canvas_map_later(256., 256., front_panel).repeating(), 0.74, 0.);
        let joined = |name: &str, map: Texture| set(name, map, 0.31, 0.02);
        // Chungmuro, line 4: the same square tile at half the size. Keep the
        // joint widths of the two colour maps, with an estimated 1:10 bevel.
        let square = |joint: f64, grout: &'static str| {
            let map = Arc::new(tiles(SQUARE_GRID, SQUARE_GRID, joint, grout, false));
            let (normal_map, roughness_map) = square_maps(&map, 128, 0.5 * joint / JOINTED_SIZE, 0.10);
            Material {
                map: Some(map),
                normal_map,
                roughness_map,
                normal_scale: if WEB_LOOK { v2(1., 1.) } else { v2(0.5, 0.5) },
                roughness: 0.31,
                metalness: 0.02,
                ..Material::standard()
            }
        };
        let mosaic = square(2.6, "#55534e");
        if WEB_LOOK {
            kit.set("wall-square", mosaic.clone());
        }
        kit.set("wall-mosaic", mosaic);
        if !WEB_LOOK {
            // The joints take about a twentieth of the tile and are nearly black
            // (878, 3819, 3868, 3894, 3914, 20285, 26476).
            kit.set("wall-square", square(3.4, "#3b3936"));
        }
        set("wall-hex", canvas_map_later(512., 512., hexagons).repeating(), 0.27, 0.02);
        if WEB_LOOK {
            joined("wall-brick", tiles(4, 2, 3., "#5c5a55", true));
        } else {
            // Dark joints, wider between the courses (20196, 28935, 28957, 4070).
            joined("wall-brick", jointed(4, 2, [4.2, 3.2], "#47443f", true));
        }
        // Jegidong, Jongno 3-ga and Jonggak (4111, 33742, 52970).
        joined("wall-slim", jointed(6, 2, [3.6, 2.6], "#47443f", true));
        // Daecheong lays the same tile without a bond, Hangnyeoul on end.
        joined("wall-course", tiles(4, 2, 3.6, "#3f3e3b", false));
        joined("wall-upright", tiles(2, 4, 3.6, "#3f3e3b", false));
        joined("wall-stave", tall_courses());
        joined("wall-wide", tiles(3, 2, 2.2, "#55534e", false));
        joined("wall-panel", tiles(2, 1, 1.6, "#6c6b69", false));
        // Glazed metal sheets of the Ui-Sinseol Line, 0.72 m by 1.6 m with open
        // dark joints (965, 32957).
        set("wall-sheet", jointed(2, 1, [2.6, 2.2], "#46484b", false), 0.16, 0.02);
        // Folded steel sheet, one rib every 3 cm along the track.
        let ribs = canvas_map_later(8., 256., |c, w, h| {
            for y in js::range(0., h) {
                let v = js::round(214. + 26. * js::sin(js::PI * 2. * y / 16.)) as u32;
                c.set_fill_style(hex(v * 0x01_01_01));
                c.fill_rect(0., y, w, 1.);
            }
        });
        set("wall-ribbed", ribs.repeating(), 0.38, 0.12);
        set("wall-herringbone", canvas_map_later(512., 512., herringbone).repeating(), 0.62, 0.);
        let stones = Some(Arc::new(canvas_map_later(512., 512., rubble).repeating()));
        kit.set("wall-rubble", Material { map: stones.clone(), bump_map: stones, bump_scale: 1.4, roughness: 0.93, ..Material::standard() });
        if !WEB_LOOK {
            let blocks = Some(Arc::new(canvas_map_later(512., 512., ashlar).repeating()));
            kit.set("wall-ashlar", Material { map: blocks.clone(), bump_map: blocks, bump_scale: 1.6, roughness: 0.9, ..Material::standard() });
            set("wall-lozenge", canvas_map_later(1024., 1024., lozenge).repeating(), 0.4, 0.02);
            set("wall-pilaster", canvas_map_later(1024., 1024., pilaster).repeating(), 0.36, 0.02);
        }
        // On the wall and round the columns.
        set("wall-clay", canvas_map_later(384., 256., |c, w, h| clay(c, w, h, true)).repeating(), 0.34, 0.02);
        let mut round = canvas_map_later(384., 256., |c, w, h| clay(c, w, h, false)).repeating();
        round.repeat = v2(3., 2.6);
        set("post-clay", round, 0.34, 0.02);
        // Upright boards 0.45 m wide that run from the skirting to the ceiling.
        let board = canvas_map_later(64., 256., |c, w, _| {
            c.set_fill_style(css("#5b5955"));
            c.fill_rect(0., 0., w, 256.);
            for i in [0, 1] {
                c.set_fill_style(css(TONE[i * 2]));
                c.fill_rect(0., i as f64 * 128. + 1.5, w, 125.);
            }
        });
        set("wall-board", board.repeating(), 0.36, 0.02);
        set("wall-grain", canvas_map_later(1024., 1024., grain).repeating(), 0.38, 0.02);
        set("wall-speckle", canvas_map_later(STONES, STONES, flamed).repeating(), 0.42, 0.02);
        set("ceiling-panel", tiles(2, 1, 1.4, "#8c8a86", false), 0.82, 0.02);
        let marble = marble_map(false);
        // Square post 0.85 m wide. Each face of the unit box carries the whole map.
        let folded = marble_map(true);
        let mut slab = folded.copy();
        set("wall-folded", folded, 0.2, 0.02);
        slab.repeat = v2(0.35, 1.2);
        set("wall-marble", marble, 0.24, 0.02);
        set("wall-granite", canvas_map_later(STONES, STONES, granite).repeating(), 0.36, 0.02);
        set("wall-coarse", canvas_map_later(STONES, STONES, coarse).repeating(), 0.3, 0.02);
        set("post-marble", slab, 0.24, 0.02);
        // Polished speckled granite of the eight-sided posts at Nowon.
        let mut speckle = canvas_map_later(256., 256., |c, w, h| {
            c.set_fill_style(css("#d9d6d2"));
            c.fill_rect(0., 0., w, h);
            let rng = random(713.);
            let tone = ["#8a868370", "#ffffff80", "#5e5a5860", "#b7a99c70"].map(css);
            for n in 0..5200 {
                c.set_fill_style(tone[n % 4]);
                let (x, y) = (rng.next() * w, rng.next() * h);
                let (w, h) = (1. + rng.next() * 2.2, 1. + rng.next() * 2.2);
                c.fill_rect(x, y, w, h);
            }
        })
        .repeating();
        speckle.repeat = v2(4., 3.);
        set("post-stone", speckle, 0.3, 0.02);
        // Upright tiles 0.2 m high, U around the post and V up. The shaft carries its
        // own size in its coordinates, see tile_shaft.
        let (gap, grout) = if WEB_LOOK { ([5., 2.6], "#57554f") } else { ([6.5, 2.8], "#4a4843") };
        let post = jointed(4, 4, gap, grout, false);
        // Dongnimmun and Seoul Station: small square tiles.
        let mut small = post.copy();
        // 0.12 m high on a post that runs on above the low ceiling.
        small.repeat = v2(8.25, 7.);
        set("post-small", small, 0.28, 0.02);
        // Upright tiles of 0.07 × 0.2 m, each file half a tile off the next.
        let mut upright = tiles(8, 2, 4., "#4d4b47", true);
        upright.repeat = v2(6., 12.);
        joined("post-bond", upright);
        let mut staves = canvas_map_later(1024., 432., stave).repeating();
        // `tile_shaft` counts four files and 0.8 m to a repeat.
        staves.repeat = v2(0.25, 0.8 / STAVE_RISE);
        set("post-stave", staves, 0.5, 0.02);
        joined("post-tile-pale", jointed(4, 2, [4., 3.], "#efece4", false));
        let post = Some(Arc::new(post));
        for name in ["post-tile", "post-tile-flat"] {
            kit.set(name, Material { map: post.clone(), roughness: 0.31, metalness: 0.02, ..Material::standard() });
        }
        // Bricks of 0.2 × 0.07 m in running bond around the City Hall columns.
        let mut brick = canvas_map_later(256., 256., |c, w, h| {
            c.set_fill_style(css("#4d4b47"));
            c.fill_rect(0., 0., w, h);
            for j in 0..8 {
                for i in 0..3 {
                    c.set_fill_style(css(TONE[(i + 1 + j * 3) % 4]));
                    let x = (i as f64 - 1.) * 128. + if j % 2 == 1 { 64. } else { 0. };
                    c.fill_rect(x + 2., j as f64 * 32. + 3., 124., 26.);
                }
            }
        })
        .repeating();
        // The drum is 4.1 m around and as tall as the shaft. A square shaft shows
        // one side at a time, just under 1 m wide.
        brick.repeat = v2(10., 6.);
        let mut flat = brick.clone();
        flat.repeat = v2(2., 6.);
        set("post-brick", brick, 0.5, 0.02);
        set("post-brick-flat", flat, 0.5, 0.02);
        // Glazed reeds in four browns stand around the columns of Sillim.
        let mut reed = canvas_map_later(256., 16., |c, w, h| {
            let rng = random(230.);
            c.set_fill_style(css("#5f5146"));
            c.fill_rect(0., 0., w, h);
            let browns = ["#ece2d3", "#8d7a66", "#d3c4b0", "#a99681", "#ece2d3", "#6f5e4f"].map(css);
            for i in js::upto(0., 32., 1.) {
                c.set_fill_style(browns[(rng.next() * 6.) as usize]);
                c.fill_rect(i * 8. + 0.6, 0., 6.8, h);
            }
        })
        .repeating();
        reed.repeat = v2(3., 1.);
        set("post-reed", reed, 0.36, 0.02);
        // Flutes 3 cm wide, 112 round the shaft: Noksapyeong (#26816) and the hall of
        // Baekseok (#31099). They take the colour of the column.
        let mut rib = canvas_map_later(256., 16., |c, w, h| {
            c.set_fill_style(css("#fbfbfa"));
            c.fill_rect(0., 0., w, h);
            let shade = ["#a9a9a9", "#cfcfcf", "#e9e9e8"].map(css);
            for i in js::upto(0., 16., 1.) {
                for (k, tone) in shade.iter().enumerate() {
                    c.set_fill_style(*tone);
                    c.fill_rect(i * 16. + k as f64 * 2., 0., 2., h);
                }
                c.set_fill_style(shade[1]);
                c.fill_rect(i * 16. + 14., 0., 2., h);
            }
        })
        .repeating();
        rib.repeat = v2(7., 1.);
        set("post-rib", rib, 0.42, 0.02);
        kit.sign("locker", &Arc::new(canvas_map_later(128., 416., locker)), 0.74);
        // Painted plates have no light of their own.
        set("hydrant-name", canvas_map_later(64., 208., hydrant_name), 0.6, 0.);
        set("no-entry", canvas_map_later(360., 280., no_entry), 0.6, 0.);
        kit.sign("exit-lamp", &Arc::new(canvas_map_later(160., 88., exit_lamp)), 1.5);
        kit.sign("guide-lamp", &Arc::new(canvas_map_later(180., 64., guide_lamp)), 1.2);
        kit.sign("ui-exit", &Arc::new(canvas_map_later(96., 464., exit_post)), 0.8);
        kit.sign("ui-way", &Arc::new(canvas_map_later(168., 512., exit_panel)), 0.8);
        let studs = Some(Arc::new(canvas_map_later(256., 256., studs).repeating()));
        kit.set("door-studs", Material { map: studs.clone(), bump_map: studs, bump_scale: 0.04, roughness: 0.55, ..Material::standard() });
        if !WEB_LOOK {
            kit.set("studs-open", kit.material(mat("door-studs")).plain_copy());
        }
        Installed
    });
}

/// Moulded plastic seats fixed to a ledge along the wall. Photographs of
/// Muakjae, Apgujeong, Sinsa, Yangjae and Ichon with the screen doors in place.
/// The wall is on the `s` side of `x`.
pub fn bucket_seats(b: &Batch, d: f64, x: f64, s: f64, f: f64, seats: &[u32], ledge: Option<u32>, top: Option<u32>) {
    let pitch = 0.56;
    let count = seats.len() as f64;
    let length = count * pitch;
    let wall = x + s * 0.5;
    b.box_(Mat::BASE, d, wall - s * 0.25, f + 0.17, 0.5, 0.34, length + 0.16, ledge.unwrap_or(0xcfccc2));
    b.box_(Mat::RUBBER, d, wall - s * 0.25, f + 0.05, 0.51, 0.1, length + 0.17, 0x25282b);
    if let Some(top) = top {
        b.box_(Mat::BASE, d, wall - s * 0.25, f + 0.345, 0.54, 0.05, length + 0.2, top);
    }
    // Front lip, hollow, back and rolled top of one shell. The back of the
    // shell faces the wall and is left out.
    let shell = [[0.55, 0.36], [0.57, 0.4], [0.53, 0.435], [0.34, 0.405], [0.22, 0.43], [0.14, 0.56], [0.09, 0.77], [0.05, 0.79]]
        .map(|[u, h]| P(wall - s * u, f + h));
    for (i, &color) in seats.iter().enumerate() {
        let at = d + (i as f64 - (count - 1.) / 2.) * pitch;
        b.sweep(Mat::PAINT, at - 0.225, at + 0.225, &shell, color, 1., 3.2);
        for o in [-1., 1.] {
            b.box_(Mat::PAINT, at + o * 0.225, wall - s * 0.31, f + 0.41, 0.42, 0.07, 0.02, color);
        }
    }
    b.face(Mat::SHADOW, d, wall - s * 0.3, f + 0.03, 1.2, length + 0.7, 0., 0xffffff, -HALF);
}

/// Blocks two units long and one wide, laid in a herringbone. It repeats after four units, so the
/// picture of sixteen has no seam.
fn blocks(c: &Pen) {
    const UNIT: f64 = 32.;
    c.set_fill_style(css("#5f6060"));
    c.fill_rect(0., 0., 512., 512.);
    for (row, col) in (0..16).flat_map(|row| (0..16).map(move |col| (row, col))) {
        let [w, h] = match (col - row as i32).rem_euclid(4) {
            0 => [2., 1.],
            3 => [1., 2.],
            _ => continue,
        };
        let v = 0x8c + (row * 7 + col * 13 + row * col * 5) % 5 * 5;
        c.set_fill_style(hex(v as u32 * 0x01_01_01));
        // A block over the edge comes in again on the other side.
        for (x, y) in [(0., 0.), (-16., 0.), (0., -16.)] {
            c.fill_rect((col as f64 + x) * UNIT + 1.5, (row as f64 + y) * UNIT + 1.5, w * UNIT - 3., h * UNIT - 3.);
        }
    }
}
/// Timber slab in a brushed steel frame with looped ends, along the walls
/// of the Byeollae extension. Two thin bars divide the seat.
pub fn loop_bench(b: &Batch, d: f64, x: f64, f: f64) {
    b.box_(Mat::PAINT, d, x, f + 0.43, 0.44, 0.045, 1.72, 0x9a5a35);
    for o in [-1., 1.] {
        for q in [-0.2, 0.2] {
            b.box_(Mat::STEEL, d + o * 0.9, x + q, f + 0.29, 0.05, 0.58, 0.03, 0xb4b7b7);
        }
        b.box_(Mat::STEEL, d + o * 0.9, x, f + 0.58, 0.45, 0.03, 0.05, 0xb4b7b7);
        b.box_(Mat::STEEL, d + o * 0.9, x, f + 0.02, 0.45, 0.03, 0.05, 0xb4b7b7);
        b.box_(Mat::STEEL, d + o * 0.29, x, f + 0.5, 0.4, 0.018, 0.018, 0xb4b7b7);
        b.box_(Mat::STEEL, d, x + o * 0.16, f + 0.395, 0.04, 0.03, 1.78, 0xa3a6a6);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.3, 3., 0., 0xffffff, -HALF);
}

/// Folded steel stools in front of the wall at the rebuilt stops of Line 1
/// (#1299, #2096, #21089). Open towards the platform.
pub fn steel_stools(b: &Batch, d: f64, x: f64, f: f64) {
    for o in [-1.95, -0.65, 0.65, 1.95] {
        b.box_(Mat::STEEL, d + o, x, f + 0.43, 0.4, 0.02, 0.46, 0xc3c6c6);
        for q in [-1., 1.] {
            b.box_(Mat::STEEL, d + o + q * 0.22, x, f + 0.21, 0.4, 0.42, 0.02, 0xaeb2b2);
        }
        b.face(Mat::SHADOW, d + o, x, f + 0.03, 0.9, 0.9, 0., 0xffffff, -HALF);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorFinish {
    pub head: u32,
    pub frame: u32,
    pub glass: u32,
    /// Tinted edge of the glass in Lines 7 and 8.
    pub rim: Option<u32>,
    /// The grey heads of the later screens carry the names in white.
    pub plain: bool,
    /// Height of the coloured strip under the head, where it is broad.
    pub strip: Option<f64>,
    /// Warning bar across every pane.
    pub bar: Option<u32>,
}
const PALE: DoorFinish = DoorFinish { head: 0xf1f2f1, frame: 0xc6cac8, glass: 0x7da7a5, rim: None, plain: false, strip: None, bar: None };
const DARK: DoorFinish = DoorFinish { frame: 0x4b4d50, glass: 0x8b9698, ..PALE };
const WHITE: DoorFinish = DoorFinish { head: 0xf0f1ee, frame: 0xe4e5e1, glass: 0x6f7d7c, ..PALE };
/// Ui-Sinseol Line: charcoal head over a lime strip, white frames and a red
/// bar on smoked glass at all thirteen stations.
const LIME: DoorFinish =
    DoorFinish { head: 0x4a5156, frame: 0xe0e2e1, glass: 0x6d787c, strip: Some(0.105), bar: Some(0xb23a40), ..PALE };
/// Gyeongui Line below ground: satin grey head and posts, smoked glass
/// (205, 5245, 4887, 5263).
const SMOKED: DoorFinish = DoorFinish { head: 0xa9aaad, frame: 0x8b8d90, glass: 0x5f686a, ..PALE };
/// Byeollae extension: warm grey frames around dark glass, and an amber bar
/// across the fixed panes (#18678, #18798, #18799, #4852, #29287).
const TAUPE: DoorFinish = DoorFinish { head: 0xe4e0da, frame: 0xb3aaa2, glass: 0x5d666b, bar: Some(0xd6a22c), ..PALE };
/// Namwirye opened later with cream screens.
const CREAM: DoorFinish = DoorFinish { head: 0xe6e2d9, frame: 0xe6e2d9, ..PALE };
const TINTED: DoorFinish = DoorFinish { rim: Some(0x6f9c9a), ..PALE };
const SLATE: DoorFinish = DoorFinish { head: 0x8d9397, frame: 0x9fb0ae, rim: Some(0x6f9c9a), plain: true, ..PALE };
/// Full-height screens differ by installer. Lines 3 and 4 have black
/// frames, 5 and 7 pale ones, 8 a grey head with the names in white. Bare
/// metal encloses the slate strip of Line 6 and eastern Line 5.
/// Sinnae opened in 2019 with dark frames and a dark head.
pub fn door_finish(route: &str, id: &str) -> Option<DoorFinish> {
    if route == "Kn" {
        // The panes that open in an emergency carry a red bar (5466, 5636, 6909, 6940).
        return Some(DoorFinish { bar: if WEB_LOOK { None } else { Some(0xb5262c) }, ..WHITE });
    }
    if route == "Kl" {
        return Some(LIME);
    }
    if route == "Kc" {
        return Some(SMOKED);
    }
    let number = id.parse::<u32>().ok();
    let before = |n| number.is_some_and(|id| id < n);
    // The panes of Lines 7 and 8 give the colours of the posts and gaskets.
    let glazed = |look: DoorFinish| match door_panes(route, id) {
        Some(p) => DoorFinish { frame: p.frame.unwrap_or(look.frame), glass: p.glass.unwrap_or(look.glass), rim: Some(p.rim), bar: Some(p.bar), ..look },
        None => look,
    };
    match line(route)? {
        // White heads on Line 1. Frames are bare metal at Jongno 3-ga (#26214),
        // City Hall (#24852) and Seoul (#25566), dark at the other stops.
        1 if matches!(id, "130" | "132" | "133") => Some(DoorFinish { frame: 0xb4b8b8, ..DARK }),
        // Euljiro 3-ga was refitted with dark grey screens by 2022.
        3 if route == "K3" && id == "330" => Some(DoorFinish { head: 0x6b7274, frame: 0x43464a, ..DARK }),
        // Jongno 3-ga, photographs of 2023: light aluminium frames.
        3 if route == "K3" && id == "329" => Some(DoorFinish { frame: 0xc9c8c2, ..DARK }),
        // Yangjae has cream frames and Dogok grey ones, both with dark glass.
        3 if route == "K3" && id == "342" => Some(DoorFinish { frame: 0xc4bca9, ..DARK }),
        3 if route == "K3" && id == "344" => Some(DoorFinish { frame: 0x8d9092, ..DARK }),
        // Bright metal frames at Myeong-dong (24973, 25174, 37032) and Hoehyeon (847, 24976, 40196).
        4 if route == "K4" && matches!(id, "424" | "425") && !WEB_LOOK => Some(DoorFinish { frame: 0xa6a7a4, ..DARK }),
        1 | 3 | 4 => Some(DARK),
        // Gangnam-gu Office and Hak-dong still have white heads, Nonhyeon and
        // the stations beyond it grey ones.
        7 if route == "K7" => Some(glazed(if before(732) { TINTED } else { SLATE })),
        6 if route == "K6" && id == "648" => Some(DoorFinish {
            // Brushed metal over dark frames (#30556).
            head: if WEB_LOOK { 0x747a75 } else { 0xc6c9ca },
            frame: 0x45484a,
            glass: 0x8b9698,
            ..PALE
        }),
        // Bare metal encloses the slate strip of Line 6 and eastern Line 5.
        5 | 6 => door_panes(route, id).map(|panes| DoorFinish {
            head: if door_head(route, id).is_some_and(|head| head.band.is_some()) { 0xc3c7ca } else { PALE.head },
            frame: panes.frame.unwrap_or(PALE.frame),
            glass: panes.glass.unwrap_or(PALE.glass),
            rim: Some(panes.rim),
            bar: Some(panes.bar),
            ..PALE
        }),
        8 if id == "821" => Some(glazed(CREAM)),
        8 if number.is_some_and(|n| n >= 810) => Some(glazed(SLATE)),
        8 => Some(glazed(TAUPE)),
        // Sindorim: white frames on the loop, black ones on the branch.
        2 if id == "234" => Some(if route == "K2D" { DARK } else { WHITE }),
        // Grey metal heads with white names at Sillim (#3797, #23829, #27530)
        // and Bangbae (#5079, #18749, #30085).
        2 if route == "K2" && matches!(id, "225" | "230") && !WEB_LOOK => Some(DoorFinish { frame: 0x5b5f62, glass: 0x8b9da0, rim: Some(0x34383a), ..SLATE }),
        // Yongdu: pale metal frames under the white head (501, 27379).
        2 if route == "K2S" && id == "211-3" && !WEB_LOOK => Some(DoorFinish { frame: 0xa9aeb1, glass: 0x8b9da0, ..PALE }),
        // Black frames at Jamsilsaenae (765, 2970, 29776).
        2 if route == "K2" && id == "217" && !WEB_LOOK => Some(DARK),
        2 => Some(DoorFinish { frame: 0x8e9295, glass: 0x8b9da0, ..PALE }),
        _ => None,
    }
}

/// Shade of a lintel that carries its station names without a backing plate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lintel {
    Pale,
    Grey,
}
pub fn lintel(route: &str, id: &str) -> Option<Lintel> {
    door_finish(route, id).map(|door| if door.head == SLATE.head { Lintel::Grey } else { Lintel::Pale })
}

/// Half the row of slabs before a door of `outer_triangles`: five slabs of 0.3 m
/// where a photograph shows five, else six.
pub fn slab_row(line: &Line, id: &str) -> f64 {
    let five = matches!(id, "156" | "158" | "159" | "160" | "P155" | "P157" | "P158" | "P159" | "P160" | "P161" | "P162" | "P163" | "P164");
    if line.code.starts_with("K1") && five { 0.75 } else { 0.9 }
}
/// Middle of the outer triangles from the axis of the door, on the surface
/// platforms of Korail. Read off the slabs of 0.3 m: two of them at 60 stations,
/// two and a half at Soyosan, Cheongsan, Dongducheon, Sinimun, Tangjeong and
/// Sangnoksu. On the Seohae line under the ground two and a half from Sosa to
/// Siheung City Hall, else two (Choji est.). Those not measured follow the 60, est. Line 3 is left as it was,
/// without a photograph.
pub fn outer_triangles(line: &Line, id: &str) -> Option<f64> {
    if line.code.starts_with("K3") || !is_korail(line, id, true) {
        return None;
    }
    let wide = line.code.starts_with("K1") && matches!(id, "100" | "100-1" | "101" | "121" | "P173") || line.code == "K4" && id == "448"
        || line.code == "Ki" && matches!(id, "S16" | "S17" | "S18" | "S19" | "S20" | "S22");
    Some(if wide { 0.75 } else { 0.6 })
}
/// Second-phase platforms lay red studs across each doorway. Dark arrows at
/// both ends point to the train and one in the middle points out of it.
/// Information screens hang over the doors, turned along the platform.
/// Lines opened since 2016 lay yellow studs in front of the doors only. So do
/// most Korail platforms rebuilt with screen doors, in a single row.
/// Sources in docs/seoul-underground-platforms.md. Sizes are read off the
/// doors. `tone` tints the pads and, with `patch`, a row of slabs behind them.
/// `outer` holds `outer_triangles` and `slab_row`. `open` is for platforms above the ground.
/// That row is five slabs of 0.3 m at Yongsan (38167), Cheongnyangni (40115),
/// Jungnang (39923) and Pyeongnae-Hopyeong (40332); the other stations follow
/// them, est. Eungbong (39928) and Haengsin (38563) have about six.
#[allow(clippy::too_many_arguments)]
pub fn doorway_marks(b: &Batch, positions: &[f64], edge: f64, s: f64, f: f64, width: f64, y: f64, doors: Doors, screens: bool, tone: Color, patch: bool, studs: Option<u32>, outer: Option<[f64; 2]>, open: bool) {
    let pads = matches!(doors, Doors::Pads | Doors::Single);
    let ui = b.course.line.code == "Kl";
    let near = edge + s * if pads { 0.45 } else { 0.488 };
    let far = edge + s * match doors {
            Doors::Single => 0.754,
            Doors::Pads => 1.05,
            Doors::Studs | Doors::Line | Doors::Arrows => 0.792,
        };
    let h = f + 0.012;
    let [beside, half] = outer.unwrap_or_else(|| {
        let half = width / 2. + if pads { 0.2 } else { 0. };
        [half - 0.14, half]
    });
    let bumps = tactile(b, Mat::BUMPS, open);
    let (key, color, tile) = if pads { (bumps, tone, 0.3) } else { (tactile(b, mat("door-studs"), open), geom::color(studs.unwrap_or(0xb9626b)), 0.304) };
    // Broad end on one edge of the studs, point towards the other.
    let arrow = |at: f64, base: f64, tip: f64, span: f64, color: u32| {
        let p = |v: f64, x: f64| b.coord(at + v, x, h + 0.0015);
        b.quad(Mat::BASE, p(-span, base), p(-0.004, tip), p(0.004, tip), p(span, base), color, 1.);
    };
    for (i, &d) in positions.iter().enumerate() {
        if patch {
            b.sweep(bumps, d - 0.75, d + 0.75, &[P(far + s * 0.004, h), P(far + s * 0.304, h)], tone, 0.3, 3.2);
        }
        if !matches!(doors, Doors::Line | Doors::Arrows) {
            b.sweep(key, d - half, d + half, &[P(near, h), P(far, h)], color, tile, 2.);
        }
        // Ui-Sinseol: on the stone between the studs and the doors (#40451, #40145).
        if ui {
            for o in [-1., 1.] {
                arrow(d + o * (half - 0.14), near - s * 0.01, near - s * 0.13, 0.17, 0x26282b);
            }
            arrow(d, near - s * 0.17, near - s * 0.05, 0.13, 0x26282b);
            continue;
        }
        for o in [-1., 1.] {
            arrow(d + o * beside, far, far - s * 0.21, 0.13, 0x3a383b);
        }
        arrow(d, near, near + s * 0.21, 0.13, 0x3a383b);
        let Some(next) = positions.get(i + 1).filter(|_| !pads && screens && i % 4 == 1) else { continue };
        let at = (d + next) / 2.;
        let x = edge + s * 0.66;
        let top = js::min(f + 3.02, y - 0.4);
        for o in [-1., 1.] {
            // A pair back to back, both leaning over the queue.
            let yaw = s * (HALF + o * 0.72);
            let tilt = 0.4;
            let u = at + o * 0.2;
            b.box_r(Mat::RUBBER, u, x, top, 0.56, 0.37, 0.07, 0x24272a, yaw, tilt, 0.);
            let n = js::cos(tilt) * 0.037;
            let (du, dx, dy) = (js::cos(yaw) * n, js::sin(yaw) * n, js::sin(tilt) * 0.037);
            b.box_r(Mat::PAINT, u - du, x + dx, top - dy, 0.5, 0.3, 0.006, 0x16283a, yaw, tilt, 0.);
        }
        b.box_(Mat::STEEL, at, x, (top + 0.1 + y) / 2., 0.045, y - top - 0.1, 0.045, 0x34373a);
    }
}
/// Ribbed slabs run from the studs of one door across the platform, turn at a
/// studded plate and end at the stairs. Only the door just ahead of the stairs
/// has them. Which door it is on site is an estimate (docs/seoul-station-survey.md).
/// The stairs go down the way `way` along the course.
#[allow(clippy::too_many_arguments)]
pub fn guide_way(b: &Batch, doors: &[f64], from: f64, x: f64, to: f64, f: f64, way: f64) {
    aimed_way(b, doors, from, x, to, f, TACTILE_TINT, way);
}
/// The same slabs in another colour. Gives the door they start at.
pub fn toned_way(b: &Batch, doors: &[f64], from: f64, x: f64, to: f64, f: f64, tone: u32) -> Option<f64> {
    aimed_way(b, doors, from, x, to, f, tone, 1.)
}
#[allow(clippy::too_many_arguments)]
fn aimed_way(b: &Batch, doors: &[f64], from: f64, x: f64, to: f64, f: f64, tone: u32, way: f64) -> Option<f64> {
    let door = way * doors.iter().map(|d| way * d).filter(|&d| d < way * to - 0.5).fold(f64::NEG_INFINITY, js::max);
    if !door.is_finite() || js::abs(x - from) < 0.4 {
        return None;
    }
    let (h, turn) = (f + 0.012, x - js::sign(x - from) * 0.15);
    let p = |d: f64, x: f64| b.coord(d, x, h);
    b.floor_quad(Mat::RIBS, [p(door - 0.15, from), p(door + 0.15, from), p(door + 0.15, turn), p(door - 0.15, turn)], tone, 0.3);
    let strip = [P(x - 0.15, h), P(x + 0.15, h)];
    b.sweep(Mat::BUMPS, door - 0.15, door + 0.15, &strip, tone, 0.3, 3.2);
    let (near, end) = (js::min(door + way * 0.15, to), js::max(door + way * 0.15, to));
    b.sweep(Mat::RIBS, near, end, &strip, tone, 0.3, 3.2);
    Some(door)
}

/// Line 1 surface platforms whose stone keeps its polish under a wide roof:
/// Deokgye (#24516), Yangju (#30097), Nogyang (#20624), Ganeung (#20501),
/// Uijeongbu (#19352), Seokgye (#268), Yongsan (#19178), Yeokgok (#503),
/// Bucheon (#27779), Jemulpo (#2041), Byeongjeom (#800) and Tangjeong (#5849).
pub fn open_paving(line: &str, code: &str) -> Mat {
    let polished = matches!(code, "102" | "106" | "107" | "108" | "109" | "110" | "120" | "135" | "146" | "148" | "158" | "P157" | "P173");
    if !(polished && line.starts_with("K1")) {
        OPEN_PAVING
    } else if WEB_LOOK {
        PAVING
    } else {
        WORN_PAVING
    }
}
/// Halls of Incheon Line 1 whose photographs show the lamps in the floor. The
/// others are photographed too dimly to tell (docs/seoul-elevated-platforms.md).
fn mirrored(id: &str) -> bool {
    let n = id.strip_prefix('I').and_then(|n| n.parse::<u32>().ok());
    matches!(n, Some(107..=109 | 112 | 115..=117 | 121 | 124..=126 | 129 | 132 | 133 | 135..=138))
}
/// Stone laid on the platforms of a station. Guseong has matt slate.
pub fn floor_finish(route: &str, id: &str, outdoor: bool) -> Mat {
    // Every EverLine hall is roofed. Its dark granite is polished, and so are the
    // decks of Incheon Line 2 (#19365, #19363) except at Incheon Grand Park.
    if route == "Kk" || route == "Kb" && id != "I226" || route == "Ka" && id == "I110" {
        GLOSS_PAVING
    } else if route.starts_with("Kj") || matches!(route.get(..2), Some("Kc" | "Kf")) && matches!(id, "K110" | "K114" | "K117") {
        // Lamps and doors mirror in the floors of the U Line (29351, 36456),
        // Yongsan (26716, 27775), Oksu (26566) and Cheongnyangni (4223, 42003).
        GLOSS_PAVING
    } else if outdoor {
        open_paving(route, id)
    } else if route == "K7" && ("751"..="759").contains(&id) {
        // Kkachiul to Bupyeong-gu Office (#18790, #18791, #5701, #25410). Sangok and
        // Seongnam, opened later, have the same stone without the polish.
        GLOSS_PAVING
    } else if !WEB_LOOK && (route.starts_with("K9") || route == "Kn") {
        // The lamps stand in the floor of Line 9 as in a mirror (#28931, #28831, #26531).
        GLOSS_PAVING
    } else if matches!(route, "Kd" | "Kg" | "Kh" | "Kl" | "Km")
        || route == "Ka" && mirrored(id)
        || route == "Ki" && id > "S15"
        // The granite is polished at Seoul Station and Dongtan (416, 28403; 126, 6300), dull
        // from Unjeongjungang to Yeonsinnae and at Seongnam (121, 122, 415, 123; 124, 6891).
        || route.starts_with("Ko") && (WEB_LOOK && id != "X110" || matches!(id, "X106" | "X108" | "X111"))
    {
        // Ui-Sinseol lays polished speckled granite, which mirrors its lamps.
        // So does the pale granite of the Gimpo Goldline (#30567, #6715, #30585).
        GLOSS_PAVING
    } else {
        PAVING
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_matching_square_grids_share_their_normal_map() {
        let kit = Surfaces::default();
        finish_materials(&kit);
        let base = kit.material(PAVING);
        if WEB_LOOK {
            for key in [PAVING, SOFT_PAVING, MATT_PAVING, Wall::Square.material(), Wall::Mosaic.material()] {
                assert!(kit.material(key).normal_map.is_none());
            }
            return;
        }
        let normal = base.normal_map.as_ref().unwrap();
        for (key, roughness) in [(PAVING, 0.33), (SOFT_PAVING, 0.5), (MATT_PAVING, 0.72), (WORN_PAVING, 0.33)] {
            let m = kit.vertex_material(key);
            assert!(Arc::ptr_eq(normal, m.normal_map.as_ref().unwrap()));
            assert!(Arc::ptr_eq(base.map.as_ref().unwrap(), m.map.as_ref().unwrap()));
            assert_eq!((m.roughness, m.normal_scale), (roughness, v2(0.5, 0.5)));
        }
        for key in [
            GLOSS_PAVING, OPEN_PAVING, BLOCK_PAVING, GRAIN_PAVING, FLECK_PAVING, FLECK_BOND, PLANK_PAVING, SLATE_PAVING,
            Wall::Brick.material(), Wall::Hex.material(), mat("door-studs"), mat("studs-open"), mat("guide-lamp"), mat("caution-plate"),
        ] {
            assert!(kit.material(key).normal_map.is_none(), "{key:?}");
        }
        let square = kit.material(Wall::Square.material());
        let mosaic = kit.material(Wall::Mosaic.material());
        assert!(!Arc::ptr_eq(square.normal_map.as_ref().unwrap(), mosaic.normal_map.as_ref().unwrap()));
    }

    #[test]
    fn grid_normals_point_into_each_joint_including_the_wrap() {
        use crate::texture::{Format, Image};
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::default();
        finish_materials(&kit);
        // The integrated slope on one side is the depth divided by the texel width.
        for (key, size, slope) in [(PAVING, 256, 0.080_f64), (Wall::Square.material(), 128, 0.085), (Wall::Mosaic.material(), 128, 0.065)] {
            let m = kit.vertex_material(key);
            let n = m.normal_map.as_ref().unwrap();
            let source = m.map.as_ref().unwrap();
            assert_eq!(n.flip_y, source.flip_y);
            assert_eq!(n.matrix().elements, source.matrix().elements);
            let Image::Pixels { format: Format::Rgba8, width, height, data } = &n.image else { panic!("expected RGBA8") };
            assert_eq!((*width, *height), (size, size));
            let pixel = |x: u32, y: u32| {
                let p = ((y * size + x) * 4) as usize;
                [data[p], data[p + 1], data[p + 2]]
            };
            let low = (127.5 * (1. - slope / (1. + slope * slope).sqrt())).round() as u8;
            let (up, down) = if source.flip_y { (low, 255 - low) } else { (255 - low, low) };
            let middle = size / 8;
            for i in 0..4 {
                let next = i * size / 4;
                let prev = (next + size - 1) % size;
                assert_eq!((pixel(prev, middle)[0], pixel(next, middle)[0]), (255 - low, low));
                assert_eq!((pixel(middle, prev)[1], pixel(middle, next)[1]), (up, down));
                assert_eq!(pixel(next + 1, middle), [128, 128, 255]);
                let crossing = pixel(next, next)[0];
                assert!(crossing > low && crossing < 128);
            }
        }
    }

    #[test]
    fn square_roughness_shares_the_stone_but_skips_gloss_signs_and_studs() {
        let kit = Surfaces::default();
        finish_materials(&kit);
        let square = Wall::Square.material();
        let mosaic = Wall::Mosaic.material();
        if WEB_LOOK {
            for key in [PAVING, SOFT_PAVING, MATT_PAVING, square, mosaic] {
                assert!(kit.material(key).roughness_map.is_none());
            }
            return;
        }
        let base = kit.material(PAVING);
        let wear = base.roughness_map.as_ref().unwrap();
        for key in [PAVING, SOFT_PAVING, MATT_PAVING, WORN_PAVING] {
            assert!(Arc::ptr_eq(wear, kit.vertex_material(key).roughness_map.as_ref().unwrap()));
        }
        for key in [square, mosaic] {
            let m = kit.vertex_material(key);
            assert_eq!((m.roughness, m.metalness, m.normal_scale), (0.31, 0.02, v2(0.5, 0.5)));
            assert!(!Arc::ptr_eq(wear, m.roughness_map.as_ref().unwrap()));
        }
        for key in [
            GLOSS_PAVING, OPEN_PAVING, BLOCK_PAVING, GRAIN_PAVING, FLECK_PAVING, FLECK_BOND, PLANK_PAVING, SLATE_PAVING,
            Wall::Brick.material(), Wall::Hex.material(), mat("door-studs"), mat("studs-open"), mat("guide-lamp"), mat("caution-plate"),
        ] {
            assert!(kit.material(key).roughness_map.is_none(), "{key:?}");
        }
    }

    #[test]
    fn square_roughness_preserves_the_grout_and_mean_across_the_wrap() {
        use crate::texture::{Format, Image};
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::default();
        finish_materials(&kit);
        // G at the first two texels outside the joint, then the mean G/255
        // over the sheet after rounding the four-sample averages to bytes.
        for (key, size, edge, expected) in [
            (MATT_PAVING, 256, [249, 253], 0.998146),
            (Wall::Square.material(), 128, [253, 249], 0.996630),
            (Wall::Mosaic.material(), 128, [252, 250], 0.996599),
        ] {
            let m = kit.vertex_material(key);
            let r = m.roughness_map.as_ref().unwrap();
            let n = m.normal_map.as_ref().unwrap();
            assert_eq!(r.matrix().elements, n.matrix().elements);
            assert_eq!((r.flip_y, r.wrap), (n.flip_y, n.wrap));
            let Image::Pixels { format: Format::Rgba8, width, height, data } = &r.image else { panic!("expected RGBA8") };
            assert_eq!((*width, *height), (size, size));
            let green = |x: u32, y: u32| data[((y * size + x) * 4 + 1) as usize];
            let centre = size / 8;
            assert_eq!(green(centre, centre), 255);
            for i in 0..4 {
                let joint = i * size / 4;
                for (d, g) in [255, edge[0], edge[1], 255].into_iter().enumerate() {
                    for x in [joint + d as u32, (joint + size - 1 - d as u32) % size] {
                        assert_eq!((green(x, centre), green(centre, x)), (g, g));
                        assert_eq!((green(x, joint), green(joint, x)), (255, 255));
                    }
                }
            }
            let sum: f64 = data.chunks_exact(4).map(|p| f64::from(p[1])).sum();
            let mean = sum / (255. * f64::from(size * size));
            assert!((mean - expected).abs() < 0.00001 && mean >= 0.995, "{key:?} {mean}");
            assert!(m.roughness * (1. - mean) < 0.0014);
        }
    }

    #[test]
    fn orange_rows_by_station() {
        for (route, id) in [("Kd", "K250"), ("Kd", "K264"), ("Kh", "K417"), ("K4", "446"), ("K4", "455")] {
            assert!(orange_row(route, id), "{route} {id}");
        }
        for (route, id) in [("Kg", "D19"), ("K4", "449"), ("K3", "318"), ("K1", "100"), ("K1S", "P150")] {
            assert!(!orange_row(route, id), "{route} {id}");
        }
        assert!(orange_pads("Kg", "D19"));
    }
    /// Only the lines of Korail move their triangles. Line 3 and Gwanggyo stay.
    #[test]
    fn outer_triangles_by_station() {
        use crate::seoul::network::{Database, seoul_network};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let lines = seoul_network(&db);
        for (route, id, at) in [
            ("Kd", "K250", Some(0.6)),
            ("Kd", "K251", Some(0.6)),
            ("K4", "449", Some(0.6)),
            ("K4", "452", Some(0.6)),
            ("Kd", "K254", Some(0.6)),
            ("K4", "453", Some(0.6)),
            ("Kd", "K255", Some(0.6)),
            ("K4", "456", Some(0.6)),
            ("Kd", "K258", Some(0.6)),
            ("Kh", "K417", Some(0.6)),
            ("K1S", "P150", Some(0.6)),
            ("K1", "100-3", Some(0.6)),
            ("K1", "100-1", Some(0.75)),
            ("K1", "100", Some(0.75)),
            ("K1S", "100", Some(0.75)),
            ("K1", "101", Some(0.75)),
            ("K1", "121", Some(0.75)),
            ("K1S", "P173", Some(0.75)),
            ("K4", "448", Some(0.75)),
            ("K4", "447", Some(0.6)),
            ("Ki", "S16", Some(0.75)),
            ("Ki", "S22", Some(0.75)),
            ("Ki", "S23", Some(0.6)),
            ("Kg", "D19", None),
            ("K3", "318", None),
            ("K4", "411", None),
        ] {
            let line = lines.iter().find(|l| l.code == route).unwrap();
            assert!(line.stops.iter().any(|s| s.code == id), "{route} {id}");
            assert_eq!(outer_triangles(line, id), at, "{route} {id}");
        }
    }
    /// The triangles are 0.26 wide and stay on their row.
    #[test]
    fn slab_rows_by_station() {
        use crate::seoul::network::{Database, seoul_network};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let lines = seoul_network(&db);
        for (route, id, half) in [
            ("K1", "156", 0.75),
            ("K1", "160", 0.75),
            ("K1S", "P155", 0.75),
            ("K1S", "P159", 0.75),
            ("K1S", "P164", 0.75),
            ("K1", "152", 0.9),
            ("K1", "121", 0.9),
            ("K1S", "P156", 0.9),
            ("K1S", "P165", 0.9),
            ("K1S", "P173", 0.9),
            ("K4", "448", 0.9),
            ("Kd", "K267", 0.9),
        ] {
            let line = lines.iter().find(|l| l.code == route).unwrap();
            assert!(line.stops.iter().any(|s| s.code == id), "{route} {id}");
            assert_eq!(slab_row(line, id), half, "{route} {id}");
        }
        for line in &lines {
            for stop in &line.stops {
                if let Some(at) = outer_triangles(line, &stop.code) {
                    assert!(at + 0.13 < slab_row(line, &stop.code), "{} {}", line.code, stop.code);
                }
            }
        }
    }
}
