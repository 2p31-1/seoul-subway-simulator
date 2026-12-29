//! src/scene/stations/platform-form.ts
use crate::canvas::{Pen, canvas_map, css, hex};
use crate::geom::*;
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, Material, Surfaces, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_finish::{BOSS_PITCH, CEILING, CEILING_BOARD, CEILING_BOSS, CEILING_CUSHION, CEILING_PITCH, CUSHION_PITCH, PAVING, PAVING_PITCH, Wall, ceiling_glow};
use crate::scene::station_survey::Lights;
use crate::scene::stations::ceiling_cameras::eye_of;
use crate::scene::stations::ceiling_props::{Aisle, ceiling_props};
use crate::scene::stations::folded_ceiling::folded_ceiling;
use crate::scene::stations::line56_rooms::{Barrel, cove_color, door_cove, duct, duct_names, holed_tile};
use crate::scene::stations::moving_stairs::{BRUSHED, Climb, Side};
use crate::scene::stations::pier_signs::pier_plates;
use crate::scene::stations::ribbed_wall::ribbed_wall;
use crate::scene::stations::stair_bay::{Bay, stair_bay};
use crate::scene::stations::wide_hall::{WideHall, hall_at};
use crate::scene::stations::stone_core::CORE_CEILING;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

// Ceilings, floors and wall bases that set a station apart from the shared
// flat room. Heights are above the platform, estimated from photographs
// against 2.1 m screen-door leaves. Sources in docs/seoul-platform-form.md.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Ceiling {
    Flat,
    Beams,
    Gable,
    Raised,
    Vault,
    Scoop,
    Cove,
    Cavern,
    /// Lining of the stone block that runs along the island.
    Core,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Outer {
    Curve,
    Joints,
    Lines,
}
/// Open metal ceilings: long slats over the whole platform, square patches
/// behind the columns, or rafts hung below the panels along the wall.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Grille {
    All,
    /// The same over the whole platform, as a square grid.
    Grid,
    Patch,
    Raft,
    /// Bands a metre wide across the whole platform.
    Cross,
}
/// Escalators beside the stairs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Lifts {
    #[default]
    None,
    /// One stands on either side of an island and against the wall of a side
    /// platform.
    Beside,
    /// Two stand on the platform side of the stairs.
    Pair,
    /// An island has a single one.
    One,
    /// A side platform has two of them and no steps.
    Only,
}
impl<'de> Deserialize<'de> for Lifts {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match Mark::deserialize(d)? {
            Mark::Flag(false) => Self::None,
            Mark::Flag(true) => Self::Beside,
            Mark::Name("pair") => Self::Pair,
            Mark::Name("one") => Self::One,
            Mark::Name("only") => Self::Only,
            Mark::Name(name) => return Err(serde::de::Error::unknown_variant(name, &["pair", "one", "only"])),
        })
    }
}
/// A feature that is on, or that names its variant.
#[derive(Deserialize)]
#[serde(untagged)]
enum Mark<'a> {
    Flag(bool),
    Name(&'a str),
}
/// Raised panels over half of a broad platform.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Coffer {
    #[default]
    None,
    /// Over the wall half.
    Wall,
    /// Over the half at the doors.
    Doors,
}
impl<'de> Deserialize<'de> for Coffer {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match Mark::deserialize(d)? {
            Mark::Flag(false) => Self::None,
            Mark::Flag(true) => Self::Wall,
            Mark::Name("doors") => Self::Doors,
            Mark::Name(name) => return Err(serde::de::Error::unknown_variant(name, &["doors"])),
        })
    }
}
/// Tubes along the doors: an unbroken row, or broad lamps that stand apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DoorTubes {
    Row,
    Short,
    None,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(untagged)]
enum Tube {
    Row(bool),
    Apart(Apart),
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Apart {
    Short,
}
/// Disc of 1 m that faces the floor, for recessed downlights.
static SPOT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CircleGeometry(&[0.5, 20.]).rotate_x(PI / 2.).bound()));
/// Downlights over the doors in place of a row of tubes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Spots {
    #[default]
    None,
    Pairs,
    /// One close row that washes the panels above the screens.
    Single,
}
impl<'de> Deserialize<'de> for Spots {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match Mark::deserialize(d)? {
            Mark::Flag(false) => Self::None,
            Mark::Flag(true) => Self::Pairs,
            Mark::Name("single") => Self::Single,
            Mark::Name(name) => return Err(serde::de::Error::unknown_variant(name, &["single"])),
        })
    }
}
/// One row of columns splits into a pair of piers in front of the stairs of an
/// island.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouth {
    pub color: u32,
    pub ahead: f64,
    pub round: bool,
}
/// Stairs that are not enclosed: railings, glass or stone at the sides, or an
/// escalator instead.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Flight {
    Open,
    Glass,
    Stone,
    Lift,
    /// Two escalators.
    Pair,
}
/// Air outlets in the flat ceiling.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Vents {
    Round,
    Square,
    /// Tiles with nine round holes.
    Holes,
}
/// An air outlet in a ceiling `h` above the rail: stepped rings 0.62 m across,
/// or a square louvre.
pub fn air_outlet(b: &Batch, kind: Vents, d: f64, x: f64, h: f64) {
    if kind == Vents::Round {
        for (i, q) in [0.31, 0.24, 0.17, 0.1].into_iter().enumerate() {
            let tone = if i % 2 == 1 { 0x8b8984 } else { 0xd9d7d1 };
            b.place(&SPOT, Mat::BASE, d, x, h - 0.024 - i as f64 * 0.004, q * 2., 1., q * 2., tone);
        }
        return;
    }
    if kind == Vents::Holes {
        return holed_tile(b, d, x, h);
    }
    b.box_(Mat::BASE, d, x, h - 0.012, 0.62, 0.024, 0.62, 0xd3d1cb);
    for i in [-2., -1., 0., 1., 2.] {
        b.box_(Mat::BASE, d + i * 0.105, x, h - 0.022, 0.52, 0.02, 0.05, 0x55534f);
    }
}
/// Piers between the two tracks.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Pier {
    #[default]
    Square,
    Round,
    /// A boarded wall closes the gap.
    Wall,
}
/// Lamps that differ from the row of the survey.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Lamps {
    Cone,
    Strip,
}
/// Patterned stone laid over the paving.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Floor {
    Checker,
    Fan,
    Octagon,
    Patch,
    Rosette,
    Squares,
    Clay,
    Spot,
    Slate,
    Marble,
    /// Express Bus Terminal, app only.
    Folded,
    Grid,
    Lattice,
    /// Granite with fine grain and faint joints.
    Speckle,
    /// Beige tiles of 0.2 m with a dark one half as wide at every corner.
    Stepped,
    /// Brown granite laid aslant between broad pale bands (18789, 2995).
    Tilted,
    /// The plain stretches of that floor.
    Quarry,
    /// Seoul Station: bars of black and grey stone laid aslant in a basket weave.
    Weave,
    /// Dull tiles of 0.2 m between dark joints, which take the colour laid
    /// (18619, 20118, 4201).
    Setts,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    pub ceiling: Option<Ceiling>,
    pub panel: Option<u32>,
    pub inner: Option<u32>,
    pub floor: Option<Floor>,
    pub dado: Option<u32>,
    pub dado_height: f64,
    /// Stone of the wall base.
    pub dado_stone: Wall,
    /// 돌 위에 은색 줄 대신 얹힌 어두운 띠의 색.
    pub dado_band: Option<u32>,
    pub lamps: Option<Lamps>,
    pub coffer: Coffer,
    /// The ceiling curves down to the screen-door heads outside the row of
    /// tubes.
    pub eave: bool,
    /// That curve in polished metal instead of the ceiling panels.
    pub eave_steel: Option<u32>,
    /// Width of long ceiling panels laid along the platform.
    pub plank: Option<f64>,
    pub door_spots: Spots,
    /// Distance between fixtures along the platform.
    pub lamp_pitch: f64,
    /// Rows of fixtures side by side over the walkway.
    pub lamp_rows: Option<u8>,
    /// The row over the walkway is one unbroken line of tubes.
    pub lamp_line: bool,
    /// Side platform: one row of lamps at this distance from the rear wall.
    pub lamp_at: Option<f64>,
    /// The vault starts above a tiled wall instead of a lining of large panels.
    pub tiled: bool,
    pub height: f64,
    /// Broad side platforms: depth to the wall and to the columns, from the edge.
    pub width: Option<f64>,
    pub row: Option<f64>,
    /// Beyond this distance past the centre the wall steps forward to the
    /// given depth.
    pub jut: Option<[f64; 2]>,
    /// Length over which the end of the wall turns towards the doors (25220).
    pub slant: f64,
    pub lift: Lifts,
    /// Width of the stairs in the middle of an island, and how far in front of
    /// them two square posts stand.
    pub flight: Option<(f64, Option<f64>)>,
    /// Colour of the square piers along the stairs of a side platform.
    pub beside: Option<u32>,
    /// The walls lean back and curve into the ceiling.
    pub tilt: bool,
    /// Length of a broad bay in front of the stairs under a shallow barrel.
    pub barrel: Option<f64>,
    /// Round tiled columns that go on in line with the pier past the stairs.
    pub after: f64,
    pub after_color: Option<u32>,
    /// A round column this far in front of the stairs instead of the pier.
    pub drum: f64,
    /// Stairs down to another line start this far from the middle of an island.
    pub down: Option<f64>,
    /// Direction of the platform, top step from the centre and sense of the
    /// descent, both towards the end of the line.
    pub pit: Option<[f64; 3]>,
    /// Direction of the platform, line end, near and far limits from the
    /// centre and depth from the edge.
    pub hall: Option<[f64; 5]>,
    /// Distance between the ribs of a coved ceiling.
    pub rib: Option<f64>,
    /// Height of a raised bay without lamps behind its lip.
    pub rise: Option<f64>,
    /// Square panels on a shallow vault or a cove.
    pub squares: bool,
    /// Height at which a cove leaves the wall.
    pub cove_from: f64,
    pub stripe: Option<u32>,
    /// Stone courses across the platform.
    pub cross: Option<u32>,
    /// A coloured course along the platform with others across it.
    pub course: Option<u32>,
    /// Polished squares, where the courses meet if there are any.
    /// Pale guide studs along the platform.
    pub lane: Option<u32>,
    /// From the row of columns to the guiding path, towards the doors.
    pub lane_gap: f64,
    /// Instead of the whole platform, the path starts at the stairs and turns
    /// to the doors after this distance.
    pub lane_foot: Option<f64>,
    /// One path along each side of an island, this far from its edge.
    pub lane_sides: Option<f64>,
    /// Colour of speckled granite paving.
    pub stone: Option<u32>,
    /// Colour of a stone grid in place of black.
    pub lines: Option<u32>,
    pub stud: Option<u32>,
    /// The studs are single slabs that alternate between two rows.
    pub stud_rows: bool,
    /// Barred slabs that lead up to the stairs.
    pub ladder: Option<u32>,
    /// Broad slabs across the row of columns.
    pub slabs: Option<u32>,
    /// Boxed beams below a flat ceiling.
    pub girder: Option<u32>,
    pub girder_pitch: f64,
    /// Width and pitch of the stone courses across the platform.
    pub cross_width: f64,
    pub cross_pitch: f64,
    pub upper: Option<u32>,
    pub skirt: Option<u32>,
    pub pier: Option<u32>,
    pub pier_low: Option<u32>,
    pub pier_shape: Pier,
    /// The piers carry round name plates.
    pub roundel: bool,
    pub outer: Option<Outer>,
    pub outer_top: Option<u32>,
    /// Hoop round the top of the columns.
    pub band: Option<u32>,
    /// Rooms fill the middle of an island, with a wall this far from either edge.
    /// It opens into one hall round the stairs (`APART_HALL`).
    pub apart: Option<f64>,
    /// Wall down the middle of an island.
    pub core: Option<u32>,
    /// The island lies in two bores.
    pub bore: bool,
    /// The wall of the island is striped.
    pub stripes: bool,
    /// Wall between the two tracks.
    pub between: Option<u32>,
    pub between_band: Option<u32>,
    /// Painted ribs of a leaning wall.
    pub ribs: Option<u32>,
    /// Short bars of coloured stone in the floor.
    pub bars: Option<u32>,
    /// Square of paving round the foot of each column.
    pub pad: Option<u32>,
    /// Colour of the open joints that run along a flat ceiling.
    pub groove: Option<u32>,
    /// Metal strips along the platform that hold the ceiling boards.
    pub battens: Option<u32>,
    /// Direction of the platform whose ceiling is open between long slats.
    pub baffle: Option<f64>,
    /// Second colour of the arched panels of a vault.
    pub arches: Option<u32>,
    /// Panels that slope from the ceiling down to the heads of the columns.
    pub spine: Option<u32>,
    /// Wall panels swell out like the side of a tube.
    pub bow: bool,
    /// Height above the platform where the wall of a bored hall starts to lean
    /// in, when that is below the name boards.
    pub leans: Option<f64>,
    /// Small round lamps along the crown of a vault.
    pub domes: bool,
    /// Width and colour of the paving around the middle columns.
    pub heart: Option<(f64, u32)>,
    /// Colour of the stone between the screen doors and the warning strip.
    pub kerb: Option<u32>,
    /// Low panels that close the gaps between the piers.
    pub pier_wall: Option<u32>,
    /// Wall between two platforms in separate tunnels.
    pub divider: Option<u32>,
    /// Open metal ceiling, and where it hangs.
    pub grille: Option<u32>,
    pub grille_at: Option<Grille>,
    /// Smooth panels left beside the slats of a side platform, at the wall and at
    /// the doors.
    pub grille_rim: Option<[f64; 2]>,
    /// Lamps that belong to the curve of a cove or vault: round ones along the cove
    /// of Wangsimni, bows across the vault of Cheonggu.
    pub curve_lamps: bool,
    /// Dark square around the head of each column.
    pub collar: Option<u32>,
    /// Dark course beside the columns, along each row of doors.
    pub edging: Option<u32>,
    /// Radius of the bend above the wall.
    pub reach: Option<f64>,
    /// Sloping panels between the screen doors and the ceiling of an island.
    pub coping: Option<u32>,
    /// Dark slats across the ceiling along the wall of a side platform.
    pub slats: Option<u32>,
    /// A flat ceiling of narrow boards laid across the platform.
    pub boards: bool,
    /// A flat ceiling of pressed panels, each with a round boss.
    pub bosses: bool,
    /// A flat ceiling of square panels with soft corners.
    pub cushions: bool,
    /// Coloured trough with lamps in the ceiling along the rear wall.
    pub trough: Option<u32>,
    /// Light that a bright floor returns to a flat ceiling, as a factor.
    pub bright: Option<f64>,
    /// Coloured ceiling panels: across the aisles and over the columns.
    pub patches: Option<[u32; 2]>,
    /// Guiding slabs, by their distance from the middle of the platform.
    pub trail: &'static [f64],
    pub trail_tone: Option<u32>,
    /// Distance to the second stone course of a pair across the platform.
    pub cross_gap: Option<f64>,
    /// Metal duct along the top of the wall.
    pub conduit: bool,
    /// Round downlights along the doors.
    pub spots: bool,
    /// The middle of the ceiling rises between two lips, lit on the wall side.
    pub tray: bool,
    /// What runs along the doors.
    pub tube: DoorTubes,
    /// The walkway has lamps besides the row at the doors.
    pub aisle: bool,
    /// Hidden tubes light the whole vault, which glows from end to end.
    pub wash: bool,
    /// How far a bored wall leans in from above the name boards.
    pub lean: Option<f64>,
    /// Course beside each row of doors, tied across between the columns.
    pub door_lines: Option<u32>,
    pub door_line_width: f64,
    /// Single dark stones in two staggered rows along the walkway.
    pub dots: Option<u32>,
    /// Two rows of alternating dark stones along the wall.
    pub chequer: Option<u32>,
    /// One barrel from the wall to the doors, this much higher in the middle.
    pub crown: Option<f64>,
    /// The middle of the ceiling rises by this much between two low strips.
    pub bay: Option<f64>,
    /// Panels between the columns and the wall, parted by pale strips.
    pub bay_color: Option<u32>,
    /// Width of the guiding slabs.
    pub trail_width: Option<f64>,
    /// Width of ceiling boards along the platform, with an open joint at each.
    pub slots: Option<f64>,
    pub vents: Option<Vents>,
    /// Clear width of the stairs where it differs from the usual one.
    pub flight_width: Option<f64>,
    pub flight_kind: Option<Flight>,
    /// The joints of the ceiling panels are in the map.
    pub sheet: bool,
    /// Broad flat cross beams of this width, tied by a slim rib.
    pub girder_wide: Option<f64>,
    /// Depth of those beams.
    pub girder_drop: Option<f64>,
    /// Where the beam along the platform runs, from the edge.
    pub girder_at: Option<f64>,
    /// Length of a fixture across the platform.
    pub lamp_span: Option<f64>,
    /// How far the path keeps to one side of an island's single row of columns.
    /// Such a path ends at the foot of the stairs.
    pub lane_beside: Option<f64>,
    /// Radius of the curve between the wall and a flat ceiling.
    pub cuff: Option<f64>,
    /// A barrel vault of this rise covers the narrow part past the step. The rest
    /// is flat.
    pub crest: Option<f64>,
    /// Depth of the folded plates over the narrow part past the step.
    pub folds: Option<f64>,
    /// Rise of a shallow arch over the walkway, between a flat strip along the
    /// wall or the columns and the lamps over the doors.
    pub arc: Option<f64>,
    /// The trail ends this far on either side of the station centre.
    pub trail_to: Option<f64>,
    /// Only columns farther than this from the centre carry the surveyed band.
    pub band_from: Option<f64>,
    /// Walkway between the flight and the wall behind it.
    pub flight_gap: Option<f64>,
    /// Dark blades set across the platform, with tubes between them.
    pub fins: Option<u32>,
    /// Dark slot between the arch and the flat strips beside it.
    pub arc_gap: Option<u32>,
    /// Painted boards beside the lamps at the doors.
    pub door_band: Option<u32>,
    /// Coloured strip across a punched ceiling, one every 5.6 m.
    pub rung: Option<u32>,
    /// Bright metal roll where the wall of a side platform meets the ceiling.
    pub cornice: Option<u32>,
    /// Colour of the joints of a cove of open slats.
    pub rib_tone: Option<u32>,
    /// Short lamps hang below the beam along the platform. The cross beams start
    /// there.
    pub spine_lamps: bool,
    /// One separate lamp over every door in place of a row of tubes.
    pub door_lamps: bool,
    /// Fixtures of the narrow part lie along the platform, unlike the rest.
    pub narrow_lamps: bool,
    /// The columns past the stairs are square like the pier at their foot.
    pub after_square: bool,
    /// The column in front of the step where a platform narrows is square.
    pub step_post: bool,
    /// Square columns have steel corners and stand in the stone of the wall foot.
    pub sleeve: bool,
    /// The path also follows the wall where it steps forward.
    pub lane_on: bool,
    /// Long lamps on both sides of the arch instead of one row at its crown.
    pub arc_rims: bool,
    /// A flat ceiling of finely punched sheet.
    pub holes: bool,
    /// Rows of lamps past the step of the wall, by their distance from it.
    pub narrow_at: &'static [f64],
    /// Rows of lamps where the platform is broad, by their distance from its
    /// edge.
    pub broad_at: Option<&'static [f64]>,
    pub mouth: Option<Mouth>,
    /// Sunken bay with leaning sides in the flat ceiling of the broad part, near
    /// and far side from the edge.
    pub well: Option<[f64; 2]>,
    /// Gain of the ceiling colours.
    pub glow: f64,
    /// Metal cove between the screen doors and the lamps.
    pub cove: Option<u32>,
    /// The vault gives way to a flat ceiling this far on either side of the
    /// station centre.
    pub level: Option<f64>,
    /// This stretch of a vaulted platform is the flat one.
    pub capped: bool,
    /// Of two rows of lamps, the one by the wall runs along the platform and
    /// the one by the doors lies across it.
    pub crossed: bool,
    /// A round duct along the ridge of a gable, with lit names on it.
    pub duct: bool,
}
impl Default for Form {
    fn default() -> Self {
        Self {
            ceiling: None,
            panel: None,
            inner: None,
            floor: None,
            dado: None,
            dado_height: 1.1,
            dado_stone: Wall::Granite,
            dado_band: None,
            lamps: None,
            coffer: Coffer::None,
            eave: false,
            eave_steel: None,
            plank: None,
            door_spots: Spots::None,
            lamp_pitch: 2.8,
            lamp_rows: None,
            lamp_line: false,
            lamp_at: None,
            tiled: false,
            height: 3.3,
            width: None,
            row: None,
            jut: None,
            slant: 0.,
            lift: Lifts::None,
            flight: None,
            beside: None,
            tilt: false,
            barrel: None,
            after: 0.,
            after_color: None,
            drum: 0.,
            down: None,
            pit: None,
            hall: None,
            rib: None,
            rise: None,
            squares: false,
            cove_from: 2.75,
            stripe: None,
            cross: None,
            course: None,
            lane: None,
            lane_gap: 1.,
            lane_foot: None,
            lane_sides: None,
            stone: None,
            lines: None,
            stud: None,
            stud_rows: false,
            ladder: None,
            slabs: None,
            girder: None,
            girder_pitch: 5.6,
            cross_width: 0.3,
            cross_pitch: 8.4,
            upper: None,
            skirt: None,
            pier: None,
            pier_low: None,
            pier_shape: Pier::Square,
            roundel: false,
            outer: None,
            outer_top: None,
            band: None,
            apart: None,
            core: None,
            bore: false,
            stripes: false,
            between: None,
            between_band: None,
            ribs: None,
            bars: None,
            pad: None,
            groove: None,
            battens: None,
            baffle: None,
            arches: None,
            spine: None,
            bow: false,
            leans: None,
            domes: false,
            heart: None,
            kerb: None,
            pier_wall: None,
            divider: None,
            grille: None,
            grille_at: None,
            grille_rim: None,
            curve_lamps: false,
            collar: None,
            edging: None,
            reach: None,
            coping: None,
            slats: None,
            boards: false,
            bosses: false,
            cushions: false,
            trough: None,
            bright: None,
            patches: None,
            trail: &[],
            trail_tone: None,
            cross_gap: None,
            conduit: false,
            spots: false,
            tray: false,
            tube: DoorTubes::Row,
            aisle: true,
            wash: false,
            lean: None,
            door_lines: None,
            door_line_width: 0.4,
            dots: None,
            chequer: None,
            crown: None,
            bay: None,
            bay_color: None,
            trail_width: None,
            slots: None,
            vents: None,
            flight_width: None,
            flight_kind: None,
            girder_wide: None,
            girder_drop: None,
            girder_at: None,
            lamp_span: None,
            lane_beside: None,
            cuff: None,
            crest: None,
            folds: None,
            arc: None,
            trail_to: None,
            band_from: None,
            flight_gap: None,
            fins: None,
            arc_gap: None,
            door_band: None,
            rung: None,
            cornice: None,
            rib_tone: None,
            spine_lamps: false,
            door_lamps: false,
            narrow_lamps: false,
            after_square: false,
            step_post: false,
            sleeve: false,
            lane_on: false,
            arc_rims: false,
            holes: false,
            narrow_at: &[],
            broad_at: None,
            mouth: None,
            well: None,
            sheet: false,
            glow: 1.,
            cove: None,
            level: None,
            capped: false,
            crossed: false,
            duct: false,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Row<'a> {
    route: &'a str,
    #[serde(borrow)]
    ids: Vec<&'a str>,
    ceiling: Option<Ceiling>,
    panel: Option<&'a str>,
    inner: Option<&'a str>,
    floor: Option<Floor>,
    dado: Option<&'a str>,
    dado_height: Option<f64>,
    dado_stone: Option<Wall>,
    dado_band: Option<&'a str>,
    lamps: Option<Lamps>,
    coffer: Option<Coffer>,
    eave: Option<bool>,
    eave_steel: Option<&'a str>,
    plank: Option<f64>,
    door_spots: Option<Spots>,
    lamp_pitch: Option<f64>,
    lamp_rows: Option<u8>,
    lamp_line: Option<bool>,
    lamp_at: Option<f64>,
    tiled: Option<bool>,
    height: Option<f64>,
    width: Option<f64>,
    row: Option<f64>,
    jut: Option<[f64; 2]>,
    slant: Option<f64>,
    lift: Option<Lifts>,
    flight: Option<Vec<f64>>,
    beside: Option<&'a str>,
    tilt: Option<bool>,
    barrel: Option<f64>,
    after: Option<f64>,
    after_color: Option<&'a str>,
    drum: Option<f64>,
    down: Option<f64>,
    pit: Option<[f64; 3]>,
    hall: Option<[f64; 5]>,
    rib: Option<f64>,
    rise: Option<f64>,
    squares: Option<bool>,
    cove_from: Option<f64>,
    stripe: Option<&'a str>,
    cross: Option<&'a str>,
    course: Option<&'a str>,
    lane: Option<&'a str>,
    lane_gap: Option<f64>,
    lane_foot: Option<f64>,
    lane_sides: Option<f64>,
    stone: Option<&'a str>,
    lines: Option<&'a str>,
    stud: Option<&'a str>,
    stud_rows: Option<bool>,
    ladder: Option<&'a str>,
    slabs: Option<&'a str>,
    girder: Option<&'a str>,
    girder_pitch: Option<f64>,
    cross_width: Option<f64>,
    cross_pitch: Option<f64>,
    upper: Option<&'a str>,
    skirt: Option<&'a str>,
    pier: Option<&'a str>,
    pier_low: Option<&'a str>,
    pier_shape: Option<Pier>,
    roundel: Option<bool>,
    outer: Option<Outer>,
    outer_top: Option<&'a str>,
    band: Option<&'a str>,
    apart: Option<f64>,
    core: Option<&'a str>,
    core_shape: Option<&'a str>,
    between: Option<&'a str>,
    between_band: Option<&'a str>,
    ribs: Option<&'a str>,
    bars: Option<&'a str>,
    pad: Option<&'a str>,
    groove: Option<&'a str>,
    battens: Option<&'a str>,
    baffle: Option<f64>,
    arches: Option<&'a str>,
    spine: Option<&'a str>,
    lining: Option<&'a str>,
    bow: Option<f64>,
    domes: Option<bool>,
    heart: Option<(f64, &'a str)>,
    kerb: Option<&'a str>,
    pier_wall: Option<&'a str>,
    divider: Option<&'a str>,
    grille: Option<&'a str>,
    grille_at: Option<Grille>,
    grille_rim: Option<[f64; 2]>,
    collar: Option<&'a str>,
    edging: Option<&'a str>,
    reach: Option<f64>,
    coping: Option<&'a str>,
    slats: Option<&'a str>,
    boards: Option<bool>,
    bosses: Option<bool>,
    cushions: Option<bool>,
    trough: Option<&'a str>,
    bright: Option<f64>,
    patches: Option<[&'a str; 2]>,
    trail: Option<Vec<f64>>,
    trail_tone: Option<&'a str>,
    cross_gap: Option<f64>,
    conduit: Option<bool>,
    spots: Option<bool>,
    tray: Option<bool>,
    tube: Option<Tube>,
    aisle: Option<bool>,
    wash: Option<bool>,
    lean: Option<f64>,
    door_lines: Option<&'a str>,
    door_line_width: Option<f64>,
    dots: Option<&'a str>,
    chequer: Option<&'a str>,
    crown: Option<f64>,
    bay: Option<f64>,
    bay_color: Option<&'a str>,
    trail_width: Option<f64>,
    slots: Option<f64>,
    vents: Option<Vents>,
    flight_width: Option<f64>,
    flight_kind: Option<Flight>,
    girder_wide: Option<f64>,
    girder_drop: Option<f64>,
    girder_at: Option<f64>,
    lamp_span: Option<f64>,
    lane_beside: Option<f64>,
    cuff: Option<f64>,
    crest: Option<f64>,
    folds: Option<f64>,
    arc: Option<f64>,
    trail_to: Option<f64>,
    band_from: Option<f64>,
    flight_gap: Option<f64>,
    fins: Option<&'a str>,
    arc_gap: Option<&'a str>,
    door_band: Option<&'a str>,
    rung: Option<&'a str>,
    cornice: Option<&'a str>,
    rib_tone: Option<&'a str>,
    spine_lamps: Option<bool>,
    door_lamps: Option<bool>,
    narrow_lamps: Option<&'a str>,
    after_square: Option<bool>,
    step_post: Option<bool>,
    sleeve: Option<bool>,
    lane_on: Option<bool>,
    arc_rims: Option<bool>,
    holes: Option<bool>,
    narrow_at: Option<Vec<f64>>,
    broad_at: Option<Vec<f64>>,
    /// Colour, distance and, for round piers, their shape.
    mouth: Option<Vec<serde_json::Value>>,
    well: Option<[f64; 2]>,
}
// Several rows may describe one station. Later ones add to it.
static FORMS: LazyLock<HashMap<(&str, &str), Form>> = LazyLock::new(|| {
    let rows: Vec<Row<'static>> = serde_json::from_str(include_str!("../../data/platform-form.json")).unwrap();
    let hex = |s: Option<&str>| s.map(|s| u32::from_str_radix(&s[1..], 16).unwrap());
    let mut forms = HashMap::<_, Form>::new();
    for r in rows {
        let trail: Option<&'static [f64]> = r.trail.map(|p| &*p.leak());
        let narrow_at: Option<&'static [f64]> = r.narrow_at.map(|p| &*p.leak());
        let broad_at: Option<&'static [f64]> = r.broad_at.map(|p| &*p.leak());
        let mouth = r.mouth.map(|m| Mouth { color: hex(m[0].as_str()).unwrap(), ahead: m[1].as_f64().unwrap(), round: m.len() > 2 });
        let flight = r.flight.map(|p| (p[0], p.get(1).copied()));
        for id in r.ids {
            let p = forms.entry((r.route, id)).or_default();
            p.ceiling = r.ceiling.or(p.ceiling);
            p.panel = hex(r.panel).or(p.panel);
            p.inner = hex(r.inner).or(p.inner);
            p.floor = r.floor.or(p.floor);
            p.dado = hex(r.dado).or(p.dado);
            p.dado_height = r.dado_height.unwrap_or(p.dado_height);
            p.dado_stone = r.dado_stone.unwrap_or(p.dado_stone);
            p.dado_band = hex(r.dado_band).or(p.dado_band);
            p.lamps = r.lamps.or(p.lamps);
            p.coffer = r.coffer.unwrap_or(p.coffer);
            p.eave = r.eave.unwrap_or(p.eave);
            p.eave_steel = hex(r.eave_steel).or(p.eave_steel);
            p.plank = r.plank.or(p.plank);
            p.door_spots = r.door_spots.unwrap_or(p.door_spots);
            p.lamp_pitch = r.lamp_pitch.unwrap_or(p.lamp_pitch);
            p.lamp_rows = r.lamp_rows.or(p.lamp_rows);
            p.lamp_line = r.lamp_line.unwrap_or(p.lamp_line);
            p.lamp_at = r.lamp_at.or(p.lamp_at);
            p.tiled = r.tiled.unwrap_or(p.tiled);
            p.height = r.height.unwrap_or(p.height);
            p.width = r.width.or(p.width);
            p.row = r.row.or(p.row);
            p.jut = r.jut.or(p.jut);
            p.slant = r.slant.unwrap_or(p.slant);
            p.lift = r.lift.unwrap_or(p.lift);
            p.flight = flight.or(p.flight);
            p.beside = hex(r.beside).or(p.beside);
            p.tilt = r.tilt.unwrap_or(p.tilt);
            p.barrel = r.barrel.or(p.barrel);
            p.after = r.after.unwrap_or(p.after);
            p.after_color = hex(r.after_color).or(p.after_color);
            p.drum = r.drum.unwrap_or(p.drum);
            p.down = r.down.or(p.down);
            p.pit = r.pit.or(p.pit);
            p.hall = r.hall.or(p.hall);
            p.rib = r.rib.or(p.rib);
            p.rise = r.rise.or(p.rise);
            p.squares = r.squares.unwrap_or(p.squares);
            p.cove_from = r.cove_from.unwrap_or(p.cove_from);
            p.stripe = hex(r.stripe).or(p.stripe);
            p.cross = hex(r.cross).or(p.cross);
            p.course = hex(r.course).or(p.course);
            p.lane = hex(r.lane).or(p.lane);
            p.lane_gap = r.lane_gap.unwrap_or(p.lane_gap);
            p.lane_foot = r.lane_foot.or(p.lane_foot);
            p.lane_sides = r.lane_sides.or(p.lane_sides);
            p.stone = hex(r.stone).or(p.stone);
            p.lines = hex(r.lines).or(p.lines);
            p.stud = hex(r.stud).or(p.stud);
            p.stud_rows = r.stud_rows.unwrap_or(p.stud_rows);
            p.ladder = hex(r.ladder).or(p.ladder);
            p.slabs = hex(r.slabs).or(p.slabs);
            p.girder = hex(r.girder).or(p.girder);
            p.girder_pitch = r.girder_pitch.unwrap_or(p.girder_pitch);
            p.cross_width = r.cross_width.unwrap_or(p.cross_width);
            p.cross_pitch = r.cross_pitch.unwrap_or(p.cross_pitch);
            p.upper = hex(r.upper).or(p.upper);
            p.skirt = hex(r.skirt).or(p.skirt);
            p.pier = hex(r.pier).or(p.pier);
            p.pier_low = hex(r.pier_low).or(p.pier_low);
            p.pier_shape = r.pier_shape.unwrap_or(p.pier_shape);
            p.roundel = r.roundel.unwrap_or(p.roundel);
            p.outer = r.outer.or(p.outer);
            p.outer_top = hex(r.outer_top).or(p.outer_top);
            p.band = hex(r.band).or(p.band);
            p.apart = r.apart.or(p.apart);
            p.core = hex(r.core).or(p.core);
            if let Some(shape) = r.core_shape {
                p.bore = shape == "bore";
                p.stripes = shape == "stripes";
            }
            p.between = hex(r.between).or(p.between);
            p.between_band = hex(r.between_band).or(p.between_band);
            p.ribs = hex(r.ribs).or(p.ribs);
            p.bars = hex(r.bars).or(p.bars);
            p.pad = hex(r.pad).or(p.pad);
            p.groove = hex(r.groove).or(p.groove);
            p.battens = hex(r.battens).or(p.battens);
            p.baffle = r.baffle.or(p.baffle);
            p.arches = hex(r.arches).or(p.arches);
            p.spine = hex(r.spine).or(p.spine);
            p.bow |= r.lining == Some("bow");
            p.leans = r.bow.or(p.leans);
            p.domes = r.domes.unwrap_or(p.domes);
            p.heart = r.heart.map(|(width, c)| (width, hex(Some(c)).unwrap())).or(p.heart);
            p.kerb = hex(r.kerb).or(p.kerb);
            p.pier_wall = hex(r.pier_wall).or(p.pier_wall);
            p.divider = hex(r.divider).or(p.divider);
            p.grille = hex(r.grille).or(p.grille);
            p.grille_at = r.grille_at.or(p.grille_at);
            p.grille_rim = r.grille_rim.or(p.grille_rim);
            p.collar = hex(r.collar).or(p.collar);
            p.edging = hex(r.edging).or(p.edging);
            p.reach = r.reach.or(p.reach);
            p.coping = hex(r.coping).or(p.coping);
            p.slats = hex(r.slats).or(p.slats);
            p.boards = r.boards.unwrap_or(p.boards);
            p.bosses = r.bosses.unwrap_or(p.bosses);
            p.cushions = r.cushions.unwrap_or(p.cushions);
            p.trough = hex(r.trough).or(p.trough);
            p.bright = r.bright.or(p.bright);
            p.patches = r.patches.map(|p| p.map(|c| hex(Some(c)).unwrap())).or(p.patches);
            p.trail = trail.unwrap_or(p.trail);
            p.trail_tone = hex(r.trail_tone).or(p.trail_tone);
            p.cross_gap = r.cross_gap.or(p.cross_gap);
            p.conduit = r.conduit.unwrap_or(p.conduit);
            p.spots = r.spots.unwrap_or(p.spots);
            p.tray = r.tray.unwrap_or(p.tray);
            p.tube = r.tube.map_or(p.tube, |tube| match tube {
                Tube::Row(true) => DoorTubes::Row,
                Tube::Row(false) => DoorTubes::None,
                Tube::Apart(Apart::Short) => DoorTubes::Short,
            });
            p.aisle = r.aisle.unwrap_or(p.aisle);
            p.wash = r.wash.unwrap_or(p.wash);
            p.lean = r.lean.or(p.lean);
            p.door_lines = hex(r.door_lines).or(p.door_lines);
            p.door_line_width = r.door_line_width.unwrap_or(p.door_line_width);
            p.dots = hex(r.dots).or(p.dots);
            p.chequer = hex(r.chequer).or(p.chequer);
            p.crown = r.crown.or(p.crown);
            p.bay = r.bay.or(p.bay);
            p.bay_color = hex(r.bay_color).or(p.bay_color);
            p.trail_width = r.trail_width.or(p.trail_width);
            p.slots = r.slots.or(p.slots);
            p.vents = r.vents.or(p.vents);
            p.flight_width = r.flight_width.or(p.flight_width);
            p.flight_kind = r.flight_kind.or(p.flight_kind);
            p.girder_wide = r.girder_wide.or(p.girder_wide);
            p.girder_drop = r.girder_drop.or(p.girder_drop);
            p.girder_at = r.girder_at.or(p.girder_at);
            p.lamp_span = r.lamp_span.or(p.lamp_span);
            p.lane_beside = r.lane_beside.or(p.lane_beside);
            p.cuff = r.cuff.or(p.cuff);
            p.crest = r.crest.or(p.crest);
            p.folds = r.folds.or(p.folds);
            p.arc = r.arc.or(p.arc);
            p.trail_to = r.trail_to.or(p.trail_to);
            p.band_from = r.band_from.or(p.band_from);
            p.flight_gap = r.flight_gap.or(p.flight_gap);
            p.fins = hex(r.fins).or(p.fins);
            p.arc_gap = hex(r.arc_gap).or(p.arc_gap);
            p.door_band = hex(r.door_band).or(p.door_band);
            p.rung = hex(r.rung).or(p.rung);
            p.cornice = hex(r.cornice).or(p.cornice);
            p.rib_tone = hex(r.rib_tone).or(p.rib_tone);
            p.spine_lamps = r.spine_lamps.unwrap_or(p.spine_lamps);
            p.door_lamps = r.door_lamps.unwrap_or(p.door_lamps);
            p.narrow_lamps |= r.narrow_lamps == Some("along");
            p.after_square = r.after_square.unwrap_or(p.after_square);
            p.step_post = r.step_post.unwrap_or(p.step_post);
            p.sleeve = r.sleeve.unwrap_or(p.sleeve);
            p.lane_on = r.lane_on.unwrap_or(p.lane_on);
            p.arc_rims = r.arc_rims.unwrap_or(p.arc_rims);
            p.holes = r.holes.unwrap_or(p.holes);
            p.narrow_at = narrow_at.unwrap_or(p.narrow_at);
            p.broad_at = broad_at.or(p.broad_at);
            p.mouth = mouth.or(p.mouth);
            p.well = r.well.or(p.well);
            p.sheet = matches!(r.route, "K2" | "K2D" | "K2S" | "K3" | "K4" | "K5" | "K6");
            // Lines 7 and 8 were surveyed from lit ceilings. The scene lamps point
            // down and leave these colours at about a fifth of the photographs.
            p.glow = if matches!(r.route, "K7" | "K8") { 2.4 } else { 1. };
        }
    }
    if !WEB_LOOK {
        forms.entry(("K7", "734")).or_default().floor = Some(Floor::Folded);
        forms.entry(("K7", "717")).or_default().floor = Some(Floor::Tilted);
        // The cab film gPu-4oOsXZc shows round plates on the piers of Seocho too.
        forms.entry(("K2", "224")).or_default().roundel = true;
        // Photographs of Myeong-dong show the same burgundy enamel as on Line 2.
        forms.entry(("K4", "424")).or_default().coping = Some(0x76535d);
        // At Cheonho the pale slabs run between the columns and the doors.
        forms.entry(("K5", "547")).or_default().trail = &[-1.55];
        for (&(route, id), form) in &mut forms {
            if matches!(route, "K5" | "K6") && form.ceiling.is_some() {
                form.cove = cove_color(route, id);
            }
        }
        // The vaults of Hapjeong and Korea University end at a wall across the
        // platform, with a flat ceiling between them (#2977, #25292).
        for id in ["622", "640"] {
            let form = forms.entry(("K6", id)).or_default();
            (form.level, form.vents, form.bright) = (Some(24.), Some(Vents::Square), Some(1.6));
        }
        forms.entry(("K6", "628")).or_default().vents = Some(Vents::Holes);
        forms.entry(("K6", "636")).or_default().vents = Some(Vents::Square);
        forms.entry(("K5", "P555")).or_default().crossed = true;
        // 915, 26406 and 28008, 41223 and 41226.
        for id in ["537", "540"] {
            forms.entry(("K5", id)).or_default().curve_lamps = true;
        }
        forms.entry(("K5", "544")).or_default().duct = true;
        // Pale guiding slabs beside the columns of Sangil-dong (#28495).
        let sangil = forms.entry(("K5", "553")).or_default();
        (sangil.trail, sangil.trail_tone) = (&[-1.05], Some(0xcfc9bf));
        forms.entry(("K5", "528")).or_default().bright = Some(1.3);
        // Lit beige boards between the lamps of Gangdong (#4202, #7963, #18781).
        let gangdong = forms.entry(("K5", "548")).or_default();
        (gangdong.panel, gangdong.bright) = (Some(0xd8c2a8), Some(1.5));
    }
    forms
});
/// Branch trains to Macheon share the platforms of Line 5.
pub fn platform_form(route: &str, id: &str) -> Option<Form> {
    let route = match route {
        "K5M" => "K5",
        "K1S" | "K1D" => "K1",
        _ => route,
    };
    FORMS.get(&(route, id)).copied()
}

/// Tint for the yellow tactile paving, the median of 55 platform photographs.
pub const AGED_YELLOW: Color = rgb(0.84, 0.8, 0.82);

impl Floor {
    /// Kinds with a map of their own. Marble, speckle and grid share those
    /// of the walls and the paving.
    fn name(self) -> &'static str {
        match self {
            Floor::Checker => "floor-checker",
            Floor::Fan => "floor-rings",
            Floor::Octagon => "floor-octagon",
            Floor::Patch => "floor-patch",
            Floor::Rosette => "floor-rosette",
            Floor::Squares => "floor-squares",
            Floor::Clay => "floor-clay",
            Floor::Spot => "floor-spot",
            Floor::Slate => "floor-slate",
            Floor::Marble => "wall-marble",
            Floor::Folded => "wall-folded",
            Floor::Grid => "paving",
            Floor::Lattice => "floor-lattice",
            Floor::Speckle => "wall-speckle",
            Floor::Stepped => "floor-stepped",
            Floor::Tilted => "floor-tilted",
            Floor::Quarry => "floor-quarry",
            Floor::Weave => "floor-weave",
            Floor::Setts => "floor-setts",
        }
    }
    pub fn material(self) -> Mat {
        mat(self.name())
    }
    /// Repeat in metres: 0.4 m black and white stones, rings of small setts
    /// round the columns, 0.3 m clay tiles with odd patches, plain yellow-brown
    /// clay, 0.6 m stones in a grid of brown rows, dark 0.4 × 1.2 m slabs
    /// in a slanting herringbone, 0.2 m pink tiles in fours between single
    /// rows of grey stone, rings of setts 1.4 m across, and 0.4 m stones in
    /// two greys. Nested octagons of brown lines, each across four 0.4 m
    /// tiles, take the colour laid.
    pub fn pitch(self) -> f64 {
        match self {
            Floor::Checker | Floor::Octagon | Floor::Squares | Floor::Quarry | Floor::Setts => 1.6,
            Floor::Weave => 1.6 * js::sqrt(2.),
            Floor::Fan => 3.1,
            Floor::Clay => 2.4,
            Floor::Patch => 4.8,
            Floor::Spot => SPOT_PITCH,
            Floor::Slate => 1.2 * js::sqrt(2.),
            Floor::Marble | Floor::Folded => Wall::Marble.pitch(),
            Floor::Speckle => Wall::Speckle.pitch(),
            Floor::Grid => PAVING_PITCH,
            Floor::Lattice => 2.,
            Floor::Stepped => 1.,
            Floor::Tilted => TILTED_PITCH,
            Floor::Rosette => 2.8,
        }
    }
    fn roughness(self) -> f64 {
        match self {
            Floor::Checker | Floor::Squares => 0.28,
            Floor::Fan | Floor::Octagon => 0.7,
            Floor::Rosette => 0.36,
            Floor::Setts => 0.62,
            _ => 0.45,
        }
    }
}
fn checker(c: &Pen) {
    c.set_fill_style(css("#77746f"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..4 {
        for j in 0..4 {
            c.set_fill_style(css(if (i + j) % 2 == 1 { "#26262a" } else { "#eeeeea" }));
            c.fill_rect(i as f64 * 128. + 1., j as f64 * 128. + 1., 126., 126.);
        }
    }
}
fn squares(c: &Pen) {
    c.set_fill_style(css("#807d78"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..4 {
        for j in 0..4 {
            c.set_fill_style(css(if (i + j) % 2 == 1 { "#8f8c87" } else { "#c3c0b8" }));
            c.fill_rect(i as f64 * 128. + 1., j as f64 * 128. + 1., 126., 126.);
        }
    }
}
/// Each row climbs by one small stone, so the dark ones form aslant lines.
fn stepped(c: &Pen, rng: &Random) {
    const S: f64 = 51.2;
    c.set_fill_style(css("#6d665e"));
    c.fill_rect(0., 0., 512., 512.);
    // The pattern repeats every five small stones along both axes.
    let shades: Vec<u32> = (0..20).map(|_| js::round(rng.next() * 14.) as u32 * 0x01_01_01).collect();
    for i in -12..13_i32 {
        for j in -12..13_i32 {
            let (x, y) = ((2 * i - j) as f64, (i + 2 * j) as f64);
            if !(-3. ..11.).contains(&x) || !(-3. ..11.).contains(&y) {
                continue;
            }
            let k = ((2 * i - j).rem_euclid(10) * 10 + (i + 2 * j).rem_euclid(10)) as usize % shades.len();
            c.set_fill_style(hex(0xb5a58c + shades[k]));
            c.fill_rect(x * S + 1.5, y * S + 1.5, S * 2. - 3., S * 2. - 3.);
            c.set_fill_style(hex(0x645f5b + shades[k]));
            c.fill_rect((x + 2.) * S + 1.5, y * S + 1.5, S - 3., S - 3.);
        }
    }
}
fn quarry(c: &Pen, rng: &Random) {
    c.set_fill_style(css("#6d665e"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..8 {
        for j in 0..8 {
            c.set_fill_style(hex(0xb0a28b + js::round(rng.next() * 14.) as u32 * 0x01_01_01));
            c.fill_rect(i as f64 * 64. + 1., j as f64 * 64. + 1., 62., 62.);
        }
    }
}
fn setts(c: &Pen, rng: &Random) {
    c.set_fill_style(css("#67625c"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..8 {
        for j in 0..8 {
            let v = js::round(228. + rng.next() * 16.) as u32;
            c.set_fill_style(hex(v * 0x01_01_01));
            c.fill_rect(i as f64 * 64. + 1.2, j as f64 * 64. + 1.2, 61.6, 61.6);
        }
    }
}
/// Square blocks of four bars, 0.4 × 1.6 m each. Every other block is turned,
/// so the square repeat is the diagonal of a block.
fn weave(c: &Pen) {
    let block = 512. / js::sqrt(2.);
    let bar = block / 4.;
    let tones = ["#3b3c40", "#a29e96", "#47484c", "#8b8882"].map(css);
    c.save();
    c.rotate(PI / 4.);
    for i in -2..4_i32 {
        for j in -3..3_i32 {
            let (x, y) = (i as f64 * block, j as f64 * block);
            for (k, tone) in tones.iter().enumerate() {
                let o = k as f64 * bar;
                c.set_fill_style(*tone);
                if (i + j) % 2 == 0 {
                    c.fill_rect(x, y + o, block + 0.5, bar + 0.5);
                } else {
                    c.fill_rect(x + o, y, bar + 0.5, block + 0.5);
                }
            }
        }
    }
    c.restore();
}
fn octagons(c: &Pen, rng: &Random) {
    c.set_fill_style(css("#75716a"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..4 {
        for j in 0..4 {
            let v = js::round(222. + rng.next() * 20.) as u32;
            c.set_fill_style(hex(v * 0x01_01_01));
            c.fill_rect(i as f64 * 128. + 1.5, j as f64 * 128. + 1.5, 125., 125.);
        }
    }
    c.set_stroke_style(css("#8a7d70"));
    c.set_line_width(3.);
    for i in [0., 1.] {
        for j in [0., 1.] {
            for r in [28., 40., 72., 83., 94., 118.] {
                c.begin_path();
                for k in 0..8 {
                    let t = PI / 4. * (k as f64 + 0.5);
                    let (x, y) = (i * 256. + 128. + r * js::cos(t), j * 256. + 128. + r * js::sin(t));
                    if k > 0 { c.line_to(x, y) } else { c.move_to(x, y) }
                }
                c.close_path();
                c.stroke();
            }
        }
    }
}
fn rosettes(c: &Pen) {
    const R: f64 = 128.;
    let tones = ["#b5aea4", "#a9a298", "#bdb6ad", "#a29b92"].map(css);
    c.set_line_width(3.);
    c.set_stroke_style(css("#5f5b56"));
    // Whole circles set close together, each over the edge of the last row.
    for row in -2..7_i32 {
        for col in -1..3_i32 {
            let x = col as f64 * 2. * R + if row & 1 == 1 { R } else { 0. };
            let y = row as f64 * R;
            for (ring, n) in [24, 20, 15, 9, 5].into_iter().enumerate() {
                let radius = R * (5 - ring) as f64 / 5.;
                let ring = ring as i32;
                for k in 0..n {
                    let t = 2. * PI * (k as f64 + ring as f64 * 0.4) / n as f64;
                    c.set_fill_style(tones[((k * 3 + ring + (row & 3) + (col & 1)) % 4) as usize]);
                    c.begin_path();
                    c.move_to(x, y);
                    c.arc(x, y, radius, t, t + 2. * PI / n as f64);
                    c.close_path();
                    c.fill();
                    c.stroke();
                }
            }
        }
    }
}
fn patches(c: &Pen, rng: &Random) {
    // Column, row, width, height.
    let odd = [
        ([2, 3, 4, 3], "#7f7f5c"),
        ([10, 9, 4, 2], "#7d8488"),
        ([13, 2, 2, 2], "#c9b4a0"),
        ([6, 13, 2, 1], "#ddd8cd"),
    ];
    let clay = ["#b18c78", "#aa8571", "#b8937e"];
    c.set_fill_style(css("#66564c"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..16 {
        for j in 0..16 {
            let patch = odd.iter().find(|([x, y, w, h], _)| (*x..x + w).contains(&i) && (*y..y + h).contains(&j));
            let base = match patch {
                Some((_, color)) => color,
                None if j == 7 => "#d9d5cb",
                None => clay[(rng.next() * 3.) as usize],
            };
            c.set_fill_style(css(base));
            c.fill_rect(i as f64 * 32. + 1., j as f64 * 32. + 1., 30., 30.);
        }
    }
}
fn clay(c: &Pen, rng: &Random) {
    let tones = ["#c09a55", "#b48c48", "#caa763", "#a98243", "#bd9650"].map(css);
    c.set_fill_style(css("#6d5a3a"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..8 {
        for j in 0..8 {
            c.set_fill_style(tones[(rng.next() * 5.) as usize]);
            c.fill_rect(i as f64 * 64. + 1., j as f64 * 64. + 1., 62., 62.);
        }
    }
}
fn lattice(c: &Pen, rng: &Random) {
    let size = 512. / 10.;
    let stones = ["#6f6862", "#77706a"].map(css);
    let tiles = ["#c9aca0", "#c3a497", "#cdb2a6"].map(css);
    c.set_fill_style(css("#7d6c62"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..10 {
        for j in 0..10 {
            let joint = i % 5 == 4 || j % 5 == 4;
            c.set_fill_style(if joint { stones[(i + j) % 2] } else { tiles[(rng.next() * 3.) as usize] });
            c.fill_rect(i as f64 * size + 1., j as f64 * size + 1., size - 2., size - 2.);
        }
    }
}
/// Twelve granite stones of 0.6 m a side at Bokjeong (#18800): brown rows cross
/// every sixth stone over the platform and every fourth along it, and the
/// stones where they meet are black.
const SPOT_PITCH: f64 = 7.2;
/// From the middle of the platform to the start of the pattern on its left half,
/// so that the black stones lie as far out as on the right.
const SPOT_TURN: f64 = 3.;
fn spots(c: &Pen, rng: &Random) {
    const N: usize = 12;
    let size = 512. / N as f64;
    let grey = ["#bfc0b8", "#b8b9b1", "#c6c6bf", "#bcbbb3"].map(css);
    let brown = ["#bba48f", "#b39c88", "#c0aa96", "#b7a18e"].map(css);
    c.set_fill_style(css("#8a867e"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..N {
        for j in 0..N {
            let tone = (rng.next() * 4.) as usize;
            c.set_fill_style(match (i % 6 == 2, j % 4 == 0) {
                (true, true) => css("#3d3536"),
                (false, false) => grey[tone],
                _ => brown[tone],
            });
            c.fill_rect(i as f64 * size + 0.4, j as f64 * size + 0.4, size - 0.8, size - 0.8);
        }
    }
    // Grain of the granite.
    let grain = ["#6f6a6430", "#f2efe938"].map(css);
    for n in 0..5200 {
        c.set_fill_style(grain[n % 2]);
        c.fill_rect(rng.next() * 512., rng.next() * 512., 1.2, 1.2);
    }
}
/// One bay of Taereung, 4.2 m square: a band of pale stones along two sides
/// and slabs turned by 45° in between.
const TILTED_PITCH: f64 = 4.2;
fn tilted(c: &Pen, rng: &Random) {
    let metre = 512. / TILTED_PITCH;
    let (band, slab) = (0.6 * metre, 0.6 * metre);
    let brown = ["#ab9a8b", "#b2a192", "#a39284", "#b7a799", "#ac9c90"].map(css);
    let pale = ["#cdc8c0", "#c6c0b8", "#d3cec7"].map(css);
    c.set_fill_style(css("#8b7f75"));
    c.fill_rect(0., 0., 512., 512.);
    c.save();
    c.begin_path();
    c.rect(band, band, 512. - band, 512. - band);
    c.clip();
    let mid = (512. + band) / 2.;
    c.translate(mid, mid);
    c.rotate(PI / 4.);
    for i in -5..5 {
        for j in -5..5 {
            c.set_fill_style(brown[(rng.next() * 5.) as usize]);
            c.fill_rect(f64::from(i) * slab + 0.7, f64::from(j) * slab + 0.7, slab - 1.4, slab - 1.4);
        }
    }
    c.restore();
    for i in 0..7 {
        let u = f64::from(i) * band;
        c.set_fill_style(pale[(rng.next() * 3.) as usize]);
        c.fill_rect(u + 0.7, 0.7, band - 1.4, band - 1.4);
        c.set_fill_style(pale[(rng.next() * 3.) as usize]);
        c.fill_rect(0.7, u + 0.7, band - 1.4, band - 1.4);
    }
    // Grain of the granite.
    let grain = ["#6f635a38", "#efe9e240"].map(css);
    for n in 0..5200 {
        c.set_fill_style(grain[n % 2]);
        c.fill_rect(rng.next() * 512., rng.next() * 512., 1.5, 1.5);
    }
}
/// Flamed slabs of 0.4 × 1.2 m in a herringbone laid aslant, all of nearly one
/// shade between fine pale joints (#18528).
fn slate(c: &Pen, rng: &Random) {
    // Turned by 45°, three slabs side by side fill the square repeat exactly.
    let u = 512. / (3. * js::sqrt(2.));
    let tones = ["#6b6c6b", "#666766", "#717170", "#686969", "#6e6e6c", "#636564"].map(css);
    c.set_fill_style(css("#8f8b80"));
    c.fill_rect(0., 0., 512., 512.);
    c.save();
    c.rotate(PI / 4.);
    for i in -5..9_i32 {
        for k in -2..3_i32 {
            // The slab one repeat away along either edge has the same tone.
            let tone = i.rem_euclid(3) as usize;
            c.set_fill_style(tones[tone]);
            c.fill_rect((i + 6 * k) as f64 * u + 0.9, i as f64 * u + 0.9, 3. * u - 1.8, u - 1.8);
            c.set_fill_style(tones[tone + 3]);
            c.fill_rect(i as f64 * u + 0.9, (i - 5 - 6 * k) as f64 * u + 0.9, u - 1.8, 3. * u - 1.8);
        }
    }
    c.restore();
    let grain = ["#3b3e4038", "#9a9c9c38"].map(css);
    for n in 0..5200 {
        c.set_fill_style(grain[n % 2]);
        c.fill_rect(rng.next() * 512., rng.next() * 512., 1.6, 1.6);
    }
}
/// Open metal ceilings, 1.2 m to a repeat: a square grid 0.15 m wide and
/// slats 0.1 m apart.
struct Grid {
    name: &'static str,
    draw: fn(&Pen),
}
static GRID: Grid = Grid { name: "panel-grille", draw: grid };
static LOUVER: Grid = Grid { name: "panel-louver", draw: louver };
static PUNCHED: Grid = Grid { name: "panel-holes", draw: punched };
/// Repeat of the slats and of the punched sheets in metres.
const LOUVER_PITCH: f64 = 1.2;
const PUNCHED_PITCH: f64 = 0.6;
fn grid(c: &Pen) {
    c.set_fill_style(css("#3a3a3a"));
    c.fill_rect(0., 0., 512., 512.);
    c.set_fill_style(css("#f0f0f0"));
    for i in js::upto(0., 8., 1.) {
        c.fill_rect(i * 64., 0., 15., 512.);
        c.fill_rect(0., i * 64., 512., 15.);
    }
}
fn louver(c: &Pen) {
    c.set_fill_style(css("#4a4a4a"));
    c.fill_rect(0., 0., 512., 512.);
    c.set_fill_style(css("#d8d8d8"));
    for i in js::upto(0., 12., 1.) {
        c.fill_rect(i * 512. / 12., 0., 20., 512.);
    }
    c.set_fill_style(css("#f4f4f4"));
    c.fill_rect(0., 0., 512., 14.);
}
fn punched(c: &Pen) {
    // One sheet of 0.6 m with 16 rows of holes and a joint around it.
    c.set_fill_style(css("#e9e4dc"));
    c.fill_rect(0., 0., 512., 512.);
    c.set_fill_style(css("#6b645b"));
    for i in js::range(0., 16.) {
        for j in js::range(0., 16.) {
            c.begin_path();
            c.arc(i * 32. + 16., j * 32. + 16., 6.5, 0., 2. * PI);
            c.fill();
        }
    }
    c.set_fill_style(css("#8a8278"));
    c.fill_rect(0., 0., 512., 3.);
    c.fill_rect(0., 0., 3., 512.);
}
struct Installed<const KIND: u8>;
/// A sheet of 512 px under a sprinkling of grit.
fn sheet(kit: &Surfaces, name: &str, roughness: f64, draw: impl Fn(&Pen, &Random)) {
    let map = canvas_map(512., 512., |c, w, h| {
        let rng = random(552.);
        draw(c, &rng);
        for n in 0..4200 {
            c.set_fill_style(css(if n % 2 == 1 { "#8884" } else { "#5553" }));
            let (x, y) = (rng.next() * w, rng.next() * h);
            c.fill_rect(x, y, 1.6, 1.6);
        }
    });
    kit.set(name, Material { map: Some(Arc::new(map.repeating())), roughness, ..Material::standard() });
}
/// Install the blades side by side on first use.
pub fn louver_material(kit: &Surfaces) {
    kit.memo.peek(|| {
        sheet(kit, LOUVER.name, 0.45, |c, _| (LOUVER.draw)(c));
        Installed::<10>
    });
}
/// Install the open metal ceiling of a station on first use.
pub fn grille_materials(kit: &Surfaces, form: &Form) {
    let long = form.grille_at == Some(Grille::All) && form.girder_wide.is_none();
    if form.holes {
        kit.memo.peek(|| {
            sheet(kit, PUNCHED.name, 0.45, |c, _| (PUNCHED.draw)(c));
            Installed::<12>
        });
    }
    if form.grille.is_some() && long || form.rib_tone.is_some() {
        louver_material(kit);
    }
    if form.grille.is_some() && !long {
        kit.memo.peek(|| {
            sheet(kit, GRID.name, 0.45, |c, _| (GRID.draw)(c));
            Installed::<11>
        });
    }
}
/// Install one of the patterned floors on first use.
pub fn form_materials(kit: &Surfaces, floor: Floor) {
    fn install<const KIND: u8>(kit: &Surfaces, floor: Floor) {
        kit.memo.peek(|| {
            sheet(kit, floor.name(), floor.roughness(), |c, rng| {
                match floor {
                    Floor::Checker => checker(c),
                    Floor::Octagon => octagons(c, rng),
                    Floor::Patch => patches(c, rng),
                    Floor::Rosette => rosettes(c),
                    Floor::Squares => squares(c),
                    Floor::Clay => clay(c, rng),
                    Floor::Spot => spots(c, rng),
                    Floor::Slate => slate(c, rng),
                    Floor::Lattice => lattice(c, rng),
                    Floor::Stepped => stepped(c, rng),
                    Floor::Tilted => tilted(c, rng),
                    Floor::Quarry => quarry(c, rng),
                    Floor::Weave => weave(c),
                    Floor::Setts => setts(c, rng),
                    Floor::Marble | Floor::Folded | Floor::Speckle | Floor::Grid | Floor::Fan => unreachable!("maps of their own"),
                }
            });
            Installed::<KIND>
        });
    }
    match floor {
        Floor::Checker => install::<0>(kit, floor),
        Floor::Fan => super::ring_floor::material(kit),
        Floor::Patch => install::<2>(kit, floor),
        Floor::Clay => install::<3>(kit, floor),
        Floor::Spot => install::<4>(kit, floor),
        Floor::Slate => install::<5>(kit, floor),
        Floor::Lattice => install::<6>(kit, floor),
        Floor::Octagon => install::<7>(kit, floor),
        Floor::Rosette => install::<8>(kit, floor),
        Floor::Squares => install::<9>(kit, floor),
        Floor::Tilted => install::<16>(kit, floor),
        Floor::Stepped => {
            install::<13>(kit, floor);
            install::<14>(kit, Floor::Quarry);
        }
        Floor::Quarry => install::<14>(kit, floor),
        Floor::Weave => install::<15>(kit, floor),
        Floor::Setts => install::<17>(kit, floor),
        Floor::Marble | Floor::Folded | Floor::Speckle | Floor::Grid => {}
    }
}

pub struct Room<'a> {
    pub a: f64,
    pub z: f64,
    pub f: f64,
    pub y: f64,
    pub d: f64,
    pub wall: f64,
    pub far_wall: f64,
    pub gap: f64,
    pub aprons: &'a [Apron],
    pub side: f64,
    /// One platform against its own wall.
    pub single: bool,
    /// An island opposite a platform against its own wall.
    pub mixed: bool,
    /// Running direction of the course.
    pub dir: f64,
    /// One row of columns stands on the centre line of the island.
    pub row: bool,
    pub ceiling: u32,
    /// Middle of every screen door along the platform.
    pub doors: &'a [f64],
    /// Colour of the wall behind each apron, for linings that lean inwards.
    pub walls: [u32; 2],
    /// Lamplight on a ceiling whose colour comes from the station survey.
    pub glow: f64,
    pub lights: Option<Lights>,
    /// Offset of both rows of columns from the middle of an island.
    pub columns: f64,
    /// Foot of the stairs along the platform, their axis and their width.
    pub stairs: [f64; 3],
    pub openings: Option<Openings>,
    /// 천장을 나누어 그릴 때 온 승강장의 두 끝.
    pub whole: Option<[f64; 2]>,
}
/// 등의 줄이 두 끝에서 물러나는 길이. 벽에서는 1 m이고, 천장을 나눈 사이에서는 줄이 그대로 이어진다.
fn lamp_insets(a: f64, z: f64, whole: Option<[f64; 2]>) -> [f64; 2] {
    [a, z].map(|d| if whole.is_some_and(|[from, to]| d > from && d < to) { 0. } else { 1. })
}
/// Holes where flights go on through the slab, instead of the one above the
/// stairs: their reach along the track and the sides of each.
#[derive(Clone)]
pub struct Openings {
    pub well: [f64; 2],
    pub spans: Vec<[f64; 2]>,
}

/// Part of a profile between two offsets, cut on the straight pieces.
fn clip(points: &[ProfilePoint], lo: f64, hi: f64) -> Vec<ProfilePoint> {
    let mut out = vec![];
    for (i, &p) in points.iter().enumerate() {
        if p[0] >= lo && p[0] <= hi {
            out.push(p);
        }
        let Some(q) = points.get(i + 1) else { break };
        let cuts = if q[0] < p[0] { [hi, lo] } else { [lo, hi] };
        for x in cuts.into_iter().filter(|x| (p[0] - x) * (q[0] - x) < 0.) {
            let t = (x - p[0]) / (q[0] - p[0]);
            out.push(P3(x, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t));
        }
    }
    out
}

/// Underside of the ceiling beside the doors, where monitors hang.
pub fn edge_ceiling(form: Option<&Form>, island: bool, f: f64, y: f64) -> f64 {
    let Some((form, ceiling)) = form.and_then(|p| Some((p, p.ceiling?))) else { return y };
    match ceiling {
        Ceiling::Cavern => y,
        Ceiling::Flat => f + form.height,
        _ if form.crown.is_some() || form.bay.is_some() => f + form.height,
        Ceiling::Core => f + CORE_CEILING,
        Ceiling::Cove => f + form.height + 0.35,
        _ if !island => f + form.height + 0.35,
        Ceiling::Scoop => f + form.height + 0.32,
        _ => f + form.height,
    }
}

/// Survey photographs were taken under warm lamps. The scene lights the
/// panel again. On 80 photographs red exceeds blue by 14 at the median, on
/// the scene with a quarter of the tint removed by 32. Take three fifths.
fn lit(c: u32, glow: f64) -> Color {
    let mut c = color(c);
    let grey = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    *c.lerp(rgb(grey, grey, grey), 0.6).multiply_scalar(glow)
}

/// Bright panels look paler than their paint. Beige ones lose most colour
/// in the photographs, the yellow, green and blue ones very little.
fn lamplit(hex: u32, glow: f64) -> Color {
    let mut c = color(hex);
    if glow == 1. {
        return c;
    }
    let [r, g, b] = [hex >> 16, hex >> 8 & 255, hex & 255].map(f64::from);
    let grey = c.r * 0.3 + c.g * 0.59 + c.b * 0.11;
    let beige = r >= g && g > b && (r - b) / r < 0.4;
    *c.lerp(rgb(grey, grey, grey), if beige { 0.45 } else { 0.12 }).multiply_scalar(glow)
}

const COOL: u32 = 0xe8f0ff;
/// Height at which a bored wall starts to lean in.
const SPRING: f64 = 2.1;
/// Length of the spans along a leaning wall and the band on it.
pub const LEAN_STEP: f64 = 1.05;
/// The leaning wall of a side platform.
#[derive(Clone, Copy)]
pub struct Leaning {
    spring: f64,
    reach: f64,
    rise: f64,
}
/// `depth` is the width of the platform and `top` the height of the slab.
pub fn wall_lean(form: &Form, depth: f64, top: f64) -> Option<Leaning> {
    let spring = form.leans?;
    let (reach, head) = match form.crown {
        Some(crown) => ((depth - 0.05) / 2., js::min(form.height + crown, top - 0.12)),
        None => (1.2, form.height),
    };
    Some(Leaning { spring, reach, rise: head - spring })
}
impl Leaning {
    /// How far the wall stands into the room at this height above the floor.
    pub fn at(&self, h: f64) -> f64 {
        if h <= self.spring {
            return 0.;
        }
        let u = js::min(1., (h - self.spring) / self.rise);
        self.reach * (1. - js::sqrt(1. - u * u))
    }
}
/// Plate bent to a leaning wall. It is one unit wide and high like the flat
/// one, with its depth in metres. Plates of the same bend share one shape.
pub fn bent_plate(lean: Leaning, at: f64, height: f64) -> Arc<Geometry> {
    const STEPS: usize = 10;
    static BENT: LazyLock<Mutex<HashMap<[i64; STEPS + 1], Arc<Geometry>>>> = LazyLock::new(Default::default);
    let depths: [f64; STEPS + 1] = std::array::from_fn(|i| lean.at(at + height * (0.5 - i as f64 / STEPS as f64)));
    let key = depths.map(|v| (v * 1000.).round() as i64);
    let shape = || {
        let mut plate = PlaneGeometry(&[1., 1., 1., STEPS as f64]);
        for (i, v) in plate.vertices.iter_mut().enumerate() {
            v.set_p(v3(v.p().x, v.p().y, depths[i >> 1]));
        }
        Arc::new(plate.compute_vertex_normals().bound())
    };
    BENT.lock().unwrap().entry(key).or_insert_with(shape).clone()
}
/// Unlit, so the frame of a lamp never darkens the floor beneath it.
const CASING: u32 = 0x6e6f6d;
/// Barrel vault between a flat soffit over the doors and the wall that has
/// stepped forward. A half-moon closes it where the flat ceiling begins.
#[allow(clippy::too_many_arguments)]
fn crested(b: &Batch, form: &Form, r: &Room, rise: f64, depth: f64, [a, z]: [f64; 2], edge: f64, s: f64) {
    const JOINT: u32 = 0x6f6c66;
    let h = r.f + form.height;
    let near = edge - s * 1.35;
    let far = edge - s * depth;
    let mid = (near + far) / 2.;
    let half = js::abs(near - far) / 2.;
    let panel = if form.panel.is_none() && r.glow != 1. { lit(r.ceiling, r.glow) } else { lamplit(form.panel.unwrap_or(r.ceiling), form.glow) };
    let at = |i: f64, low: f64| {
        let t = PI * i / 12.;
        P3(mid + s * js::cos(t) * (half - low), h + rise * js::sin(t) - low, 0.78 + 0.24 * js::sin(t))
    };
    let arch: Vec<_> = js::range(0., 13.).map(|i| at(i, 0.)).collect();
    b.sweep(Mat::BASE, a, z, &[P3(edge - s * 0.05, r.y + 0.2, 0.7), P3(edge - s * 0.05, h, 0.9), P3(near, h, 1.)], panel, 1., 4.2);
    b.sweep(Mat::BASE, a, z, &arch, panel, 1., 4.2);
    let low: Vec<_> = js::range(0., 13.).map(|i| at(i, 0.006)).collect();
    for d in js::upto(a + 1.4, z, 1.4) {
        b.sweep(Mat::BASE, d - 0.012, d + 0.012, &low, JOINT, 1., 3.2);
    }
    for i in [2., 4., 8., 10.] {
        let ([x, y, ..], [u, v, ..]) = (at(i, 0.008), at(i + 0.1, 0.008));
        b.sweep(Mat::BASE, a, z, &[P(x, y), P(u, v)], JOINT, 1., 8.);
    }
    // The half-moon, in upright panels.
    let end = if s > 0. { a } else { z };
    let mut tone = panel;
    tone.multiply_scalar(0.95);
    for i in js::range(0., 6.) {
        let ([x0, y0, ..], [x1, y1, ..]) = (at(i, 0.), at(i + 1., 0.));
        let ([x2, y2, ..], [x3, y3, ..]) = (at(11. - i, 0.), at(12. - i, 0.));
        b.quad(Mat::BASE, b.coord(end, x0, h), b.coord(end, x0, y0), b.coord(end, x1, y1), b.coord(end, x1, h), tone, 1.);
        b.quad(Mat::BASE, b.coord(end, x2, h), b.coord(end, x2, y2), b.coord(end, x3, y3), b.coord(end, x3, h), tone, 1.);
    }
    // One unbroken pair of tubes along the crown and oval lights at the doors.
    let top = h + rise;
    let case = [P(mid - 0.17, top - 0.03), P(mid - 0.17, top - 0.08), P(mid + 0.17, top - 0.08), P(mid + 0.17, top - 0.03)];
    b.sweep(Mat::STEEL, a, z, &case, 0xc3c4c2, 1., 4.2);
    for o in [-0.08, 0.08] {
        b.sweep(Mat::LAMP, a, z, &[P(mid + o - 0.045, top - 0.084), P(mid + o + 0.045, top - 0.084)], COOL, 1., 4.2);
    }
    for d in js::upto(r.d - js::floor((r.d - a - 1.) / 2.8) * 2.8, z - 1., 2.8) {
        b.pole(Mat::LAMP, d, edge - s * 0.8, h - 0.008, 0.13, 0.03, CASING);
        b.pole(Mat::LAMP, d, edge - s * 0.8, h - 0.022, 0.11, 0.025, 0xf2f4f4);
    }
}
/// Where the tiles end under a curve with a metal trim, above the platform.
pub fn tile_head(form: &Form) -> Option<f64> {
    (form.ceiling == Some(Ceiling::Cove) && form.holes && form.rib_tone.is_some() && form.lean.is_none()).then_some(form.cove_from)
}
/// Draws the ceiling and its lights. The caller keeps the slab above.
pub fn form_ceiling(b: &Batch, form: &Form, r: &Room) {
    // The block along the island carries its own lining.
    let Some(ceiling) = form.ceiling.filter(|kind| *kind != Ceiling::Core) else { return };
    if let (Some(rise), Some([from, depth])) = (form.crest, form.jut)
        && r.side < 0.
    {
        let flat = Form { crest: None, ..*form };
        for apron in r.aprons {
            let s = if (apron.left + apron.right) / 2. < r.gap / 2. { 1. } else { -1. };
            let step = r.d + s * from;
            let ([a, z], narrow, edge) = if s > 0. { ([r.a, step], [step, r.z], apron.right) } else { ([step, r.z], [r.a, step], apron.left) };
            form_ceiling(b, &flat, &Room { a, z, aprons: std::slice::from_ref(apron), openings: r.openings.clone(), ..*r });
            crested(b, form, r, rise, depth, narrow, edge, s);
        }
        return;
    }
    if let (Some(level), Some(crown)) = (form.level, form.crown)
        && r.side < 0.
    {
        let vault = Form { level: None, ..*form };
        let flat = Form { capped: true, ..vault };
        let [from, to] = [js::max(r.a, r.d - level), js::min(r.z, r.d + level)];
        for (part, a, z) in [(&vault, r.a, from), (&flat, from, to), (&vault, to, r.z)] {
            if z - a > 0.5 {
                form_ceiling(b, part, &Room { a, z, openings: r.openings.clone(), ..*r });
            }
        }
        let mut color = lamplit(form.panel.unwrap_or(r.ceiling), form.glow);
        color.multiply_scalar(1.05);
        for apron in r.aprons {
            let s = if (apron.left + apron.right) / 2. < if r.single { 0. } else { r.gap / 2. } { 1. } else { -1. };
            let (edge, back) = if s > 0. { (apron.right, apron.left) } else { (apron.left, apron.right) };
            let barrel = Barrel::new(form, crown, form.leans.unwrap_or(SPRING), [r.f, r.y], [back, edge], s);
            for (d, way) in [(from, -1.), (to, 1.)] {
                barrel.close(b, d, way, edge, r.f + form.height, color);
            }
        }
        return;
    }
    let &Room { a, z, f, y, .. } = r;
    let aisle = form.height;
    if let Some(cove) = form.cove {
        for p in r.aprons {
            let mid = (p.left + p.right) / 2.;
            let centre = if r.mixed { p.fence == 0. } else { r.side > 0. && !r.single };
            let s = if mid < if r.single { 0. } else { r.gap / 2. } { 1. } else { -1. };
            let (top, reach) = match (ceiling, form.crown.filter(|_| !centre && !form.capped)) {
                (Ceiling::Cavern, _) => (f + 3.95, 0.46),
                (_, Some(crown)) => (f + Barrel::foot(form, crown, form.leans.unwrap_or(SPRING), y - f), Barrel::REACH),
                _ => (edge_ceiling(Some(form), centre, f, y), 0.46),
            };
            for (o, edge) in [(-1., p.left), (1., p.right)] {
                if centre || o == s {
                    door_cove(b, [a, z], edge, o, f, top, reach, cove);
                }
            }
        }
    }
    // Shade of the ceiling against that of the floor below it, by line, in the scene and in
    // photographs of the same stations: Line 2 0.95 and 0.79 (20 stations), Line 3 0.84 and
    // 0.76 (34), Line 5 0.88 and 0.69 (15), Line 4 0.79 and 0.77 (36). Line 6 is lit as Line 5.
    let share = |own: f64| match b.course.line.code.get(..2) {
        _ if WEB_LOOK => ceiling_glow(own),
        Some("K2") => 0.7,
        Some("K3") => 0.85,
        Some("K5" | "K6") => 0.7,
        _ => ceiling_glow(own),
    };
    let bright = |c: u32| *lamplit(c, form.glow).multiply_scalar(ceiling_glow(form.glow) / form.glow);
    let panel = match form.panel {
        _ if form.bright.is_some() => {
            // Only the warm ground light reaches a face that looks down.
            // Photographs of the bright ceilings are lighter and close to
            // neutral. The narrow side platforms need more of it than the islands.
            let bounce = share(form.bright.unwrap()) * if r.side < 0. { 1.2 } else { 1. };
            *color(form.panel.unwrap_or(r.ceiling)).multiply(rgb(bounce, bounce * 1.03, bounce * 1.14))
        }
        None if r.glow != 1. => lit(r.ceiling, share(r.glow)),
        panel => bright(panel.unwrap_or(r.ceiling)),
    };
    let inner = form.inner.map_or(panel, bright);
    let [near, far] = lamp_insets(a, z, r.whole);
    let lamps = |step: f64, lamp: &dyn Fn(f64)| {
        for d in js::upto(r.d - js::floor((r.d - a - near) / step) * step, z - far, step) {
            lamp(d);
        }
    };
    // Leave the well open where the stairs climb through the ceiling.
    let [foot, sx, width] = r.stairs;
    let (top, mut holes) = match &r.openings {
        Some(open) => (open.well, open.spans.clone()),
        None => ([foot - 0.3, foot + 9.4], vec![[sx - width / 2. - 0.1, sx + width / 2. + 0.1]]),
    };
    let well = [top[0] - form.barrel.unwrap_or(0.), top[1]];
    holes.sort_by(|p, q| p[0].total_cmp(&q[0]));
    let over = |u: f64, v: f64| holes.iter().any(|&[l, h]| v > l && u < h);
    let in_well = |d: f64, x: f64, m: f64| d > well[0] - m && d < well[1] + m && over(x - 0.2, x + 0.2);
    let lay_by = |points: &[ProfilePoint], color: Color, key: Mat, step: f64| {
        let span = |u: f64, v: f64, p: &[ProfilePoint]| {
            if p.len() < 2 {
                return;
            }
            if key == CEILING_BOARD || key == CEILING_BOSS || key == CEILING_CUSHION {
                let pitch = match key {
                    CEILING_BOSS => BOSS_PITCH,
                    CEILING_CUSHION => CUSHION_PITCH,
                    _ => CEILING_PITCH,
                };
                b.sweep_with(key, u, v, p, color, pitch, 4.2, from_station(r.d, pitch));
            } else {
                let pitch = match key {
                    Mat::BASE | Mat::PAINT | Mat::STEEL | Mat::STRIP => 1.,
                    _ if key == mat(PUNCHED.name) => PUNCHED_PITCH,
                    _ if key == mat(LOUVER.name) => LOUVER_PITCH,
                    _ => CEILING_PITCH,
                };
                b.sweep(key, u, v, p, color, pitch, step);
            }
        };
        if !over(js::min_of(points.iter().map(|p| p[0])), js::max_of(points.iter().map(|p| p[0]))) {
            return span(a, z, points);
        }
        // The room may be one part of a platform whose well lies in another.
        let [u, v] = if WEB_LOOK { well } else { well.map(|d| js::max(a, js::min(z, d))) };
        let part = |from: f64, to: f64, p: &[ProfilePoint]| {
            if WEB_LOOK || to - from > 0.001 {
                span(from, to, p);
            }
        };
        part(a, u, points);
        part(v, z, points);
        let mut from = -99.;
        for &[l, h] in &holes {
            if l > from {
                part(u, v, &clip(points, from, l));
            }
            from = js::max(from, h);
        }
        part(u, v, &clip(points, from, 99.));
    };
    let lay = |points: &[ProfilePoint], color: Color, key: Mat| lay_by(points, color, key, 4.2);
    // Suspended panels of 0.6 x 1.2 m where the map carries the joints.
    let skin = if form.sheet { CEILING } else { Mat::BASE };
    let plane = |points: &[ProfilePoint], color: Color| lay(points, color, skin);
    let plain = |points: &[ProfilePoint], tone: u32| lay(points, color(tone), Mat::BASE);
    let stripes = |points: &[ProfilePoint], first: f64, step: f64, half: f64, tone: u32| {
        // One joint across the panels at every bay, a hand's breadth of shadow.
        let joint: Vec<_> = points.iter().map(|p| P(p[0], p[1] - 0.006)).collect();
        for d in js::upto(a + first, z, step) {
            if points.iter().any(|p| in_well(d, p[0], 0.)) {
                continue;
            }
            let strip = |line: &[ProfilePoint]| {
                if line.len() > 1 {
                    b.sweep(Mat::BASE, d - half, d + half, line, tone, 1., 3.2);
                }
            };
            let [low, high] = [js::min_of(points.iter().map(|p| p[0])), js::max_of(points.iter().map(|p| p[0]))];
            if d < well[0] - half || d > well[1] + half || !over(low, high) {
                strip(&joint);
                continue;
            }
            // Both ends lie beside the well: it would hang across the stairs.
            let mut from = -99.;
            for &[l, h] in &holes {
                if l > from {
                    strip(&clip(&joint, from, l));
                }
                from = js::max(from, h);
            }
            strip(&clip(&joint, from, 99.));
        }
    };
    let hoops = |points: &[ProfilePoint], step: f64, tone: u32| stripes(points, step, step, 0.012, tone);
    let joints = |points: &[ProfilePoint], step: f64| hoops(points, step, 0x6f6c66);
    // A joint along the platform, broken by the well.
    let along = |x: f64, joint: &[ProfilePoint]| {
        let line = |from: f64, to: f64| b.sweep(Mat::BASE, from, to, joint, 0x6f6c66, 1., 30.);
        if in_well((well[0] + well[1]) / 2., x, 0.) {
            line(a, well[0]);
            line(well[1], z);
        } else {
            line(a, z);
        }
    };
    let seams = |points: &[ProfilePoint], step: f64| {
        if !form.sheet {
            joints(points, step);
        }
    };
    // In the bored halls the wall itself leans in, from above the name boards,
    // and its joints run on into the curve.
    let spring = form.leans.unwrap_or(SPRING);
    let bore = |back: f64, s: f64, turn: f64, arc: &dyn Fn(f64, f64) -> ProfilePoint| {
        let tone = r.walls[(back >= r.gap / 2.) as usize];
        let face = back + s * 0.011;
        let low = [P3(face, f + 0.1, 0.75), P3(face, f + 0.25, 1.07), P3(face, f + js::min(1.55, spring * 0.74), 1.31), P3(face, f + spring, 1.25)];
        // Short spans keep the band in front of a leaning wall on a curve.
        let (n, low_step, step) = if form.leans.is_some() { (8., LEAN_STEP, LEAN_STEP) } else { (4., 3.2, 4.2) };
        let lining: Vec<_> = js::range_to(0., n)
            .map(|i| {
                let [x, h, k] = arc(turn * i / n, 1.25 - 0.16 * i / n);
                P3(x + s * 0.011, h, k)
            })
            .collect();
        if form.tiled {
            return lay(&lining, panel, Mat::PAINT);
        }
        b.sweep(Mat::PAINT, a, z, &low, tone, 1., low_step);
        lay_by(&lining, color(tone), Mat::PAINT, step);
        let seam: Vec<_> = low[1..].iter().chain(&lining[1..]).map(|p| P(p[0] + s * 0.005, p[1])).collect();
        for d in js::upto(r.d - js::floor((r.d - a - 0.3) / 1.4) * 1.4 + 0.7, z, 1.4) {
            let cut = in_well(d, back, 0.) && over(back - 1., back + 1.);
            b.sweep(Mat::PAINT, d - 0.006, d + 0.006, if cut { &seam[..3] } else { &seam }, if form.squares { 0x55514a } else { 0x6d6b67 }, 1., 3.2);
        }
        // The large sheets of Sanseong meet along the platform as well (#28500, #24694).
        if form.squares {
            let end = lining[lining.len() - 1];
            for [x, h] in [[face, f + spring * 0.52], [face, f + spring], [end[0], end[1]]] {
                along(x, &[P(x + s * 0.006, h - 0.007), P(x + s * 0.006, h + 0.007)]);
            }
        }
    };
    if ceiling == Ceiling::Cavern {
        let mid = r.gap / 2.;
        let half = (r.far_wall - r.wall) / 2.;
        let rise = y + 0.1 - f - spring;
        let turn = js::asin(0.95 / rise);
        let at = |t: f64, k: f64| P3(mid - half * js::cos(t), f + spring + rise * js::sin(t), k);
        bore(r.wall, 1., turn, &at);
        bore(r.far_wall, -1., turn, &|t, k| at(PI - t, k));
        let arch: Vec<_> = (0..=16)
            .map(|i| {
                let t = turn + (PI - 2. * turn) * i as f64 / 16.;
                at(t, 0.72 + 0.3 * js::sin(t))
            })
            .collect();
        lay(&arch, panel, Mat::BASE);
        joints(&arch, 5.6);
        // Bent tube masts stand on a kerb between the tracks and reach over both.
        let kerb = [P(mid - 0.3, -0.4), P(mid - 0.3, 0.12), P(mid + 0.3, 0.12), P(mid + 0.3, -0.4)];
        b.sweep(Mat::CEMENT, a, z, &kerb, 0x8f8f8b, 2., 3.2);
        lamps(5.6, &|d| {
            b.pole(Mat::STEEL, d, mid, 2.36, 0.075, 4.5, 0x7c7f80);
            b.pole(Mat::STEEL, d, mid, 0.16, 0.16, 0.08, 0x6d7071);
            for o in [-1., 1.] {
                let p = |t: f64| b.coord(d, mid + o * 0.62 * (1. - js::cos(t)), 4.6 + 0.62 * js::sin(t));
                for i in [0., 1., 2.] {
                    b.rod(Mat::STEEL, p(PI / 6. * i), p(PI / 6. * (i + 1.)), 0.055, 0x7c7f80, 0.);
                }
                b.rod(Mat::STEEL, b.coord(d, mid + o * 0.62, 5.22), b.coord(d, mid + o * (mid - 0.1), 5.22), 0.055, 0x7c7f80, 0.);
            }
        });
        let lean = |h: f64| {
            let t = js::min(1., js::max(0., (h - f - spring) / rise));
            half * (1. - js::sqrt(1. - t * t))
        };
        super::k6_centre::ledges(b, r, &lean, &in_well);
        // Twin lamps follow both platform edges.
        for &Apron { left, right, .. } in r.aprons {
            let edge = if (left + right) / 2. < mid { right - 0.55 } else { left + 0.55 };
            lamps(2.8, &|d| {
                b.box_(Mat::STEEL, d, edge, f + 4.02, 0.34, 0.1, 2.7, 0x8a8d8e);
                b.box_(Mat::LAMP, d, edge, f + 3.955, 0.27, 0.03, 2.6, COOL);
            });
        }
        return;
    }
    // The grids lie just under the panels and stop at the stair well.
    let grille = |[d0, d1]: [f64; 2], [x0, x1]: [f64; 2], h: f64, tone: u32| {
        let (p, q) = (js::min(x0, x1), js::max(x0, x1));
        let grid = if form.grille_at == Some(Grille::All) && form.girder_wide.is_none() { &LOUVER } else { &GRID };
        let span = |u: f64, v: f64| {
            if v - u > 0.6 {
                b.sweep(mat(grid.name), u, v, &[P(p, h), P(q, h)], tone, 1.2, 4.2);
            }
        };
        if over(p, q) {
            span(d0, js::min(d1, well[0]));
            span(js::max(d0, well[1]), d1);
        } else {
            span(d0, d1);
        }
    };
    for &Apron { left, right, fence } in r.aprons {
        let mid = (left + right) / 2.;
        let w = right - left;
        let centre = if r.mixed { fence == 0. } else { r.side > 0. && !r.single };
        // The nearer end of a side platform faces its own track.
        let s = if mid < if r.single { 0. } else { r.gap / 2. } { 1. } else { -1. };
        let (edge, back) = if s > 0. { (right, left) } else { (left, right) };
        let slats = |x: f64, h: f64| {
            // Two slim tubes side by side in a bright reflector on Lines 7 and 8
            // (41204, 18789, 18529, 838).
            if form.eave && !WEB_LOOK {
                b.sweep(Mat::LAMP, a, z, &[P(x - 0.17, h - 0.005), P(x - 0.1, h + 0.075), P(x + 0.1, h + 0.075), P(x + 0.17, h - 0.005)], 0x8d9294, 1., 3.2);
                for o in [-0.07, 0.07] {
                    lamps(2.8, &|d| b.box_(Mat::LAMP, d, x + o, h + 0.015, 0.055, 0.045, 2.6, COOL));
                }
                return;
            }
            b.sweep(Mat::LAMP, a, z, &[P(x - 0.16, h), P(x - 0.16, h + 0.09), P(x + 0.16, h + 0.09), P(x + 0.16, h)], 0x4c4d4d, 1., 3.2);
            lamps(2.8, &|d| b.box_(Mat::LAMP, d, x, h + 0.01, 0.21, 0.045, 2.66, COOL));
        };
        if let Some(coping) = form.coping {
            let sides = [(-1., left), (1., right)];
            for (o, e) in sides.into_iter().filter(|&(o, _)| centre || o == s) {
                let mut p = [P3(e - o * 0.06, f + aisle - 0.34, 0.9), P3(e - o * 0.42, f + aisle - 0.006, 1.05)];
                if o > 0. {
                    p.reverse();
                }
                b.sweep(if WEB_LOOK { Mat::PAINT } else { Mat::DOOR_HEAD }, a, z, &p, coping, 1., 3.2);
            }
        }
        if ceiling == Ceiling::Flat {
            let h = f + aisle;
            let rim = if form.eave { 1.02 } else { 0.05 };
            let mut p = [P(left + rim, h), P(right - rim, h)];
            if !centre {
                p[(s < 0.) as usize][0] = back;
            }
            // A coffer raises the panels over one half of a broad platform.
            let step = edge - s * w * 0.46;
            let coffer = if centre { Coffer::None } else { form.coffer };
            let bay = form.well.filter(|_| !centre);
            let lift = |x: f64| {
                let raised = match (bay, coffer) {
                    (Some([near, far]), _) => (edge - x) * s > near + 0.35 && (edge - x) * s < far - 0.35,
                    (None, Coffer::None) => false,
                    (None, side) => (x - step) * s * if side == Coffer::Doors { -1. } else { 1. } < 0.,
                };
                if raised { 0.42 } else { 0. }
            };
            if let Some(fins) = form.fins.filter(|_| !centre) {
                // The blades reach from the wall to a bright channel along the doors.
                let u = edge - s * 1.25;
                let (lo, hi) = (js::min(back, u), js::max(back, u));
                let deep = 0.26;
                let tone = color(fins);
                let dim = tint(fins, 0.7);
                lay(&[P(lo, h + deep), P(hi, h + deep)], tint(fins, 0.35), Mat::BASE);
                plane(&[P(u, h + deep), P(u, h + 0.02), P(edge - s * 0.05, h + 0.02)], panel);
                lamps(0.35, &|d| {
                    let mut free = vec![[lo, hi]];
                    if d > well[0] - 0.1 && d < well[1] + 0.1 {
                        for &[p, t] in &holes {
                            free = free.into_iter().flat_map(|[l, q]| [[l, js::min(q, p)], [js::max(l, t), q]]).filter(|[l, q]| q - l > 0.1).collect();
                        }
                    }
                    for [l, q] in free {
                        b.sweep(Mat::BASE, d - 0.03, d + 0.03, &[P(l, h), P(q, h)], tone, 1., 3.2);
                        for o in [-0.03, 0.03] {
                            let at = |x: f64, y: f64| b.coord(d + o, x, y);
                            b.quad(Mat::BASE, at(l, h), at(q, h), at(q, h + deep), at(l, h + deep), dim, 1.);
                        }
                    }
                });
                slats(edge - s * 0.95, h - 0.02);
                let x = back + s * 1.95;
                lamps(2.8, &|o| {
                    let d = o + 0.175;
                    if !in_well(d, x, 1.3) {
                        b.box_(Mat::STEEL, d, x, h + 0.06, 2.5, 0.06, 0.16, CASING);
                        b.box_(Mat::LAMP, d, x, h + 0.016, 2.4, 0.03, 0.12, COOL);
                    }
                });
                continue;
            }
            // Strips of an arched ceiling over the walkway.
            let flank = if r.row && form.spine.is_some() { 1.5 } else { 1. };
            let vault = form.arc.map(|_| match centre {
                true => vec![[left + 0.95, mid - flank], [mid + flank, right - 0.95]],
                false => vec![[back + s * w * 0.24, edge - s * 0.95]],
            });
            let slatted = form.baffle == Some(if mid < r.gap / 2. { r.dir } else { -r.dir });
            // At Misa the middle of the ceiling rises between two curved lips. Only the
            // one on the wall side is lit.
            let tray = (form.tray && !centre).then_some([back + s * 2.25, edge - s * 1.75]);
            if slatted {
                // Bright slats hang below a black void with the services in it.
                let (l, q) = (p[0][0], p[1][0]);
                let top = js::min(h + 0.3, y + 0.03);
                plain(&[P(l, top), P(q, top)], 0x17181a);
                for x in js::upto(l + 0.12, q - 0.05, 0.24) {
                    let slat = [P3(x - 0.035, h + 0.1, 0.6), P(x - 0.035, h), P(x + 0.035, h), P3(x + 0.035, h + 0.1, 0.6)];
                    plain(&slat, 0xc9cccd);
                }
            } else if let Some([b0, b1]) = bay {
                // The bay runs over the broad part and breaks off at the stairs.
                let (u, v) = (edge - s * b0, edge - s * b1);
                let turn = match form.jut {
                    Some(jut) => r.d + s * jut[0] - s * 1.2,
                    None if s > 0. => z,
                    None => a,
                };
                // 방이 승강장의 한 부분이면 그 사이의 끝에서는 띠를 물리지 않는다.
                let [first, last] = [if js::abs(a - r.d) < 6. { a } else { a + 3. }, if js::abs(z - r.d) < 6. { z } else { z - 3. }];
                let [from, to] = if s > 0. { [first, js::min(turn, z)] } else { [js::max(turn, a), last] };
                let near = edge - s * rim;
                let deep = h + lift((u + v) / 2.);
                let sort = |mut p: [ProfilePoint; 2]| {
                    if p[0][0] > p[1][0] {
                        p.reverse();
                    }
                    p
                };
                for q in [[P(back, h), P(v, h)], [P(u, h), P(near, h)]].map(sort) {
                    plane(&q, panel);
                    seams(&q, 2.4);
                }
                let cap = sort([P(v, h), P(u, h)]);
                let top = sort([P3(v + s * 0.35, deep, 0.8), P3(u - s * 0.35, deep, 0.8)]);
                let (lo, hi) = (cap[0][0], cap[1][0]);
                for (p, q) in [(a, from), (to, z)] {
                    b.sweep(Mat::BASE, p, q, &cap, panel, 1., 4.2);
                }
                let blocked = over(lo, hi);
                let joint = top.map(|[x, y, k, ..]| P3(x, y - 0.006, k));
                for [p, q] in if blocked { vec![[from, well[0] - 0.2], [well[1] + 0.2, to]] } else { vec![[from, to]] } {
                    if q - p < 2. {
                        // 띠를 낼 자리가 없는 짧은 토막은 평평하게 막는다.
                        if q > p {
                            b.sweep(Mat::BASE, p, q, &cap, panel, 1., 4.2);
                        }
                        continue;
                    }
                    b.sweep(Mat::BASE, p + 0.35, q - 0.35, &top, panel, 1., 4.2);
                    for d in js::upto(p + 2.4, q - 1., 2.4) {
                        b.sweep(Mat::BASE, d - 0.012, d + 0.012, &joint, 0x6f6c66, 1., 3.2);
                    }
                    for (x, o) in [(lo, 1.), (hi, -1.)] {
                        let rise = [b.coord(q - 0.35, x + o * 0.35, deep), b.coord(p + 0.35, x + o * 0.35, deep)];
                        b.quad(Mat::BASE, b.coord(p, x, h), b.coord(q, x, h), rise[0], rise[1], inner, 1.);
                    }
                    for (d, o) in [(p, 1.), (q, -1.)] {
                        let rise = [b.coord(d + o * 0.35, hi - 0.35, deep), b.coord(d + o * 0.35, lo + 0.35, deep)];
                        b.quad(Mat::BASE, b.coord(d, lo, h), b.coord(d, hi, h), rise[0], rise[1], inner, 1.);
                    }
                }
                // Level panels close the gap beside the stairs.
                if blocked {
                    let mut x = lo;
                    for &[l, q] in holes.iter().chain([&[hi, hi]]) {
                        if js::min(l, hi) > x + 0.02 {
                            b.sweep(Mat::BASE, well[0] - 0.2, well[1] + 0.2, &[P(x, h), P(js::min(l, hi), h)], panel, 1., 4.2);
                        }
                        x = js::max(x, q);
                    }
                }
            } else if coffer != Coffer::None {
                let doors = coffer == Coffer::Doors;
                let raised = h + 0.42;
                let (front, rear) = if doors { (raised, h) } else { (h, raised) };
                let low = [P(step, front), P(edge - s * 0.05, front)];
                let high = [P(back, rear), P(step, rear)];
                for mut q in [low, high] {
                    if q[0][0] > q[1][0] {
                        q.reverse();
                    }
                    plane(&q, panel);
                    seams(&q, 1.4);
                }
                let riser = match (doors, s < 0.) {
                    (true, true) => [P3(step, raised, 0.5), P3(step, h, 0.62)],
                    (true, false) => [P3(step, h, 0.62), P3(step, raised, 0.5)],
                    (false, _) => [P3(step, h, 0.42), P3(step, raised, 0.3)],
                };
                b.sweep(Mat::BASE, a, z, &riser, panel, 1., 4.2);
            } else if let Some([t, q]) = tray {
                let (rise, run) = (0.42, 0.34);
                plane(&[P(back, h), P(t, h)], panel);
                plane(&[P(q, h), P(edge - s * 0.05, h)], panel);
                plane(&[P(t + s * run, h + rise), P(q - s * run, h + rise)], panel);
                for (x, o) in [(t, s), (q, -s)] {
                    let lip = [0., 1., 2., 3., 4., 5.].map(|i| {
                        let u = PI / 2. * i / 5.;
                        P3(x + o * run * (1. - js::cos(u)), h + rise * js::sin(u), 0.95 - 0.35 * js::sin(u))
                    });
                    if o == s {
                        b.sweep(Mat::STRIP, a, z, &lip, 0xe6e9ee, 1., 4.2);
                    } else {
                        plane(&lip, panel);
                    }
                }
            } else if let Some(vault) = &vault {
                let rise = js::min(form.arc.unwrap_or(0.), y - h - 0.16);
                let key = if form.boards { CEILING_BOARD } else { skin };
                let slot = if form.arc_gap.is_none() { 0. } else { 0.2 };
                let strip = |u: f64, v: f64, y0: f64, tone: Color, key: Mat| lay(&[P(js::min(u, v), y0), P(js::max(u, v), y0)], tone, key);
                if centre {
                    strip(mid - flank, mid + flank, h, panel, key);
                } else {
                    strip(back, vault[0][0], h, panel, key);
                }
                for o in if centre { vec![-1., 1.] } else { vec![s] } {
                    let e = if o < 0. { left } else { right };
                    strip(e - o * 0.95, e - o * 0.05, h, panel, key);
                }
                for &[u, v] in vault {
                    let (l, q) = (js::min(u, v), js::max(u, v));
                    let axis = (l + q) / 2.;
                    let half = (q - l) / 2.;
                    // A low lip closes each strip. At Hangnyeoul a dark slot follows it.
                    for (x, o) in [(l, 1.), (q, -1.)] {
                        let lip = if o > 0. { [P(x, h), P(x, h + 0.09)] } else { [P(x, h + 0.09), P(x, h)] };
                        lay(&lip, panel, Mat::BASE);
                        if let Some(gap) = form.arc_gap {
                            strip(x, x + o * slot, h + 0.09, color(gap), Mat::BASE);
                        }
                        if form.arc_rims && centre && js::abs(x - mid) < js::abs(axis - mid) {
                            // Slanted shades over the columns, one unbroken row at the doors.
                            let shade = |mut p: Vec<ProfilePoint>| {
                                if o <= 0. {
                                    p.reverse();
                                }
                                p
                            };
                            let hood = shade(vec![P3(x + o * 0.01, h - 0.05, 0.8), P3(x + o * 0.05, h + 0.1, 0.9), P3(x + o * 0.33, h + 0.15, 1.)]);
                            let light = shade(vec![P(x + o * 0.05, h - 0.012), P(x + o * 0.27, h + 0.1)]);
                            lamps(1.75, &|d| {
                                if !in_well(d, x + o * 0.14, 0.7) {
                                    b.sweep(Mat::STEEL, d - 0.68, d + 0.68, &hood, 0xb9bab6, 1., 3.2);
                                    b.sweep(Mat::LAMP, d - 0.62, d + 0.62, &light, COOL, 1., 3.2);
                                }
                            });
                        } else if form.arc_rims {
                            lamps(2.8, &|d| {
                                if !in_well(d, x + o * 0.1, 0.7) {
                                    b.box_(Mat::LAMP, d, x + o * 0.1, h + 0.06, 0.16, 0.05, 2.66, COOL);
                                }
                            });
                        }
                    }
                    let bow: Vec<_> = (0..=12)
                        .map(|i| {
                            let t = f64::from(i) / 6. - 1.;
                            P3(axis + t * (half - slot), h + 0.09 + rise * (1. - t * t), 1. - 0.16 * t * t)
                        })
                        .collect();
                    lay(&bow, panel, key);
                    if !form.boards {
                        seams(&bow, 2.4);
                    }
                    if !form.arc_rims {
                        lamps(2.8, &|d| {
                            if !in_well(d, axis, 0.7) {
                                b.box_(Mat::STEEL, d, axis, h + rise + 0.05, 0.34, 0.08, 1.34, 0xc3c4c2);
                                b.box_(Mat::LAMP, d, axis, h + rise + 0.005, 0.26, 0.03, 1.24, COOL);
                            }
                        });
                    }
                }
            } else if form.holes && !form.boards && !form.bosses {
                lay(&p, panel, mat(PUNCHED.name));
                if let Some(rung) = form.rung {
                    for d in js::upto(r.d - js::floor((r.d - a - 3.) / 5.6) * 5.6, z - 3., 5.6) {
                        if !in_well(d, (p[0][0] + p[1][0]) / 2., 1.) {
                            b.sweep(Mat::BASE, d - 0.17, d + 0.17, &[P(p[0][0], h - 0.005), P(p[1][0], h - 0.005)], rung, 1., 3.2);
                        }
                    }
                }
            } else if form.cushions && !WEB_LOOK {
                lay(&p, panel, CEILING_CUSHION);
            } else if form.boards || form.bosses {
                lay(&p, panel, if form.boards { CEILING_BOARD } else { CEILING_BOSS });
            } else if let Some(width) = form.slots {
                // Long boards beside each other along the platform, open at the joints.
                let (u, v) = (js::min(p[0][0], p[1][0]), js::max(p[0][0], p[1][0]));
                let n = js::round((v - u) / width);
                plane(&p, panel);
                for i in js::range(1., n) {
                    let x = u + (v - u) * i / n;
                    plain(&[P(x - 0.013, h - 0.006), P(x + 0.013, h - 0.006)], 0x3c3d3a);
                }
            } else {
                plane(&p, panel);
                let step = if form.plank.is_some() { 2.8 } else if form.glow > 1. { 1.4 } else { 2.4 };
                seams(&p, step);
            }
            // Painted boards run along the inner side of the lamps at the doors.
            if let Some(band) = form.door_band {
                for o in if centre { vec![-1., 1.] } else { vec![s] } {
                    let e = if o < 0. { left } else { right } - o * 0.84;
                    plain(&[P(js::min(e, e - o * 0.4), h - 0.006), P(js::max(e, e - o * 0.4), h - 0.006)], band);
                }
            }
            if let Some(cornice) = form.cornice.filter(|_| !centre) {
                let mut roll = [0., 1., 2., 3., 4., 5., 6.].map(|i| {
                    let t = PI / 2. * i / 6.;
                    P3(back + s * (0.012 + 0.42 * js::sin(t)), h - 0.004 - 0.42 * js::cos(t), 0.8 + 0.5 * js::cos(t))
                });
                if s <= 0. {
                    roll.reverse();
                }
                lay(&roll, color(cornice), Mat::STEEL);
            }
            if let Some(groove) = form.groove {
                for t in [0.16, 0.21, 0.42, 0.47, 0.68, 0.73] {
                    let x = back + s * w * t;
                    plain(&[P(x - 0.035, h - 0.004), P(x + 0.035, h - 0.004)], groove);
                }
            }
            if let Some(battens) = form.battens.filter(|_| vault.is_none()) {
                let (u, v) = (js::min(p[0][0], p[1][0]), js::max(p[0][0], p[1][0]));
                let n = js::max(2., js::round((v - u) / 1.25));
                for i in js::range(1., n) {
                    let x = u + (v - u) * i / n;
                    plain(&[P(x - 0.03, h - 0.006), P(x + 0.03, h - 0.006)], battens);
                }
            }
            if let Some(trough) = form.trough.filter(|_| !centre) {
                // Two leaning sides, hung a little below the panels, hold the tubes.
                let at = |u: f64| back + s * u;
                let side = |mut p: Vec<ProfilePoint>| {
                    if s <= 0. {
                        p.reverse();
                    }
                    plain(&p, trough);
                };
                side(vec![P(at(0.3), h - 0.17), P(at(0.44), h - 0.008), P(at(0.8), h - 0.008), P(at(0.94), h - 0.17)]);
                side(vec![P(at(0.26), h - 0.004), P(at(0.26), h - 0.17), P(at(0.3), h - 0.17)]);
                side(vec![P(at(0.94), h - 0.17), P(at(0.98), h - 0.17), P(at(0.98), h - 0.004)]);
                // An unbroken line of light at Jinjeop (18763).
                lamps(if r.lights == Some(Lights::Disc) { 1.32 } else { 2.8 }, &|d| {
                    if !in_well(d, at(0.62), 0.7) {
                        b.box_(Mat::LAMP, d, at(0.62), h - 0.05, 0.13, 0.05, 1.3, COOL);
                    }
                });
            }
            if let Some(slats) = form.slats.filter(|_| !centre) {
                let mut board = [P(back, h - 0.006), P(back + s * 0.92, h - 0.006)];
                if s < 0. {
                    board.reverse();
                }
                plain(&board, 0x241c18);
                let x = back + s * 0.46;
                for d in js::upto(a + 0.2, z, 0.42) {
                    if !in_well(d, x, 0.1) {
                        b.box_(Mat::PAINT, d, x, h - 0.05, 0.92, 0.1, 0.09, slats);
                    }
                }
            }
            if let Some(bay) = form.bay_color.filter(|_| !centre) {
                let mut strip = [back + s * 0.8, edge - s * 1.9];
                if strip[0] > strip[1] {
                    strip.reverse();
                }
                plain(&strip.map(|x| P(x, h - 0.004)), bay);
                lamps(2.8, &|d| {
                    if !strip.iter().any(|&x| in_well(d, x, 0.3)) {
                        b.sweep(Mat::BASE, d - 0.16, d + 0.16, &strip.map(|x| P(x, h - 0.008)), panel, 1., 3.2);
                    }
                });
            }
            if let Some(patches) = form.patches.filter(|_| centre) {
                // Two bays of a cross strip, then two bays over one row of columns.
                let patch = |d: f64, lo: f64, hi: f64, tone: u32| {
                    b.sweep(Mat::BASE, d - 1.2, d + 1.2, &[P(js::min(lo, hi), h - 0.004), P(js::max(lo, hi), h - 0.004)], tone, 1., 3.2);
                };
                for (n, d) in js::upto(a + 4.8, z - 4.8, 4.8).enumerate() {
                    let o = if n % 4 < 2 { -1. } else { 1. };
                    let over = n % 2 == 1;
                    let lo = mid + o * (r.columns + if over { -0.6 } else { 0.6 });
                    let hi = mid + o * if over { r.columns + 0.6 } else { w / 2. - 0.85 };
                    if !in_well(d, lo, 1.6) && !in_well(d, hi, 1.6) {
                        patch(d, lo, hi, patches[over as usize]);
                    }
                    if !over && !in_well(d, mid, 1.6) {
                        patch(d, mid - 1.2, mid + 1.2, patches[0]);
                    }
                }
            }
            // Lines 7 and 8 have square panels, so joints also run lengthwise.
            let across = form.plank.unwrap_or(1.4);
            // The same panels and lamps go on over a hall behind the wall.
            let hall = hall_at(Some(form), r.d, if s > 0. { r.wall } else { r.far_wall }, s, Some(r.dir));
            if let Some(WideHall { from, to, rear, .. }) = hall.filter(|_| !centre) {
                let (l, q) = (js::min(rear, back), js::max(rear, back));
                b.sweep(Mat::BASE, from, to, &[P(l, h), P(q, h)], panel, 1., 4.2);
                for x in js::upto(l + across, q - 0.3, across) {
                    b.sweep(Mat::BASE, from, to, &[P(x - 0.01, h - 0.006), P(x + 0.01, h - 0.006)], 0x6f6c66, 1., 30.);
                }
                for d in js::upto(from + 1.4, to - 0.3, 1.4) {
                    b.sweep(Mat::BASE, d - 0.012, d + 0.012, &[P(l, h - 0.006), P(q, h - 0.006)], 0x6f6c66, 1., 3.2);
                }
                lamps(form.lamp_pitch, &|d| {
                    if d > from + 0.8 && d < to - 0.8 {
                        for x in [back - s * 1.2, rear + s * 4.4, rear + s * 1.6] {
                            b.box_(Mat::STEEL, d, x, h - 0.02, 0.29, 0.05, 1.33, 0xc3c4c2);
                            b.box_(Mat::LAMP, d, x, h - 0.036, 0.2, 0.03, 1.24, COOL);
                        }
                    }
                });
            }
            if form.glow > 1. && !slatted {
                for x in js::upto(p[0][0] + across, p[1][0] - across * 0.36, across) {
                    let y = h + lift(x) - 0.006;
                    let line = |u: f64, v: f64| b.sweep(Mat::BASE, u, v, &[P(x - 0.01, y), P(x + 0.01, y)], 0x6f6c66, 1., 30.);
                    if over(x, x) {
                        line(a, well[0]);
                        line(well[1], z);
                    } else {
                        line(a, z);
                    }
                }
            }
            for o in if centre { vec![-1., 1.] } else { vec![s] } {
                let e = if o < 0. { left } else { right };
                if form.eave {
                    // The head of the screen doors ends 2.92 m above the platform.
                    let curve = [0., 1., 2., 3., 4., 5.].map(|i| {
                        let t = PI / 2. * i / 5.;
                        P3(e - o * (rim - 0.76 * js::sin(t)), h - (aisle - 2.94) * (1. - js::cos(t)), 0.98 - 0.2 * js::sin(t))
                    });
                    if let Some(tone) = form.eave_steel.filter(|_| !WEB_LOOK) {
                        lay(&curve, color(tone), Mat::STEEL);
                        hoops(&curve, 2.8, 0x4c5052);
                    } else {
                        plane(&curve, panel);
                        seams(&curve, 5.6);
                    }
                } else {
                    let x = e - o * 0.05;
                    b.sweep(Mat::BASE, a, z, &[P3(x, y + 0.2, 0.7), P3(x, h, 0.95)], panel, 1., 4.2);
                }
                if form.door_spots == Spots::Single {
                    lamps(1.4, &|d| b.pole(Mat::LAMP, d, e - o * 0.5, h - 0.012, 0.1, 0.025, 0xeef2ff));
                } else if form.door_spots == Spots::Pairs {
                    lamps(2.8, &|d| {
                        for q in [0.62, 1.02] {
                            b.pole(Mat::LAMP, d, e - o * q, h - 0.012, 0.085, 0.025, 0xeef2ff);
                        }
                    });
                } else if form.door_lamps {
                    for &d in r.doors {
                        b.box_(Mat::LAMP, d, e - o * 0.95, h - 0.02, 0.39, 0.05, 1.33, CASING);
                        b.box_(Mat::LAMP, d, e - o * 0.95, h - 0.036, 0.3, 0.03, 1.24, COOL);
                    }
                } else if form.tube == DoorTubes::Short {
                    lamps(2.8, &|d| {
                        b.box_(Mat::STEEL, d, e - o * 0.72, h - 0.03, 0.44, 0.06, 1.36, CASING);
                        b.box_(Mat::LAMP, d, e - o * 0.72, h - 0.066, 0.34, 0.03, 1.26, COOL);
                    });
                } else if form.tube == DoorTubes::Row {
                    // National Police Hospital has two recessed lamps over each door in place of the row.
                    if form.eave || !super::police_lights::row(b, r, e, o, h, &in_well) {
                        slats(e - o * if form.eave { 1.1 } else { 0.62 }, h - 0.12);
                    }
                }
            }
            if let Some(spine) = form.spine.filter(|_| centre) {
                // The rows of columns carry a deep beam cased in bright metal.
                // One row in the middle needs a narrower case.
                let (u, wide, bend) = if r.row { (0.6, 0.85, 0.37) } else { (r.columns + 0.45, 1.15, 0.5) };
                let v = u + wide;
                let low = h - 0.72;
                for o in [-1., 1.] {
                    let mut slope = [P3(mid + o * u, low, 0.72), P3(mid + o * (u + bend), low + 0.3, 0.88), P3(mid + o * v, h - 0.02, 1.05)];
                    if o < 0. {
                        slope.reverse();
                    }
                    plain(&slope, spine);
                    seams(&slope, 1.2);
                    if form.arc_rims {
                        continue;
                    }
                    lamps(2.8, &|d| {
                        if !in_well(d, mid + o * v, 0.7) {
                            b.box_(Mat::LAMP, d, mid + o * (v + 0.06), h - 0.06, 0.2, 0.05, 2.66, COOL);
                        }
                    });
                }
                plane(&[P3(mid - u, low, 0.62), P3(mid, low, 0.6), P3(mid + u, low, 0.62)], panel);
            }
            let near = back + s * 0.6;
            if form.barrel.is_some() && !centre && over(near - 0.1, near + 0.1) {
                let [l, q] = holes[0];
                stair_bay(b, &Bay { from: well[0], to: top[0], lo: js::max(l, left), hi: js::min(q, right), s, h, panel });
            }
            // Jongno 3-ga: flat red strips run from door to door between the lamps
            // (41371, 41373, 41375).
            if let Some(rung) = form.rung.filter(|_| centre && !form.holes) {
                let [from, to] = [left + 0.95, right - 0.95];
                lamps(1.4, &|o| {
                    let d = o + 0.7;
                    let part = |p: f64, q: f64| {
                        if q > p + 0.05 {
                            b.box_(Mat::PAINT, d, (p + q) / 2., h - 0.015, q - p, 0.05, 0.13, rung);
                        }
                    };
                    let mut x = from;
                    if d > well[0] - 0.1 && d < well[1] + 0.1 {
                        for &[l, q] in &holes {
                            part(x, js::min(l, to));
                            x = js::max(x, q);
                        }
                    }
                    if d < z - 0.5 {
                        part(x, to);
                    }
                });
            }
            // Boxed beams hang below the panels, one along the platform carrying
            // the lamps and the rest across it.
            let mut drop = 0.;
            let axis = match form.girder_at {
                _ if centre => mid,
                Some(at) => edge - s * at,
                None => back + s * w * 0.38,
            };
            let rib = if form.girder_at.is_some() {
                0.2
            } else if form.girder_wide.is_some() {
                0.09
            } else {
                0.27
            };
            if let Some(beam) = form.girder.map(bright) {
                drop = form.girder_drop.unwrap_or(if form.girder_wide.is_some() { 0.1 } else { 0.2 });
                let u = if form.spine_lamps { axis } else { edge - s * 1.05 };
                lamps(form.girder_pitch, &|d| {
                    if in_well(d, axis, 0.5) {
                        return;
                    }
                    let part = |p: f64, q: f64| {
                        if q > p {
                            b.box_(Mat::BASE, d, (p + q) / 2., h - drop / 2. + 0.01, q - p, drop + 0.02, form.girder_wide.unwrap_or(0.46), beam);
                        }
                    };
                    let (mut from, to) = (js::min(back, u), js::max(back, u));
                    if d < well[0] - 0.5 || d > well[1] + 0.5 {
                        return part(from, to);
                    }
                    // Beams end at the sides of the well over the stairs.
                    for &[l, q] in &holes {
                        part(from, js::min(l, to));
                        from = js::max(from, q);
                    }
                    part(from, to);
                });
                let along = if in_well((well[0] + well[1]) / 2., axis, 0.) {
                    vec![[a, well[0] - 0.4], [well[1] + 0.4, z]]
                } else {
                    vec![[a, z]]
                };
                if form.spine_lamps {
                    lamps(form.girder_pitch, &|o| {
                        let d = o + form.girder_pitch / 2.;
                        if d < z - 1. && !in_well(d, axis, 0.5) {
                            b.box_(Mat::LAMP, d, axis, h - drop - 0.02, 0.36, 0.05, 0.7, CASING);
                            b.box_(Mat::LAMP, d, axis, h - drop - 0.036, 0.3, 0.03, 0.62, COOL);
                        }
                    });
                }
                let around = [P(axis - rib, h), P(axis - rib, h - drop), P(axis + rib, h - drop), P(axis + rib, h)];
                for [u0, u1] in along {
                    b.sweep(Mat::BASE, u0, u1, &around, beam, 1., 4.2);
                }
            }
            // Fixtures over the walkway, clear of the columns and stairs.
            if let Some(tone) = form.grille {
                if matches!(form.grille_at, Some(Grille::All | Grille::Grid)) {
                    // Dongdaemun (#270) and Jongno 5-ga (#61, #4433) keep a metre of
                    // smooth panels between the lamps over the doors and the slats.
                    let rim = if form.grille_at == Some(Grille::All) && form.lamp_line { 1.95 } else { 0.95 };
                    let [far, near] = form.grille_rim.unwrap_or([0., rim]);
                    let ends = [if centre { left + rim } else { back + s * far }, if centre { right - rim } else { edge - s * near }];
                    grille([a + 0.2, z - 0.2], ends, h - 0.012, tone);
                } else if form.grille_at == Some(Grille::Cross) {
                    // Hwagok (18778, 52949) and Omokgyo (2996, 4680, 32452). The spacing is an estimate.
                    let ends = if centre { [left + 0.4, right - 0.4] } else { [back + s * 0.05, edge - s * 0.4] };
                    for d in js::upto(r.d - js::floor((r.d - a - 1.) / 6.2) * 6.2, z - 1., 6.2) {
                        grille([d - 0.5, d + 0.5], ends, h - 0.012, tone);
                    }
                } else {
                    let raft = form.grille_at == Some(Grille::Raft);
                    let reach = if form.grille_at == Some(Grille::Patch) { 2.3 } else { 1.5 };
                    let x0 = match centre {
                        true => mid - 1.2,
                        false if raft => back + s * 0.6,
                        false => back + s * 0.12,
                    };
                    let x1 = if centre { mid + 1.2 } else { x0 + s * reach };
                    let low = if raft { h - 0.24 } else { h - 0.012 };
                    for d in js::upto(r.d - js::floor((r.d - a - 4.) / 12.4) * 12.4, z - 3., 12.4) {
                        grille([d - 1.8, d + 1.8], [x0, x1], low, tone);
                        if !raft || in_well(d, (x0 + x1) / 2., 2.) {
                            continue;
                        }
                        for x in [x0, x1] {
                            b.box_(Mat::PAINT, d, x, low + 0.05, 0.03, 0.12, 3.6, tone);
                        }
                        for o in [-1.8, 1.8] {
                            b.box_(Mat::PAINT, d + o, (x0 + x1) / 2., low + 0.05, js::abs(x1 - x0), 0.12, 0.03, tone);
                        }
                    }
                }
            }
            if form.lamps == Some(Lamps::Strip) && !centre {
                // One luminous channel runs the whole length, with a cove at the wall.
                // It goes up with the middle of the ceiling where that is raised.
                let top = h + lift(axis);
                let raised = lift(axis) > 0.;
                let [end, short, gap] = if raised { [3.4, 0.4, 0.6] } else { [0.; 3] };
                let run = |u: f64, v: f64| {
                    let case = [P(axis - 0.24, top - 0.004), P(axis - 0.24, top - 0.03), P(axis + 0.24, top - 0.03), P(axis + 0.24, top - 0.004)];
                    b.sweep(Mat::STEEL, u, v, &case, 0xc9cac8, 1., 4.2);
                    b.sweep(Mat::LAMP, u, v, &[P(axis - 0.2, top - 0.034), P(axis + 0.2, top - 0.034)], COOL, 1., 4.2);
                    for d in js::upto(u + 1.2, v - 0.2, 1.2) {
                        b.box_(Mat::STEEL, d, axis, top - 0.036, 0.4, 0.012, 0.03, 0xb4b6b4);
                    }
                };
                let [from, to] = if s > 0. { [a + end, z - short] } else { [a + short, z - end] };
                let cut = form.well.filter(|_| raised).is_some_and(|[near, far]| {
                    let (u, v) = (edge - s * near, edge - s * far);
                    over(js::min(u, v), js::max(u, v))
                });
                if cut || in_well((well[0] + well[1]) / 2., axis, 0.) {
                    run(from, well[0] - gap);
                    run(well[1] + gap, to);
                } else {
                    run(from, to);
                }
                b.sweep(Mat::LAMP, a, z, &[P(back + s * 0.05, h - 0.02), P(back + s * 0.13, h - 0.02)], COOL, 1., 4.2);
                continue;
            }
            let mut rows = if !form.aisle {
                vec![]
            } else if let Some(at) = form.broad_at.filter(|_| !centre) {
                at.iter().map(|q| edge - s * q).collect()
            } else if let Some(depth) = form.apart.filter(|_| centre) {
                vec![left + depth / 2., mid, right - depth / 2.]
            } else if form.core.is_some() {
                vec![left + w * 0.25, right - w * 0.25]
            } else if centre && r.row {
                vec![left + w * 0.3, right - w * 0.3]
            } else if centre {
                vec![left + w * 0.33, mid, right - w * 0.33]
            } else if tray.is_some() {
                vec![back + s * 0.95, edge - s * 0.85]
            } else if vault.is_some() {
                if centre { vec![] } else { vec![back + s * w * 0.12] }
            } else if let Some(at) = form.lamp_at {
                vec![back + s * at]
            } else if form.spine_lamps {
                vec![axis - s * 1.2]
            } else if form.lamp_rows == Some(3) {
                vec![edge - s * w * 0.24, edge - s * w * 0.5, edge - s * w * 0.76]
            } else if form.lamp_rows == Some(2) {
                vec![edge - s * w * 0.36, edge - s * w * 0.72]
            } else if let Some(row) = form.row {
                vec![edge - s * row * 0.58, (edge - s * row + back) / 2.]
            } else if w > 6.5 {
                vec![edge - s * w * 0.38, back + s * w * 0.22]
            } else {
                vec![back + s * w * 0.38]
            };
            // An exposed duct runs along the top of the tiled wall.
            if form.conduit && !centre {
                let x = back + s * 0.17;
                let arc = [0., 1., 2., 3., 4., 5., 6., 7., 8.].map(|i| P(x + 0.1 * js::cos(PI / 4. * i), h - 0.16 + 0.1 * js::sin(PI / 4. * i)));
                b.sweep(Mat::STEEL, a + 0.4, z - 0.4, &arc, 0xc3c0b8, 1., 8.);
                lamps(5.6, &|d| b.box_(Mat::STEEL, d, x, h - 0.12, 0.24, 0.2, 0.05, 0x8f8c86));
                if !WEB_LOOK {
                    // Red clamps round the duct (826 Mapo-gu Office, 3226 Mangwon).
                    // Their spacing is an estimate.
                    let ring = [0., 1., 2., 3., 4., 5., 6., 7., 8.].map(|i| P(x + 0.116 * js::cos(PI / 4. * i), h - 0.16 + 0.116 * js::sin(PI / 4. * i)));
                    lamps(1.9, &|d| b.sweep(Mat::PAINT, d - 0.035, d + 0.035, &ring, 0xa8342b, 1., 8.));
                }
            }
            // Round downlights along the doors, between the long tubes.
            if form.spots {
                lamps(2.8, &|d| {
                    b.pole(Mat::LAMP, d + 1.4, edge - s * 1.5, h - 0.008, 0.13, 0.03, CASING);
                    b.pole(Mat::LAMP, d + 1.4, edge - s * 1.5, h - 0.022, 0.11, 0.025, 0xf2f4f4);
                });
            }
            if !WEB_LOOK {
                let line = form.lamp_line || r.lights == Some(Lights::Disc);
                let eye = eye_of(&b.course.line.code, &b.course.nearest(r.d).stop.code);
                // An island has two aisles, one along each edge.
                let post = if !centre { form.row.unwrap_or(2.35) } else if r.row { w / 2. } else { 2.5 };
                let aisles = if centre { vec![(left, mid, -1.), (right, mid, 1.)] } else { vec![(edge, back, s)] };
                for (edge, back, s) in aisles {
                    let row = Aisle { a, z, centre: r.d, edge, back, s, rim, post, lamps: &rows, pitch: if line { 0.1 } else { form.lamp_pitch }, vented: form.vents.is_some(), spots: form.spots, eye, whole: r.whole };
                    ceiling_props(b, &row, |x| h + lift(x), in_well);
                }
            }
            // Air outlets between the fixtures.
            if let Some(vents) = form.vents {
                for x in if centre { vec![left + w * 0.2, right - w * 0.2] } else { vec![edge - s * w * 0.52] } {
                    lamps(8.4, &|o| {
                        let d = o + 1.4;
                        if d > z - 1. || in_well(d, x, 0.7) {
                            return;
                        }
                        air_outlet(b, vents, d, x, h);
                    });
                }
            }
            // Where the wall of a side platform steps forward, and its place there.
            let step = match form.jut {
                Some(jut) => js::min(z, js::max(a, r.d + s * jut[0])),
                None if s > 0. => z,
                None => a,
            };
            if let Some(q) = form.cuff.filter(|_| !centre) {
                // The wall panels bend over into the ceiling.
                let bend = |u: f64, v: f64, x: f64| {
                    if v - u < 0.5 {
                        return;
                    }
                    let curve = [0., 1., 2., 3., 4., 5.].map(|i| {
                        let t = PI / 10. * i;
                        P3(x + s * (0.012 + q * (1. - js::cos(t))), h - 0.014 - q * (1. - js::sin(t)), 0.9 - 0.25 * js::sin(t))
                    });
                    b.sweep(Mat::BASE, u, v, &curve, r.walls[(back >= r.gap / 2.) as usize], 1., 4.2);
                };
                let run = |u: f64, v: f64, x: f64| {
                    if over(x - 0.1, x + 0.1) && u < well[1] && v > well[0] {
                        bend(u, well[0], x);
                        bend(well[1], v, x);
                    } else {
                        bend(u, v, x);
                    }
                };
                let near = form.jut.map_or(back, |jut| edge - s * jut[1]);
                let (first, last) = if s > 0. { (back, near) } else { (near, back) };
                run(a, step, first);
                run(step, z, last);
            }
            if form.lamp_line && !(centre && form.lamp_at.is_some()) {
                let x = rows.remove(0);
                let line = |u: f64, v: f64, x: f64| {
                    let case = [P(x - 0.17, h - 0.004), P(x - 0.17, h - 0.05), P(x + 0.17, h - 0.05), P(x + 0.17, h - 0.004)];
                    b.sweep(Mat::STEEL, u, v, &case, 0xc3c4c2, 1., 4.2);
                    for o in [-0.08, 0.08] {
                        b.sweep(Mat::LAMP, u, v, &[P(x + o - 0.045, h - 0.054), P(x + o + 0.045, h - 0.054)], COOL, 1., 4.2);
                    }
                };
                let run = |u: f64, v: f64, x: f64| {
                    if v - u < 0.5 {
                        return;
                    }
                    if u < well[1] && v > well[0] && in_well((well[0] + well[1]) / 2., x, 0.7) {
                        if well[0] > u {
                            line(u, well[0], x);
                        }
                        if v > well[1] {
                            line(well[1], v, x);
                        }
                    } else {
                        line(u, v, x);
                    }
                };
                // A row beside the wall follows it where the platform narrows.
                if let (Some(jut), Some(at)) = (form.jut, form.lamp_at) {
                    let close = edge - s * (jut[1] - at);
                    let (first, last) = if s > 0. { (x, close) } else { (close, x) };
                    run(a, step, first);
                    run(step, z, last);
                } else {
                    run(a, z, x);
                }
            }
            if let (Some(drop), Some(jut)) = (form.folds.filter(|_| !centre), form.jut) {
                let part = if s > 0. { [step + 0.3, z - 0.3] } else { [a + 0.3, step - 0.3] };
                if part[1] < well[0] || part[0] > well[1] {
                    folded_ceiling(b, part, [edge - s * 1.1, edge - s * (jut[1] - 0.55)], h, drop, s, panel);
                }
            }
            let broad = rows.len();
            if let Some(jut) = form.jut.filter(|_| !centre) {
                rows.extend(form.narrow_at.iter().map(|q| edge - s * (jut[1] - q)));
            }
            let close = rows.len() > broad;
            for (i, x) in rows.into_iter().enumerate() {
                lamps(form.lamp_pitch, &|d| {
                    // The aisle behind the columns ends where the wall steps forward.
                    let past = form.jut.is_some_and(|jut| (d - r.d) * s > jut[0] - 0.7);
                    if in_well(d, x, 0.7) || if i < broad { (i > 0 || close) && past } else { !past } {
                        return;
                    }
                    let (u, v) = match r.lights.unwrap_or(Lights::Line) {
                        _ if form.crossed => if js::abs(x - edge) < w * 0.5 { (1.24, 0.3) } else { (0.3, 1.24) },
                        Lights::Disc => {
                            b.place(&SPOT, Mat::LAMP, d, x, h - 0.022, 0.36, 1., 0.36, CASING);
                            b.place(&SPOT, Mat::LAMP, d, x, h - 0.034, 0.3, 1., 0.3, COOL);
                            return;
                        }
                        Lights::Panel => (0.58, 0.58),
                        Lights::Cross if !(form.narrow_lamps && i >= broad) => {
                            let span = if form.spine_lamps {
                                1.9
                            } else if form.girder_wide.is_some() {
                                2.5
                            } else {
                                1.24
                            };
                            (form.lamp_span.unwrap_or(span), 0.2)
                        }
                        Lights::Cross | Lights::Line | Lights::Along | Lights::Flood | Lights::Dash => (0.2, 1.24),
                    };
                    let under = h + lift(x) - drop;
                    b.box_(Mat::LAMP, d, x, under - 0.02, u + 0.09, 0.05, v + 0.09, CASING);
                    b.box_(Mat::LAMP, d, x, under - 0.036, u, 0.03, v, COOL);
                });
            }
            continue;
        }
        if ceiling == Ceiling::Beams {
            // Cross beams with a tube on their underside. Shallow arches of long
            // panels span between them, from the doors to the row of columns.
            let far = if centre { back + s * 0.05 } else { form.row.map_or(back + s * w * 0.5, |row| edge - s * row) };
            let near = edge - s * 0.05;
            let h = f + aisle;
            let half = (near - far) / 2.;
            let points: Vec<_> = (0..=10)
                .map(|i| {
                    let u = i as f64 / 5. - 1.;
                    P3(far + half * (u + 1.), h + 0.34 + 0.62 * (1. - u * u), 0.72 + 0.2 * (1. - u * u))
                })
                .collect();
            plane(&points, panel);
            // Joints run along the platform, one for each strip of the arch.
            for i in [2, 4, 6, 8] {
                let [x, y1, ..] = points[i];
                plain(&[P(x - 0.012, y1 - 0.008), P(x + 0.012, y1 - 0.008)], 0x6f6c66);
            }
            if !centre {
                plane(&[P(back, h), P(far, h)], panel);
                b.sweep(Mat::BASE, a, z, &[P3(far, h, 0.7), P3(far, h + 0.36, 0.8)], panel, 1., 4.2);
            }
            b.sweep(Mat::BASE, a, z, &[P3(near, y + 0.2, 0.7), P3(near, h + 0.34, 0.9)], panel, 1., 4.2);
            slats(edge - s * 0.62, h - 0.06);
            lamps(2.8, &|d| {
                let x = far + half;
                if in_well(d, x, 0.9) {
                    return;
                }
                b.box_(Mat::BASE, d, x, h + 0.22, js::abs(2. * half), 0.46, 0.34, inner);
                b.box_(Mat::STEEL, d, x, h - 0.03, js::abs(1.36 * half), 0.05, 0.2, 0xb5b1a8);
                b.box_(Mat::LAMP, d, x, h - 0.062, js::abs(1.34 * half), 0.03, 0.13, 0xf2f3ea);
            });
            continue;
        }
        if !centre || ceiling == Ceiling::Cove {
            if let Some(crown) = form.crown.filter(|_| !centre) {
                // One barrel over the whole platform, from the foot of the wall
                // lining to the head of the doors. Its crown lies midway.
                let h = f + aisle;
                let barrel = Barrel::new(form, crown, spring, [f, y], [back, edge], s);
                let &Barrel { axis, half, far, end, rise, .. } = &barrel;
                let turn = js::asin((SPRING + 0.8 - spring) / rise);
                let arc = |t: f64, k: f64| P3(axis - s * half * js::cos(t), f + spring + rise * js::sin(t), k);
                let under = |x: f64| barrel.under(x);
                if form.capped {
                    // The lining runs on up to a flat ceiling around the stairs.
                    let turn = js::asin((aisle - spring) / rise);
                    bore(back, s, turn, &arc);
                    let level = [P(arc(turn, 1.)[0], h), P(edge - s * 0.05, h)];
                    plane(&level, panel);
                    seams(&level, 1.4);
                    b.sweep(Mat::BASE, a, z, &[P(edge - s * 0.05, h), P(edge - s * 0.05, y + 0.2)], panel, 1., 4.2);
                    slats(edge - s * 0.62, h - 0.12);
                    lamps(2.8, &|d| {
                        if !in_well(d, axis, 0.7) {
                            b.box_(Mat::LAMP, d, axis, h - 0.02, 0.29, 0.05, 1.33, CASING);
                            b.box_(Mat::LAMP, d, axis, h - 0.036, 0.2, 0.03, 1.24, COOL);
                        }
                    });
                    for x in [axis - s * 0.9, axis + s * 0.9] {
                        lamps(8.4, &|d| {
                            if d + 1.4 < z - 1. && !in_well(d + 1.4, x, 0.7) {
                                air_outlet(b, form.vents.unwrap_or(Vents::Square), d + 1.4, x, h);
                            }
                        });
                    }
                    continue;
                }
                bore(back, s, turn, &arc);
                let rising = (0..=9).map(|i| {
                    let t = turn + (PI / 2. - turn) * i as f64 / 9.;
                    arc(t, 0.8 + 0.22 * js::sin(t))
                });
                let falling = (1..=9).map(|i| {
                    let t = PI / 2. - (PI / 2. - end) * i as f64 / 9.;
                    P3(axis + s * far * js::cos(t), f + spring + rise * js::sin(t), 0.8 + 0.22 * js::sin(t))
                });
                let points: Vec<_> = rising.chain(falling).collect();
                plane(&points, panel);
                joints(&points, 2.4);
                b.sweep(Mat::BASE, a, z, &[P(edge - s * 0.05, h), P(edge - s * 0.05, y + 0.2)], panel, 1., 4.2);
                slats(edge - s * 0.62, under(edge - s * 0.62) - 0.12);
                lamps(2.8, &|d| {
                    if in_well(d, axis, 0.7) {
                        return;
                    }
                    b.box_(Mat::LAMP, d, axis, under(axis) - 0.05, 0.36, 0.08, 1.34, CASING);
                    b.box_(Mat::LAMP, d, axis, under(axis) - 0.105, 0.28, 0.03, 1.24, COOL);
                });
                continue;
            }
            if let Some(bay) = form.bay.filter(|_| !centre) {
                // The lining rolls over into a low strip with a row of lamps.
                // Between it and the strip along the doors, which has lamps too,
                // the middle rises, washed by tubes hidden behind both lips.
                let h = f + aisle;
                let rise = aisle - spring;
                let turn = js::asin((SPRING + 0.8 - spring) / rise);
                let roll = 1.2;
                let arc = |t: f64, k: f64| P3(back + s * roll * (1. - js::cos(t)), f + spring + rise * js::sin(t), k);
                let near = back + s * 1.95;
                let far = edge - s * 1.35;
                let axis = (near + far) / 2.;
                let half = js::abs(far - near) / 2.;
                bore(back, s, turn, &arc);
                let mut points: Vec<_> = (0..=5).map(|i| i as f64).map(|i| arc(turn + (PI / 2. - turn) * i / 5., 0.94 + 0.012 * i)).collect();
                points.push(P(near, h));
                plane(&points, panel);
                plane(&[P(far, h), P(edge - s * 0.05, h)], panel);
                for (x, o) in [(near, s), (far, -s)] {
                    let lip = [P3(x, h, 0.95), P(x + o * 0.03, h - 0.05), P(x + o * 0.24, h - 0.03), P(x + o * 0.24, h + 0.1)];
                    b.sweep(Mat::STEEL, a, z, &lip, 0xc9c6bd, 1., 3.2);
                    b.sweep(Mat::STRIP, a, z, &[P(x + o * 0.04, h + 0.1), P(x + o * 0.2, h + 0.1)], 0xfff6e2, 1., 3.2);
                }
                let vault: Vec<_> = (0..=14)
                    .map(|i| {
                        let u = i as f64 / 7. - 1.;
                        P3(axis + u * half, h + 0.08 + bay * js::sqrt(1. - u * u), 0.92 + 0.5 * u * u)
                    })
                    .collect();
                plane(&vault, inner);
                joints(&vault, 2.4);
                b.sweep(Mat::BASE, a, z, &[P(edge - s * 0.05, h), P(edge - s * 0.05, y + 0.2)], panel, 1., 4.2);
                slats(edge - s * 0.62, h - 0.12);
                for (x, g) in [(axis, h + 0.04 + bay), (near - s * 0.36, h - 0.02), (far + s * 0.4, h - 0.02)] {
                    lamps(2.8, &|d| {
                        if !in_well(d, x, 0.7) {
                            b.box_(Mat::LAMP, d, x, g, 0.24, 0.03, 1.3, COOL);
                        }
                    });
                }
                continue;
            }
            // The rear wall turns into the ceiling in a quarter ellipse.
            let lean = form.lean.filter(|_| !centre);
            let reach = form.reach.unwrap_or(lean.map_or(js::min(2.6, w * 0.5), |lean| js::min(lean, w * 0.8)));
            let base = if lean.is_some() { spring } else { form.cove_from };
            let rise = aisle + 0.35 - base;
            let top = f + aisle + 0.35;
            let turn = if lean.is_some() { js::asin(0.8 / rise) } else { 0. };
            let arc = |t: f64, k: f64| P3(back + s * reach * (1. - js::cos(t)), f + base + rise * js::sin(t), k);
            if lean.is_some() {
                bore(back, s, turn, &arc);
            }
            let mut points: Vec<_> = (0..=10)
                .map(|i| {
                    let t = turn + (PI / 2. - turn) * i as f64 / 10.;
                    arc(t, 0.78 + 0.24 * js::sin(t))
                })
                .collect();
            points.push(P(edge - s * 0.05, top));
            // Slats run along the platform, and coloured hoops hold them.
            if let Some(tone) = form.rib_tone.filter(|_| form.holes) {
                // Smooth lining up a tight curve, punched boards beyond it to the doors
                // (20113, 33883, 33884). Red strips cross both, one at every end of a
                // lamp, and a grey one stands midway between them (545, 3005, 4698).
                let (curve, flat) = points.split_at(points.len() - 1);
                lay(curve, panel, Mat::BASE);
                let step = form.rib.unwrap_or(1.4);
                lay(&[curve[curve.len() - 1], flat[0]], panel, mat(PUNCHED.name));
                stripes(&points, step, step, 0.022, tone);
                stripes(&points, step / 2., step, 0.014, 0x8b877c);
                // The bright trim along the head of the tiles.
                lay(&[P(back + s * 0.012, f + base - 0.05), P(back + s * 0.03, f + base)], color(0xd9d9d6), Mat::STEEL);
            } else if let Some(tone) = form.rib_tone {
                lay(&points, panel, mat(LOUVER.name));
                hoops(&points, form.rib.unwrap_or(1.4), tone);
            } else {
                plane(&points, panel);
                seams(&points, form.rib.unwrap_or(1.4));
            }
            if form.curve_lamps && !centre {
                let at = arc(turn + (PI / 2. - turn) * 0.62, 1.);
                lamps(2., &|d| {
                    if in_well(d, at[0], 0.2) {
                        return;
                    }
                    b.pole(Mat::STEEL, d, at[0], at[1], 0.1, 0.05, 0xd5d8cf);
                    b.pole(Mat::LAMP, d, at[0], at[1] - 0.028, 0.08, 0.012, 0xfff6e2);
                });
            }
            // Joints along the curve where its panels are nearly square.
            if form.squares {
                for i in [2, 5, 8] {
                    let ([x, h, ..], [u, v, ..]) = (points[i], points[i + 1]);
                    let k = 0.02 / js::hypot(&[u - x, v - h]);
                    along(x, &[P(x + s * 0.006, h - 0.006), P(x + (u - x) * k + s * 0.006, h + (v - h) * k - 0.006)]);
                }
            }
            b.sweep(Mat::BASE, a, z, &[P(edge - s * 0.05, top), P(edge - s * 0.05, y + 0.2)], panel, 1., 4.2);
            slats(edge - s * 0.62, top - 0.12);
            let over = js::min(reach, js::max(2.6, w * 0.52));
            // A tight curve leaves room for square panels over the walkway.
            if form.reach.is_some() && form.aisle {
                lamps(2.8, &|d| {
                    let x = back + s * js::max(w * 0.5, reach + 0.4);
                    if !in_well(d, x, 0.7) {
                        let (u, v) = if r.lights == Some(Lights::Cross) { (1.24, 0.2) } else { (0.58, 0.58) };
                        b.box_(Mat::LAMP, d, x, f + aisle + 0.335, u, 0.03, v, COOL);
                    }
                });
                continue;
            }
            // The row hangs over the middle of the walkway, on a wide curve too.
            // A second one can follow the wall, higher up the curve.
            for q in if !form.aisle { vec![] } else if form.lamp_rows == Some(2) { vec![over, 1.2] } else { vec![over] } {
                let x = back + s * q;
                let h = f + base + rise * js::sqrt(1. - js::pow(1. - q / reach, 2.));
                lamps(2.8, &|d| {
                    if in_well(d, x, 0.7) {
                        return;
                    }
                    let lamp = |low: f64, u: f64, t: f64, v: f64, color: u32| {
                        let (u, v) = if r.lights == Some(Lights::Cross) { (v, u) } else { (u, v) };
                        b.box_(Mat::LAMP, d, x, h - low, u, t, v, color);
                    };
                    lamp(0.04, 0.36, 0.08, 1.34, CASING);
                    lamp(0.095, 0.28, 0.03, 1.24, COOL);
                });
            }
            continue;
        }
        if ceiling == Ceiling::Vault && r.row {
            // A shallow vault over each aisle. Both rest on a beam along the columns.
            let h = f + aisle;
            let top = form.rise.unwrap_or(0.6);
            plane(&[P3(mid - 0.85, h + 0.3, 0.8), P3(mid - 0.78, h, 0.9), P3(mid + 0.78, h, 0.9), P3(mid + 0.85, h + 0.3, 0.8)], panel);
            for (o, e) in [(-1., left), (1., right)] {
                let foot = e - o * 1.05;
                let near = mid + o * 0.83;
                let half = js::abs(foot - near) / 2.;
                let centre = (foot + near) / 2.;
                b.sweep(Mat::BASE, a, z, &[P3(e - o * 0.05, y + 0.2, 0.7), P3(e - o * 0.05, h, 0.9)], panel, 1., 4.2);
                plane(&[P(e - o * 0.05, h), P(foot, h), P(foot, h + 0.06)], panel);
                slats(e - o * 0.62, h - 0.12);
                let points: Vec<_> = (0..=10)
                    .map(|i| {
                        let u = i as f64 / 5. - 1.;
                        P3(centre + u * half, h + 0.05 + top * js::sqrt(1. - u * u * 0.98), 0.8 + 0.22 * (1. - u * u))
                    })
                    .collect();
                plane(&points, inner);
                seams(&points, 1.4);
                lamps(2.8, &|d| {
                    if !in_well(d, centre, 0.7) {
                        b.box_(Mat::LAMP, d, centre, h + top - 0.02, 0.24, 0.03, 1.3, COOL);
                    }
                });
            }
            continue;
        }
        // Islands keep a low flat ceiling beside both rows of doors. It reaches
        // past the columns, 2.5 m from the edge, so none stands in the raised bay.
        let scoop = ceiling == Ceiling::Scoop;
        let strip = if scoop { js::min(2.7, w * 0.31) } else { js::min(3.06, w * 0.355) };
        let l = left + strip;
        let q = right - strip;
        let h = f + aisle;
        for (o, e, i) in [(-1., left, l), (1., right, q)] {
            let top = if scoop { h + 0.32 } else { h };
            b.sweep(Mat::BASE, a, z, &[P3(e - o * 0.05, y + 0.2, 0.7), P3(e - o * 0.05, top, 0.9)], panel, 1., 4.2);
            if !scoop {
                let lip = [P(e - o * 0.05, h), P(i, h)];
                if ceiling == Ceiling::Raised { plain(&lip, 0xd3d1cb) } else { plane(&lip, panel) }
            }
            slats(e - o * 0.62, top - 0.12);
        }
        let sides = [(-1., l), (1., q)];
        match ceiling {
            Ceiling::Gable => {
                let rise = form.rise.unwrap_or(js::min(1.2, (q - l) * 0.42));
                for (o, e) in sides {
                    let p = [P3(e, h, 0.6), P3(e, h + 0.22, 0.82), P3(mid, h + 0.22 + rise, 1.05)];
                    plane(&p, inner);
                    seams(&p[1..], 2.8);
                    // A shallow gable has one row of lamps along its foot.
                    if form.rise.is_some() {
                        lamps(1.4, &|d| b.box_(Mat::LAMP, d, e + o * 0.3, h - 0.012, 0.16, 0.03, 1.36, 0xe8f0ff));
                        continue;
                    }
                    b.sweep(Mat::STEEL, a, z, &[P(e - o * 0.28, h + 0.02), P(e - o * 0.05, h - 0.03), P(e, h + 0.06)], 0xc2c5c3, 1., 3.2);
                    // Tubes climb the slope, end to end, between the ribs.
                    lamps(2.8, &|d| {
                        for (u, v) in [(0.12, 0.45), (0.53, 0.86)] {
                            // None in the way of somebody on the stairs.
                            if !WEB_LOOK && in_well(d + 1.4, e + (mid - e) * (u + v) / 2., 0.3) {
                                continue;
                            }
                            let at = |t: f64| b.coord(d + 1.4, e + (mid - e) * t, h + 0.22 + rise * t - 0.07);
                            b.rod(Mat::LAMP, at(u), at(v), 0.03, 0xeef2ff, 0.17);
                        }
                    });
                }
                if form.duct {
                    let at = h + 0.22 + rise - 0.1;
                    plane(&duct(mid, at), inner);
                    for (i, d) in [r.d - 34., r.d + 16.].into_iter().enumerate() {
                        if d > a + 3. && d < z - 3. && !in_well(d - 2.6, mid, 0.4) && !in_well(d + 2.6, mid, 0.4) {
                            duct_names(b, i, d, mid, at);
                        }
                    }
                }
                if form.rise.is_none() {
                    b.sweep(Mat::STEEL, a, z, &[P(mid - 0.16, h + rise + 0.13), P(mid, h + rise + 0.04), P(mid + 0.16, h + rise + 0.13)], 0xd6d7d3, 1., 3.2);
                }
            }
            Ceiling::Raised | Ceiling::Vault => {
                let vault = ceiling == Ceiling::Vault;
                let half = (q - l) / 2.;
                let flat = if vault { 0. } else { half * 0.34 };
                let top = form.rise.unwrap_or(js::min(1.35, half * 0.92));
                // Hidden tubes behind the lip wash the curve from below. Neither
                // runs on across the stairs, where the lip would bear a walker.
                for (o, e) in sides {
                    if form.rise.is_some() {
                        // A shallow vault without hidden tubes only has a slim trim.
                        let trim = [P3(e + o * 0.06, h - 0.004, 1.02), P3(e - o * 0.03, h - 0.03, 1.02), P3(e - o * 0.03, h + 0.06, 1.02)];
                        lay_by(&trim, panel, Mat::BASE, 4.2);
                    } else {
                        let lip = [P3(e, h, 0.9), P(e - o * 0.02, h - 0.09), P(e - o * 0.34, h - 0.05), P(e - o * 0.34, h + 0.14)];
                        lay_by(&lip, color(if vault { 0x8b8a86 } else { 0xb1ada4 }), Mat::STEEL, 3.2);
                        let tube = [P(e - o * 0.12, h + 0.12), P(e - o * 0.3, h + 0.12)];
                        lay_by(&tube, color(if vault { 0xfff1d6 } else { 0xffe58c }), Mat::STRIP, 3.2);
                    }
                }
                let points: Vec<_> = (0..=16)
                    .map(|i| {
                        let u = i as f64 / 8. - 1.;
                        let x = js::abs(u);
                        let reach = x * half;
                        let rise = if reach <= flat {
                            1.
                        } else {
                            js::sqrt(js::max(0., 1. - js::pow((reach - flat) / (half - flat), 2.)))
                        };
                        P3(mid + u * half, h + 0.05 + top * rise, if vault { 0.75 + 0.55 * x } else { 0.95 + 0.75 * x })
                    })
                    .collect();
                if form.wash {
                    lay(&points, color(0xd3d5d4), Mat::STRIP);
                } else {
                    plane(&points, inner);
                }
                seams(&points, if vault { 1.4 } else { 2.8 });
                if let Some(arches) = form.arches.filter(|_| vault) {
                    let arch: Vec<_> = points.iter().map(|p| P3(p[0], p[1] - 0.004, p[2])).collect();
                    for d in js::upto(a + 0.7, z - 0.7, 1.4) {
                        if !points.iter().any(|p| in_well(d, p[0], 0.)) {
                            b.sweep(Mat::BASE, d - 0.35, d + 0.35, &arch, arches, 1., 3.2);
                        }
                    }
                }
                // Square panels: joints also follow the platform on a shallow vault.
                if form.squares {
                    for i in 1..10 {
                        let u = i as f64 / 5. - 1.;
                        let x = mid + u * half;
                        let rise = h + 0.044 + top * js::sqrt(js::max(0., 1. - u * u));
                        along(x, &[P(x - 0.012, rise), P(x + 0.012, rise)]);
                    }
                }
                if form.curve_lamps && vault {
                    // Bows of tubes across the vault with round lamps between them.
                    let bow: Vec<_> = points[4..=12].iter().map(|p| P(p[0], p[1] - 0.02)).collect();
                    lamps(5.6, &|d| {
                        if !in_well(d, mid, 0.7) {
                            b.sweep(Mat::LAMP, d - 0.07, d + 0.07, &bow, COOL, 1., 3.2);
                        }
                        // The outer ones are well down the vault (41223, 41224, 41226).
                        for p in [points[3], points[8], points[13]] {
                            if d + 2.8 < z - 1. && !in_well(d + 2.8, p[0], 0.2) {
                                b.pole(Mat::LAMP, d + 2.8, p[0], p[1] - 0.03, 0.09, 0.03, COOL);
                            }
                        }
                    });
                }
                if vault {
                    lamps(2.8, &|d| {
                        for x in [(left + l) / 2. + 0.5, (right + q) / 2. - 0.5] {
                            b.box_(Mat::LAMP, d, x, h - 0.012, 0.24, 0.03, 1.22, COOL);
                        }
                    });
                } else {
                    lamps(2.8, &|d| {
                        for x in [left + 1.5, l - 0.38, q + 0.38, right - 1.5] {
                            b.pole(Mat::LAMP, d, x, h - 0.008, 0.13, 0.03, CASING);
                            b.pole(Mat::LAMP, d, x, h - 0.02, 0.1, 0.025, 0xfff8ea);
                        }
                        for x in [mid - 0.42, mid + 0.42] {
                            b.pole(Mat::LAMP, d + 1.4, x, h + top + 0.035, 0.07, 0.025, 0xfff3cf);
                        }
                    });
                }
                // Pairs of louvres lie in the slopes of the vault at Dongmyo (#24541).
                if vault && form.vents == Some(Vents::Square) {
                    let on = |u: f64, low: f64| P(mid + u * half, h + 0.05 + top * js::sqrt(1. - u * u) - low);
                    let wide = 0.36 / half;
                    for u in [-0.5, 0.5] {
                        lamps(5.6, &|o| {
                            for d in [o + 1., o + 1.9] {
                                if d > z - 0.6 || in_well(d, mid + u * half, 0.7) {
                                    continue;
                                }
                                b.sweep(Mat::BASE, d - 0.31, d + 0.31, &[on(u - wide, 0.012), on(u + wide, 0.012)], 0xd3d1cb, 1., 4.2);
                                for i in [-2., -1., 0., 1., 2.] {
                                    let at = d + i * 0.105;
                                    b.sweep(Mat::BASE, at - 0.025, at + 0.025, &[on(u - wide * 0.86, 0.018), on(u + wide * 0.86, 0.018)], 0x55534f, 1., 4.2);
                                }
                            }
                        });
                    }
                }
                if form.domes {
                    lamps(5.6, &|d| {
                        if !in_well(d, mid, 0.7) {
                            b.pole(Mat::STEEL, d, mid, h + 0.05 + top - 0.01, 0.12, 0.03, 0xc9c7c1);
                            b.pole(Mat::LAMP, d, mid, h + 0.05 + top - 0.045, 0.075, 0.05, 0xfff6e4);
                        }
                    });
                }
                if form.lamps == Some(Lamps::Cone) {
                    for d in js::upto(r.d - js::floor((r.d - a - 6.) / 16.8) * 16.8 + 8.4, z - 3., 16.8) {
                        shade(b, d, mid, h + 0.02);
                    }
                }
            }
            _ => {
                // The middle soffit hangs lower and rolls up into the aisles.
                let low = h - 0.12;
                let mut points = vec![P(left + 0.05, h + 0.32)];
                for (o, e) in sides {
                    let curve = (0..=8).map(|i| {
                        let t = PI / 2. * i as f64 / 8.;
                        P3(e + o * (1.05 * js::cos(t)), low + 0.44 * (1. - js::sin(t)), 1.05 - 0.35 * js::sin(t))
                    });
                    if o < 0. { points.extend(curve) } else { points.extend(curve.rev()) }
                }
                points.push(P(right - 0.05, h + 0.32));
                plane(&points, panel);
                seams(&points, 1.4);
                let row: &[f64] = if r.row { &[l + 0.3, q - 0.3] } else { &[mid] };
                for &x in row {
                    lamps(2.8, &|d| b.box_(Mat::LAMP, d, x, low - 0.015, 0.24, 0.03, 1.5, COOL));
                }
            }
        }
    }
}

/// Large cone hung in the raised bay, matt grey outside, crimson inside.
fn shade(b: &Batch, d: f64, x: f64, y: f64) {
    let n = 24.;
    let top = y + 1.02;
    let at = |t: f64, r: f64, h: f64| b.coord(d + r * js::cos(t), x + r * js::sin(t), h);
    for i in js::upto(0., n, 1.) {
        let t = 2. * PI * i / n;
        let u = 2. * PI * (i + 1.) / n;
        let g = 0.55 + 0.12 * js::cos(t - 1.);
        b.quad(Mat::BASE, at(t, 0.98, y), at(u, 0.98, y), at(u, 0.5, top), at(t, 0.5, top), rgb(g, g * 0.95, g * 0.86), 1.);
        b.quad(Mat::LIGHT, at(t, 0.9, y + 0.03), at(u, 0.9, y + 0.03), at(u, 0.3, y + 0.32), at(t, 0.3, y + 0.32), 0xb3243c, 1.);
        b.quad(Mat::BASE, at(t, 0.98, y), at(u, 0.98, y), at(u, 0.9, y + 0.03), at(t, 0.9, y + 0.03), 0xd8d3c6, 1.);
    }
    b.pole(Mat::LAMP, d, x, y + 0.3, 0.3, 0.04, 0xffd9c8);
    b.pole(Mat::STEEL, d, x, top + 0.2, 0.02, 0.4, 0x8a8c8b);
}

/// Joints counted from the station. Far down a line the repeats run out of
/// digits and straight joints fray.
fn from_station(centre: f64, pitch: f64) -> Sweep<'static> {
    Sweep { uv_origin: js::round(centre / pitch) * pitch, ..Default::default() }
}

/// 벽 아래의 돌이 시작하는 높이와, 그 위에 얹힌 어두운 띠의 높이. 띠의 높이는 47899와 47902에서 어림했다.
pub const DADO_FOOT: f64 = 0.1;
pub const DADO_BAND: f64 = 0.06;
/// Stone base along the wall, up to a handrail. Name boards sit above it.
#[allow(clippy::too_many_arguments)]
pub fn form_dado(b: &Batch, form: &Form, a: f64, z: f64, x: f64, s: f64, f: f64, tile: u32, centre: f64) {
    // 경찰병원의 휜 판은 승강장이 좁은 곳에만 있고(18762) 계단 둘레의 깊은 곳은 벽이 곧다(28548).
    let deep = |[from, _]: [f64; 2]| if s > 0. { a < centre + from - 0.01 } else { z > centre - from + 0.01 };
    if form.bow && !form.jut.is_some_and(deep) {
        // The panels stand forward at the floor, lean back to the wall at the
        // height of the lettering and close over the aisle below hidden tubes.
        let bow = [[0.12, 0.34], [0.4, 0.16], [0.8, 0.06], [1.35, 0.03], [1.95, 0.06], [2.25, 0.17], [2.55, 0.33], [2.9, 0.6]];
        let line = |o: f64| -> Vec<_> {
            bow.iter().enumerate().map(|(i, [h, q])| P3(x + s * (q + o), f + h, 0.72 + 0.05 * i as f64)).collect()
        };
        let wall = Wall::Panel;
        b.sweep_with(wall.material(), a, z, &line(0.), tile, wall.pitch(), 1.6, from_station(centre, wall.pitch()));
        b.sweep(Mat::RUBBER, a, z, &[P(x + s * 0.36, f), P(x + s * 0.36, f + 0.12), P(x + s * 0.3, f + 0.13)], 0x2b2c2e, 1., 3.2);
        b.sweep(Mat::STRIP, a, z, &[P(x + s * 0.58, f + 2.91), P(x + s * 0.3, f + form.height - 0.04)], 0xf4f7ff, 1., 3.2);
        if form.jut.is_some() {
            // 벽이 앞으로 나온 자리에서는 판의 옆이 보인다. 판과 벽 사이를 막는다.
            let d = if s > 0. { a } else { z };
            let side: Vec<[f64; 2]> = [[0., 0.36]].into_iter().chain(bow).chain([[form.height - 0.04, 0.3]]).collect();
            for p in side.windows(2) {
                let [[lo, u], [hi, v]] = [p[0], p[1]];
                b.quad(wall.material(), b.coord(d, x, f + hi), b.coord(d, x, f + lo), b.coord(d, x + s * u, f + lo), b.coord(d, x + s * v, f + hi), tint(tile, 0.9), wall.pitch());
            }
        }
        // A ring of dark marble closes every fourth bay.
        for d in js::upto(centre - js::floor((centre - a - 9.4) / 18.8) * 18.8 - 9.4, z - 0.3, 18.8) {
            if d > a + 0.3 {
                b.sweep(Mat::GRANITE, d - 0.19, d + 0.19, &line(0.012), 0x6d7073, 1.2, 0.38);
            }
        }
    }
    // Tiles above the line-coloured band can differ from those below it.
    if let Some(upper) = form.upper {
        let wall = Wall::Square;
        let face = [P(x + s * 0.006, 3.23), P(x + s * 0.006, f + form.height + 0.4)];
        b.sweep_with(wall.material(), a, z, &face, upper, wall.pitch(), 1.6, from_station(centre, wall.pitch()));
    }
    if let Some(ribs) = form.ribs {
        ribbed_wall(b, a, z, x, s, f, form.height, ribs);
    }
    let Some(dado) = form.dado else { return };
    let h = f + form.dado_height;
    b.sweep(form.dado_stone.material(), a, z, &[P(x + s * 0.016, f + DADO_FOOT), P(x + s * 0.016, h)], dado, form.dado_stone.pitch(), 3.2);
    if let Some(band) = form.dado_band.filter(|_| !WEB_LOOK) {
        b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.018, h), P(x + s * 0.018, h + DADO_BAND)], band, 1., 3.2);
        return;
    }
    b.sweep(Mat::STEEL, a, z, &[P(x + s * 0.012, h), P(x + s * 0.045, h + 0.012), P(x + s * 0.012, h + 0.03)], 0x8d9091, 1., 3.2);
}

/// Usual balustrades of an escalator.
pub const GREEN_SIDE: Side = Side::Tint(0x4f8f72);
/// 계단 대신 놓인 이동계단의 옆판. 하남시청(18783, 42814, 44441), 경찰병원(32076, 41438, 41439), 오금(41628, 46962)에서는
/// 유리다. 가락시장(20115), 진접(29575, 31453), 별내별가람(32443)은 사진이 흐려 가리지 못했다.
pub fn belt_side(line: &str, stop: &str) -> Side {
    if !WEB_LOOK && matches!((line, stop), ("K3", "351" | "352") | ("K5", "557")) { Side::Glass(0xa3babc) } else { BRUSHED }
}
/// Lane of one escalator with its balustrades.
pub const LIFT_WIDTH: f64 = 1.3;
/// A stopped escalator on the slope of the stairs beside it. The treads are
/// narrower than a flight of stairs, which keeps passengers on the stairs.
pub fn escalator(b: &Batch, d: f64, x: f64, f: f64, count: usize, side: Side) {
    let (run, rise, steps) = (0.292, 0.157, count as f64);
    for j in js::upto(0., steps, 1.) {
        let top = f + (j + 1.) * rise;
        b.box_(Mat::RUBBER, d + j * run, x, top - 0.2, 0.94, 0.4, run + 0.002, 0x2b2d30);
    }
    let climb = Climb { b, d: d - run / 2., way: 1., f, steps, run, rise, drift: 0., crest: false };
    climb.treads(x, 0.94);
    climb.plate(x, 0.98);
    for o in [-1., 1.] {
        climb.side(x + o * (LIFT_WIDTH / 2. - 0.09), side);
    }
    climb.notice(x + LIFT_WIDTH / 2. - 0.09);
}
/// What closes the sides of a flight in place of the tiled shaft. `side` is that of escalators.
#[allow(clippy::too_many_arguments)]
pub fn flight_sides(b: &Batch, kind: Flight, d: f64, x: f64, f: f64, count: usize, width: f64, side: Side) {
    let steps = count as f64;
    let (run, rise) = (0.292, 0.157);
    let length = js::hypot(&[run, rise]) * steps;
    let angle = js::atan(rise / run);
    let mid = d + steps * run / 2.;
    let h = f + steps * rise / 2.;
    if matches!(kind, Flight::Lift | Flight::Pair) {
        let (broad, lanes) = if kind == Flight::Pair { (LIFT_WIDTH * 2. - 0.1, &[-0.5, 0.5][..]) } else { (1.2, &[0.][..]) };
        for o in lanes {
            escalator(b, d, x + o * LIFT_WIDTH, f, count, side);
        }
        let lanes: Vec<f64> = lanes.iter().map(|o| x + o * LIFT_WIDTH).collect();
        super::escalator_gates::usual(b, d - run / 2., f, &lanes, LIFT_WIDTH / 2. - 0.09);
        // The truss is boxed in down to the floor.
        b.box_r(Mat::STEEL, mid, x, h - 0.5, broad, 0.5, length, 0xa9acac, 0., angle, 0.);
        for j in js::upto(4., steps, 2.) {
            b.box_(Mat::PAINT, d + (j + 0.5) * run, x, f + (j * rise - 0.6) / 2., broad - 0.04, js::max(0.02, j * rise - 0.6), run * 2., 0xb9b8b3);
        }
        return;
    }
    for o in [-1., 1.] {
        let q = x + o * (width / 2. - 0.02);
        if kind == Flight::Stone {
            b.box_r(Mat::CEMENT, mid, q, h + 0.28, 0.2, 0.86, length, 0x9d9b96, 0., angle, 0.);
            b.box_r(Mat::CEMENT, mid, q, h + 0.74, 0.26, 0.07, length + 0.1, 0xb3b1ab, 0., angle, 0.);
            b.box_(Mat::CEMENT, d - 0.2, q, f + 0.5, 0.3, 1., 0.34, 0xa5a39e);
            continue;
        }
        for j in js::through(0., steps, 5.) {
            b.pole(Mat::STEEL, d + j * run, q, f + j * rise + 0.52, 0.022, 0.92, 0xc4c6c4);
        }
        if kind == Flight::Open {
            for e in [0.3, 0.46, 0.62, 0.78] {
                b.rod(Mat::STEEL, b.coord(d, q, f + e), b.coord(d + steps * run, q, f + steps * rise + e), 0.012, 0xb9bbba, 0.);
            }
        } else {
            for j in js::upto(0., steps, 5.) {
                let k = js::min(steps, j + 5.);
                let at = |i: f64, up: f64| b.coord(d + i * run, q, f + i * rise + up);
                b.quad(Mat::GLASS, at(j, 0.9), at(j, 0.14), at(k, 0.14), at(k, 0.9), 0xc9dcd8, 1.);
            }
        }
    }
}
/// Where the hall round the stairs of a divided island begins and ends, from
/// the foot of the stairs. Estimated from photographs of Sinjung-dong.
pub const APART_HALL: [f64; 2] = [-14.5, 20.5];
/// The walls of such an island. Each looks out to its own road.
pub fn apart_runs(depth: f64, [left, right]: [f64; 2], [a, z]: [f64; 2], stairs: f64) -> [WallRun; 4] {
    let [from, to] = APART_HALL.map(|o| stairs + o);
    let run = |x, s, a, z| WallRun { x, s, a, z };
    let (near, far) = (left + depth, right - depth);
    [run(near, -1., a, from), run(near, -1., to, z), run(far, 1., a, from), run(far, 1., to, z)]
}
/// A stretch of wall: lateral position, side of the room, start and end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallRun {
    pub x: f64,
    pub s: f64,
    pub a: f64,
    pub z: f64,
}
/// One wall in stretches of equal depth. The far wall belongs to the other
/// direction, so its step lies at the opposite end of the station.
pub fn wall_runs(form: Option<&Form>, a: f64, z: f64, d: f64, x: f64, s: f64, dir: Option<f64>) -> Vec<WallRun> {
    if let Some(WideHall { from, to, rear, .. }) = hall_at(form, d, x, s, dir) {
        return vec![WallRun { x, s, a, z: from }, WallRun { x: rear, s, a: from, z: to }, WallRun { x, s, a: to, z }];
    }
    let Some(([from, depth], width)) = form.and_then(|p| p.jut.zip(p.width)) else {
        return vec![WallRun { x, s, a, z }];
    };
    let at = d + s * from;
    let face = x + s * (width - depth);
    let (first, last) = if s > 0. { (x, face) } else { (face, x) };
    vec![WallRun { x: first, s, a, z: at }, WallRun { x: last, s, a: at, z }]
}
/// The tiled end where the wall steps forward.
#[allow(clippy::too_many_arguments)]
pub fn form_step(b: &Batch, form: &Form, d: f64, x: f64, s: f64, f: f64, top: f64, key: Mat, tile: f64, shade: u32) {
    let Some(([from, depth], width)) = form.jut.zip(form.width) else { return };
    let at = d + s * from;
    let face = x + s * (width - depth);
    let near = at - s * form.slant;
    let point = |u: f64, h: f64| b.coord(if u == x { near } else { at }, u, h);
    // The courses run upwards in the texture, as on the wall itself.
    for (lo, hi, k) in [(-0.36, 0.86, 0.36), (0.86, 1.8, 0.74), (1.8, top, 0.95)] {
        b.quad(key, point(x, hi), point(x, lo), point(face, lo), point(face, hi), tint(shade, k), tile);
    }
    if form.slant > 0. {
        let (foot, skirt) = (|u: f64, h: f64| b.coord(if u == x { near } else { at } - s * 0.012, u, h), f + 0.12);
        b.quad(Mat::BASE, foot(x, skirt), foot(x, f), foot(face, f), foot(face, skirt), 0x2a2829, 1.);
        return;
    }
    b.box_(Mat::BASE, at - s * 0.006, (x + face) / 2., f + 0.06, js::abs(face - x), 0.12, 0.012, 0x2a2829);
}

/// 계단의 가운데에서 나와 문 쪽으로 꺾는 짧은 유도로. `s`는 승강장에서 문이 있는 쪽의 부호다.
pub fn foot_path(b: &Batch, form: &Form, [left, right]: [f64; 2], f: f64, [foot, axis, span]: [f64; 3], s: f64) {
    let (Some(lane), Some(run)) = (form.lane, form.lane_foot) else { return };
    // A short path leaves the middle of the stairs and turns to the doors.
    let turn = foot - 0.75 - run;
    let door = if s < 0. { right } else { left } + s * 1.02;
    let dirt = *color(lane).multiply_scalar(0.52);
    let bars = [-0.108, -0.036, 0.036, 0.108];
    let strip = |u: f64, v: f64, from: f64, to: f64| b.sweep(Mat::BASE, u, v, &[P(from, f + 0.009), P(to, f + 0.009)], dirt, 1., 4.2);
    let across = |d: f64, from: f64, to: f64| {
        strip(d - 0.15, d + 0.15, from, to);
        for o in bars {
            b.sweep(Mat::BASE, d + o - 0.022, d + o + 0.022, &[P(from, f + 0.014), P(to, f + 0.014)], lane, 1., 4.2);
        }
    };
    across(foot - 0.6, axis - span / 2. + 0.1, axis + span / 2. - 0.1);
    strip(turn + 0.15, foot - 0.75, axis - 0.15, axis + 0.15);
    for o in bars {
        b.sweep(Mat::BASE, turn + 0.15, foot - 0.75, &[P(axis + o - 0.022, f + 0.014), P(axis + o + 0.022, f + 0.014)], lane, 1., 4.2);
    }
    across(turn, js::min(door, axis - 0.15), js::max(door, axis + 0.15));
}
/// Patterned stones or two bands of coloured stone, laid over the paving.
/// `stairs` holds the distance of the foot, the lateral position and the width.
#[allow(clippy::too_many_arguments)]
pub fn form_floor(b: &Batch, form: &Form, a: f64, z: f64, [left, right]: [f64; 2], f: f64, inset: [f64; 2], stairs: Option<[f64; 3]>, posts: Option<[f64; 2]>, centre: f64) {
    let (lo, hi) = (left + inset[0], right - inset[1]);
    if let Some(stripe) = form.stripe.filter(|_| form.floor == Some(Floor::Clay)) {
        // White joints beside both rows of columns and across at each bay.
        for x in [left + 1.95, right - 1.95] {
            b.sweep(PAVING, a, z, &[P(x - 0.06, f + 0.0085), P(x + 0.06, f + 0.0085)], stripe, PAVING_PITCH, 1.55);
        }
        for d in js::upto(a + 1.55, z - 0.5, 3.1) {
            b.sweep(PAVING, d - 0.05, d + 0.05, &[P(lo, f + 0.0093), P(hi, f + 0.0093)], stripe, PAVING_PITCH, 1.55);
        }
    } else if let Some(stripe) = form.stripe {
        for t in [0.36, 0.66] {
            let x = left + (right - left) * t;
            let band = [P(x - 0.2, f + 0.004), P(x + 0.2, f + 0.004)];
            b.sweep_with(PAVING, a, z, &band, stripe, PAVING_PITCH, 1.55, from_station(centre, PAVING_PITCH));
        }
    }
    // One dark course beside the columns, along each row of doors.
    if let Some(edging) = form.edging {
        for (x, s, inset) in [(left, 1., inset[0]), (right, -1., inset[1])] {
            if inset >= 1. {
                b.sweep(PAVING, a, z, &[P(x + s * 1.76, f + 0.004), P(x + s * 2.12, f + 0.004)], edging, PAVING_PITCH, 1.55);
            }
        }
    }
    if let Some((width, tone)) = form.heart {
        let (x, half) = ((left + right) / 2., width / 2.);
        let line = [P(x - half, f + 0.003), P(x + half, f + 0.003)];
        b.sweep_with(PAVING, a, z, &line, tone, PAVING_PITCH, 1.55, from_station(centre, PAVING_PITCH));
    }
    if let Some(kerb) = form.kerb {
        for (x, s, inset) in [(left, 1., inset[0]), (right, -1., inset[1])] {
            let (near, far) = (x + s * 0.08, x + s * 0.48);
            if inset >= 1. {
                let line = [P(js::min(near, far), f + 0.004), P(js::max(near, far), f + 0.004)];
                b.sweep(PAVING, a, z, &line, kerb, PAVING_PITCH, 1.55);
            }
        }
    }
    // Guiding slabs for the blind, offset from the middle of the platform. On a
    // platform with a wall the offset runs towards the wall. Older stations
    // keep pale slabs instead of yellow ones.
    let trail = form.trail_to.map_or([a, z], |to| [js::max(a, (a + z) / 2. - to), js::min(z, (a + z) / 2. + to)]);
    for at in form.trail {
        let [a, z] = trail;
        let x = (left + right) / 2. + if inset[0] < 1. { -at } else { *at };
        let half = form.trail_width.unwrap_or(0.3) / 2.;
        let line = [P(x - half, f + 0.009), P(x + half, f + 0.009)];
        match form.trail_tone {
            None => b.sweep(Mat::RIBS, a, z, &line, AGED_YELLOW, 0.3, 3.2),
            Some(tone) if form.trail_width.is_some() => b.sweep(PAVING, a, z, &line, tone, PAVING_PITCH, 1.55),
            Some(tone) if WEB_LOOK => b.sweep(Mat::BASE, a, z, &line, tone, 1., 3.2),
            Some(tone) => {
                // Four raised bars, and a little dirt between them (Cheonho).
                b.sweep(Mat::BASE, a, z, &line, *color(tone).multiply_scalar(0.7), 1., 4.2);
                for o in [-0.108, -0.036, 0.036, 0.108] {
                    b.sweep(Mat::BASE, a, z, &[P(x + o - 0.022, f + 0.014), P(x + o + 0.022, f + 0.014)], tone, 1., 4.2);
                }
            }
        }
    }
    // Short bars of coloured stone in two staggered rows.
    if let Some(bars) = form.bars {
        for (i, d) in js::upto(a + 2., z - 1., 2.4).enumerate() {
            let x = left + (right - left) * if i % 2 == 1 { 0.36 } else { 0.66 };
            b.sweep(PAVING, d - 0.2, d + 0.2, &[P(x - 0.6, f + 0.004), P(x + 0.6, f + 0.004)], bars, PAVING_PITCH, 1.55);
        }
    }
    // Pale studs guide along the platform, down the middle of an island or
    // between the doors and the row of columns.
    if let (Some(_), Some(_), Some(stairs), Some([_, s])) = (form.lane, form.lane_foot, stairs, posts) {
        foot_path(b, form, [left, right], f, stairs, s);
    } else if let Some(lane) = form.lane {
        let paths = match (posts, form.lane_sides) {
            (Some([x, s]), _) => vec![x - s * form.lane_gap],
            (None, Some(side)) => vec![left + side, right - side],
            (None, None) => vec![(lo + hi) / 2. + form.lane_beside.unwrap_or(0.)],
        };
        // The path ends where the wall steps forward, unless photographs show it
        // go on.
        let (mut from, mut to) = (a, z);
        if let (Some(jut), Some([foot, ..]), Some([_, s]), false) = (form.jut, stairs, posts, form.lane_on) {
            let step = foot + 9.5 - s * jut[0];
            if s > 0. {
                from = js::max(a, step);
            } else {
                to = js::min(z, step);
            }
        }
        // Nor does it go on beside the rooms of a divided island.
        if let (Some(_), Some([foot, ..]), None) = (form.apart, stairs, posts) {
            (from, to) = (js::max(a, foot + APART_HALL[0]), js::min(z, foot + APART_HALL[1]));
        }
        for x in paths {
            if from >= to {
                break;
            }
            // It breaks off at stairs that stand in its way.
            let parts = match stairs {
                Some([foot, ..]) if form.lane_beside.is_some() => {
                    let end = js::min(z - 1.8, foot - 1.4);
                    if a + 1.8 < end { vec![[a + 1.8, end]] } else { vec![] }
                }
                Some([foot, axis, width]) if js::abs(x - axis) < width / 2. + 0.25 => vec![[from, js::min(to, foot - 1.4)], [js::max(from, foot + 10.2), to]],
                _ => vec![[from, to]],
            };
            for [from, to] in parts {
                // Four raised bars to each tile, with dirt between them.
                let dirt = *color(lane).multiply_scalar(0.52);
                b.sweep(Mat::BASE, from, to, &[P(x - 0.15, f + 0.009), P(x + 0.15, f + 0.009)], dirt, 1., 4.2);
                for o in [-0.108, -0.036, 0.036, 0.108] {
                    b.sweep(Mat::BASE, from, to, &[P(x + o - 0.022, f + 0.014), P(x + o + 0.022, f + 0.014)], lane, 1., 4.2);
                }
            }
        }
    }
    // Dark stone courses across the platform on the later extensions.
    // At Misa they come in pairs.
    if let Some(cross) = form.cross {
        let half = form.cross_width / 2.;
        // At the 6.2 m of the columns they run through the feet, as at Gongdeok
        // (#3759, #28019, #4198).
        let first = if form.cross_pitch == 6.2 {
            centre - js::floor((centre - a - 1.) / 6.2) * 6.2
        } else {
            a + form.cross_pitch / 2.
        };
        for d in js::upto(first, z - 1., form.cross_pitch) {
            for d in [Some(0.), form.cross_gap].into_iter().flatten().map(|o| d + o).filter(|d| d + half < z) {
                b.sweep(PAVING, d - half, d + half, &[P(lo, f + 0.007), P(hi, f + 0.007)], cross, PAVING_PITCH, 1.55);
            }
        }
    }
    courses(b, form, a, z, lo, hi, f);
    // Grey slabs barred with black lead up to the aisle side of the stairs.
    if let (Some(ladder), Some([foot, x, width]), Some([_, s])) = (form.ladder, stairs, posts) {
        if x > left && x < right {
            let start = js::max(a + 1., foot - 9.6);
            let end = foot - 1.4;
            let e = x - s * width / 2.;
            let w = js::min(1.6, width);
            let mid = e + s * w / 2.;
            b.sweep(PAVING, start, end, &[P(mid - w / 2., f + 0.008), P(mid + w / 2., f + 0.008)], ladder, PAVING_PITCH, 1.55);
            let mut d = end - 0.15;
            while d > start {
                b.box_(Mat::GRANITE, d, mid, f - 0.0007, w, 0.02, 0.3, 0x3a3a3e);
                d -= 1.5;
            }
        }
    }
    // Broad dark slabs lie across the row of columns, three to each bay.
    // They reach further on the wall side. The widths are estimates.
    if let (Some(slabs), Some([x, s])) = (form.slabs, posts) {
        let (u, v) = (x - s * 0.62, x + s * 1.25);
        let (u, v) = (js::max(lo, js::min(u, v)), js::min(hi, js::max(u, v)));
        let (mid, pitch) = ((a + z) / 2., 6.2 / 3.);
        for i in js::range(js::ceil((a + 0.5 - mid) / pitch), f64::INFINITY).take_while(|i| mid + i * pitch < z - 0.5) {
            b.box_(Mat::GRANITE, mid + i * pitch, (u + v) / 2., f - 0.0007, v - u, 0.02, pitch * 0.5, slabs);
        }
    }
    stones(b, form, a, z, [left, right], f, inset);
    match form.floor {
        None => {}
        Some(Floor::Grid) => {
            // Black stone lines frame squares of pale paving.
            let (dark, step) = form.lines.map_or((0x2f2c2c, 2.4), |lines| (lines, 1.5));
            let w = 0.09;
            let n = js::max(1., js::round((hi - lo) / step));
            for i in js::range_to(0., n) {
                let x = js::min(hi - w, js::max(lo + w, lo + (hi - lo) * i / n));
                b.sweep(PAVING, a, z, &[P(x - w, f + 0.005), P(x + w, f + 0.005)], dark, PAVING_PITCH, 1.55);
            }
            for d in js::upto(a + step, z, step) {
                b.sweep(PAVING, d - w, d + w, &[P(lo, f + 0.007), P(hi, f + 0.007)], dark, PAVING_PITCH, 1.55);
            }
        }
        Some(Floor::Fan) => super::ring_floor::lay(b, [a, z], [lo, hi], (left + right) / 2., f, centre),
        Some(Floor::Spot) => {
            // Both halves count from the middle, one black row at the station's centre.
            let mid = (left + right) / 2.;
            for (from, to, u_start) in [(lo, mid, SPOT_TURN - (mid - lo)), (mid, hi, 0.)] {
                let half = [P(from, f + 0.006), P(to, f + 0.006)];
                let laid = Sweep { uv_origin: centre + 0.3, u_start, ..Default::default() };
                b.sweep_with(Floor::Spot.material(), a, z, &half, 0xffffff, SPOT_PITCH, 1.55, laid);
            }
        }
        Some(kind) => {
            let floor = [P(lo, f + 0.006), P3((left + right) / 2., f + 0.006, 1.1), P(hi, f + 0.006)];
            let polished = match kind {
                Floor::Marble => Some(0xd8d2cb),
                Floor::Folded => Some(0xf0eeea),
                Floor::Speckle => Some(form.stone.unwrap_or(0xcfc8bb)),
                _ => None,
            };
            if let Some(stone) = polished {
                b.sweep(kind.material(), a, z, &floor, stone, kind.pitch(), 1.55);
            } else {
                b.sweep_with(kind.material(), a, z, &floor, 0xffffff, kind.pitch(), 1.55, from_station(centre, kind.pitch()));
            }
        }
    }
}

/// A coloured course follows the platform and others cross it. With studs
/// the courses run in pairs, and polished squares mark where they meet.
fn courses(b: &Batch, form: &Form, a: f64, z: f64, lo: f64, hi: f64, f: f64) {
    let stations = || js::upto(a + 4.6, z - 2., 8.4);
    let mid = (lo + hi) / 2.;
    let Some(course) = form.course else {
        let Some(stud) = form.stud else { return };
        if form.stud_rows {
            for (d, side) in js::upto(a + 2.4, z - 1., 2.4).zip([-0.6, 0.6].into_iter().cycle()) {
                b.box_(Mat::GRANITE, d, mid + side, f - 0.0007, 0.6, 0.02, 0.6, stud);
            }
            return;
        }
        for d in stations() {
            for u in [-0.6, 0.6] {
                for v in [-0.6, 0.6] {
                    b.box_(Mat::GRANITE, d + u, mid + v, f - 0.0007, 0.4, 0.02, 0.4, stud);
                }
            }
        }
        return;
    };
    let (w, pair) = if form.stud.is_some() { (0.17, &[-0.52, 0.52][..]) } else { (0.2, &[0.][..]) };
    for x in pair {
        b.sweep(PAVING, a, z, &[P(mid + x - w, f + 0.006), P(mid + x + w, f + 0.006)], course, PAVING_PITCH, 1.55);
    }
    for d in stations() {
        for o in pair {
            b.sweep(PAVING, d + o - w, d + o + w, &[P(lo, f + 0.0078), P(hi, f + 0.0078)], course, PAVING_PITCH, 1.55);
            if let Some(stud) = form.stud {
                for x in pair {
                    b.box_(Mat::GRANITE, d + o, mid + x, f - 0.0007, 2. * w, 0.02, 2. * w, stud);
                }
            }
        }
    }
}

/// Wall across the tracks from an island: coloured foot, joints of the
/// panels, and the lining that leans over the track above the name band.
#[allow(clippy::too_many_arguments)]
pub fn form_outer(b: &Batch, form: &Form, a: f64, z: f64, x: f64, s: f64, f: f64, y: f64, tile: u32) {
    if let Some(skirt) = form.skirt {
        b.sweep(Mat::BASE, a, z, &[P3(x + s * 0.006, -0.36, 0.5), P(x + s * 0.006, 0.3), P(x + s * 0.006, f + 0.72)], skirt, 1., 1.6);
    }
    let Some(outer) = form.outer else { return };
    let face = x + s * 0.009;
    let joint = 0x4e4d4a;
    let spring = 3.72;
    let top = match outer {
        Outer::Lines => {
            for h in js::upto(0.45, y - 0.2, 0.32) {
                if h < 3.2 || h > 3.55 {
                    b.sweep(Mat::BASE, a, z, &[P(face, h), P(face, h + 0.014)], joint, 1., 8.);
                }
            }
            return;
        }
        Outer::Curve => {
            let top: Vec<_> = (0..=5)
                .map(|i| {
                    let t = PI / 2. * i as f64 / 5.;
                    P3(x + s * (0.004 + 0.95 * (1. - js::cos(t))), spring + (y - spring) * js::sin(t), 0.62 - 0.24 * js::sin(t))
                })
                .collect();
            b.sweep(Mat::BASE, a, z, &top, form.outer_top.unwrap_or(tile), 1., 4.2);
            top
        }
        Outer::Joints => vec![P(x, spring), P(x, y)],
    };
    let top: Vec<_> = top.iter().map(|p| P(p[0] + s * 0.006, p[1])).collect();
    for d in js::upto(a + 1.2, z, 1.4) {
        b.sweep(Mat::BASE, d - 0.007, d + 0.007, &[P(face, 0.3), P(face, 3.26)], joint, 1., 3.2);
        b.sweep(Mat::BASE, d - 0.007, d + 0.007, &top, 0x2f2e2c, 1., 3.2);
    }
}

/// At Ahyeon a boarded wall with three green bands closes the gap.
fn dividing_wall(b: &Batch, tone: u32, green: u32, a: f64, z: f64, x: f64, top: f64) {
    let high = top + 0.4;
    let side = |s: f64| [P3(x + s * 0.15, -0.41, 0.5), P3(x + s * 0.15, 1.2, 0.8), P(x + s * 0.15, 2.8), P3(x + s * 0.15, high, 0.6)];
    let [near, mut far] = [-1., 1.].map(side);
    far.reverse();
    b.sweep(Mat::BASE, a, z, &[near, far].concat(), tone, 1., 3.2);
    for s in [-1., 1.] {
        let face = x + s * 0.154;
        for (y, h) in [(1.12, 0.2), (2.42, 0.46), (3.74, 0.2)] {
            b.sweep(Mat::BASE, a, z, &[P(face, y), P(face, y + h)], green, 1., 3.2);
        }
        for y in js::upto(0.3, high, 0.3) {
            b.sweep(Mat::BASE, a, z, &[P(face + s * 0.003, y), P(face + s * 0.003, y + 0.016)], 0x55513f, 1., 3.2);
        }
    }
}

/// Size of a square pier: across the tracks, along them, and from one to the next.
///
/// Line 2 has long piers. The round name plates in the cab film gPu-4oOsXZc give
/// the scale at Nakseongdae, Seocho and Mullae, as a circle seen aslant: plates
/// of 1.1 m, piers 1.8 to 2 m long and 5.8 to 6.9 m apart (also Sadang, Seolleung,
/// Jamsilsaenae and Sports Complex). They are about 0.6 m thick, for which the
/// modelled tracks mostly leave no room. Estimates.
pub fn pier_size(line: &str, roundel: bool, gap: f64) -> [f64; 3] {
    if WEB_LOOK || line != "K2" {
        return [0.34, if roundel { 0.96 } else { 0.66 }, 5.6];
    }
    // As far from the middle of each track as the slim piers were at 3.86 m.
    [js::max(0.34, js::min(0.6, gap - 3.52)), 1.85, 6.5]
}

/// Columns standing between the two tracks, slimmer than the real ones
/// because the modelled tracks are only 3.86 m apart.
pub fn form_piers(b: &Batch, form: &Form, a: f64, z: f64, d: f64, gap: f64, top: f64, stop: &Stop) {
    let Some(pier) = form.pier else { return };
    if form.pier_shape == Pier::Wall {
        return dividing_wall(b, pier, form.band.unwrap_or(0x3f7f52), a, z, gap / 2., top);
    }
    // Line 2's piers are wide enough along the track to carry a name plate.
    let [thick, long, pitch] = pier_size(&b.course.line.code, form.roundel, gap);
    let round = form.pier_shape == Pier::Round;
    let pitch = if round { 6.3 } else { pitch };
    let (plate_at, plate) = if WEB_LOOK { (2.5, 0.86) } else { (2., 1.1) };
    let x = gap / 2.;
    let h = top + 0.42;
    b.sweep(Mat::CEMENT, a, z, &[P(x - 0.24, -0.41), P(x - 0.24, -0.2), P(x + 0.24, -0.2), P(x + 0.24, -0.41)], 0x7c7b77, 2., 3.2);
    if let Some(low) = form.pier_wall {
        // Two rows of panels up to the level of the platforms, under a coping.
        b.sweep(Mat::BASE, a, z, &[P(x - 0.13, -0.2), P(x - 0.13, 1.62), P(x + 0.13, 1.62), P(x + 0.13, -0.2)], low, 1., 3.2);
        b.sweep(Mat::STEEL, a, z, &[P(x - 0.17, 1.6), P(x - 0.17, 1.68), P(x + 0.17, 1.68), P(x + 0.17, 1.6)], 0x5d5f60, 1., 3.2);
        for o in [-1., 1.] {
            b.sweep(Mat::STEEL, a, z, &[P(x + o * 0.134, 0.7), P(x + o * 0.134, 0.73)], 0x4d4f50, 1., 3.2);
        }
    }
    for u in js::upto(d + pitch / 2. - js::floor((d + pitch / 2. - a - 1.) / pitch) * pitch, z - 1., pitch) {
        if round {
            b.pole(Mat::BASE, u, x, top - h / 2., 0.17, h, pier);
        } else {
            b.box_(Mat::BASE, u, x, top - h / 2., thick, h, long, pier);
        }
        b.box_(Mat::BASE, u, x, 0.02, if round { 0.352 } else { thick + 0.012 }, 0.44, if round { 0.352 } else { long + 0.012 }, 0x34332f);
        if let Some(low) = form.pier_low {
            b.box_(Mat::BASE, u, x, 0.72, thick + 0.008, 0.96, long + 0.008, low);
        }
        if form.roundel && js::round((u - d) / pitch - 0.5) % 2. == 0. {
            pier_plates(b, stop, u, x, thick / 2., plate_at, plate);
        }
    }
}

/// Wall between the two tracks where each platform has a hall of its own.
/// Panels with pilasters, thin enough to clear both trains.
/// Dark stones and courses beside the doors and along the wall.
fn stones(b: &Batch, form: &Form, a: f64, z: f64, [left, right]: [f64; 2], f: f64, inset: [f64; 2]) {
    let pave = |from: f64, to: f64, [lo, hi]: [f64; 2], h: f64, tone: u32| {
        b.sweep(PAVING, from, to, &[P(lo, f + h), P(hi, f + h)], tone, PAVING_PITCH, 1.55);
    };
    let faces = [(left, 1., inset[0]), (right, -1., inset[1])];
    let doors = || faces.into_iter().filter(|face| face.2 >= 1.);
    let walls = faces.into_iter().filter(|face| face.2 < 1.);
    // One course beside each row of doors, tied by a course between the columns.
    if let Some(lines) = form.door_lines {
        let w = form.door_line_width / 2.;
        for (x, s, _) in doors() {
            pave(a, z, [x + s * 2.3 - w, x + s * 2.3 + w], 0.005, lines);
        }
        let c = (a + z) / 2.;
        for d in js::upto(c + 3.1 - js::floor((c + 2.1 - a) / 6.2) * 6.2, z - 1., 6.2) {
            pave(d - w, d + w, [left + inset[0], right - inset[1]], 0.007, lines);
        }
    }
    if let Some(dots) = form.dots {
        for (x, s, _) in doors() {
            for (i, d) in js::upto(a + 1.6, z - 1., 1.6).enumerate() {
                let at = x + s * if i % 2 == 1 { 2.6 } else { 2.2 };
                pave(d - 0.15, d + 0.15, [at - 0.15, at + 0.15], 0.005, dots);
            }
        }
    }
    if let Some(chequer) = form.chequer {
        for (x, s, _) in walls {
            for (i, d) in js::upto(a + 0.4, z - 0.8, 0.4).enumerate() {
                let at = x + s * if i % 2 == 1 { 0.6 } else { 0.2 };
                pave(d, d + 0.4, [at - 0.2, at + 0.2], 0.005, chequer);
            }
        }
    }
}
pub fn form_between(b: &Batch, form: &Form, a: f64, z: f64, d: f64, gap: f64, top: f64) {
    let Some(tone) = form.between else { return };
    let x = gap / 2.;
    let joint = 0x4b5050;
    for s in [-1., 1.] {
        let (face, near) = (x + s * 0.13, x + s * 0.136);
        b.sweep(Mat::BASE, a, z, &[P3(face, -0.41, 0.5), P3(face, 0.25, 0.7)], 0x3a3d3e, 1., 1.6);
        b.sweep(Mat::BASE, a, z, &[P3(face, 0.25, 0.7), P(face, 2.4), P3(face, 3.55, 0.9), P3(face, top + 0.42, 0.5)], tone, 1., 3.2);
        for y in [1.45, 3.55] {
            b.sweep(Mat::BASE, a, z, &[P(near, y), P(near, y + 0.016)], joint, 1., 8.);
        }
        // The band of the line crosses the pilasters.
        if let Some(band) = form.between_band {
            b.sweep(Mat::BASE, a, z, &[P(x + s * 0.178, 2.05), P(x + s * 0.178, 2.42)], band, 1., 4.2);
        }
        for u in js::upto(d - js::floor((d - a - 1.) / 1.2) * 1.2, z, 1.2) {
            b.sweep(Mat::BASE, u - 0.006, u + 0.006, &[P(near, 0.25), P(near, top)], joint, 1., 3.2);
        }
    }
    for u in js::upto(d + 3. - js::floor((d + 2. - a) / 6.) * 6., z - 1., 6.) {
        b.box_(Mat::BASE, u, x, (top - 0.03) / 2., 0.34, top + 0.79, 0.5, tone);
    }
}

/// Name board of a wall between two platforms.
pub struct SpineBoard<'a> {
    /// Height of its middle.
    pub at: f64,
    pub width: f64,
    pub height: f64,
    pub name: &'a dyn Fn(bool) -> Mat,
}
pub struct Spine<'a> {
    pub a: f64,
    pub z: f64,
    pub d: f64,
    pub f: f64,
    pub y: f64,
    pub near: f64,
    pub far: f64,
    /// Ways through between the two platforms, where the stairs land.
    pub open: Vec<[f64; 2]>,
    /// Height, size and colour.
    pub bands: &'a [(f64, f64, u32)],
    pub board: Option<SpineBoard<'a>>,
}

/// Two platforms in separate tunnels, joined by cross passages. Panelled
/// walls stand back to back between them and bend over into the ceiling.
/// Ewha Womans University, Commons photographs of both platforms.
pub fn form_spine(b: &Batch, tone: u32, r: &Spine) {
    let &Spine { a, z, d: centre, f, y, near, far, .. } = r;
    let top = y + 0.04;
    let radius = 1.25;
    let joint = 0x4b4c4a;
    let mut cuts = r.open.clone();
    js::sort_by(&mut cuts, |p, q| p[0] - q[0]);
    let mut spans = vec![];
    let mut from = a + 2.4;
    for [u, v] in cuts {
        if u - from > 1. {
            spans.push([from, u]);
        }
        from = js::max(from, v);
    }
    if z - 2.4 - from > 1. {
        spans.push([from, z - 2.4]);
    }
    for (s, x) in [(-1., near), (1., far)] {
        let curve: Vec<_> = (0..=8)
            .map(|i| {
                let t = i as f64 * PI / 16.;
                P3(x + s * radius * (1. - js::cos(t)), top - radius + radius * js::sin(t), 1.12 - 0.4 * js::sin(t))
            })
            .collect();
        let mut skin = vec![P3(x, f, 0.5), P3(x, f + 0.9, 0.8), P3(x, f + 1.6, 1.05)];
        skin.extend(&curve);
        let seam: Vec<_> = skin.iter().map(|p| P(p[0] + s * 0.004, p[1] - 0.004)).collect();
        let lime: Vec<_> = skin.iter().map(|p| P3(p[0] + s * 0.003, p[1] - 0.003, p[2])).collect();
        for &[u, v] in &spans {
            b.sweep(Mat::BASE, u, v, &skin, tone, 1., 4.7);
            b.sweep(Mat::PAINT, u, v, &[P(x + s * 0.012, f), P(x + s * 0.012, f + 0.12)], 0x2a2829, 1., 3.2);
            for &(h, size, color) in r.bands {
                if h > f + 0.2 {
                    b.sweep(Mat::PAINT, u, v, &[P(x + s * 0.014, h - size / 2.), P(x + s * 0.014, h + size / 2.)], color, 1., 3.2);
                }
            }
            // Lime panels between the white ones, and an open joint at each.
            let start = centre - js::floor((centre - u) / 1.2) * 1.2;
            let first = js::round((start - centre) / 1.2) as i64;
            for (i, d) in (first..).zip(js::upto(start, v - 0.02, 1.2)) {
                b.sweep(Mat::BASE, d - 0.006, d + 0.006, &seam, joint, 1., 3.2);
                if i.rem_euclid(11) == 4 && d + 1.2 < v {
                    b.sweep(Mat::BASE, d + 0.01, d + 1.19, &lime, 0xb7cd72, 1., 4.7);
                }
            }
            for h in [f + 0.72, f + 1.98] {
                b.sweep(Mat::BASE, u, v, &[P(x + s * 0.005, h), P(x + s * 0.005, h + 0.012)], joint, 1., 3.2);
            }
            // The solid corner over the bend shows at the ways through.
            for d in [u, v] {
                for pair in curve.windows(2) {
                    let [p, q] = [0, 1].map(|i| b.coord(d, pair[i][0], pair[i][1]));
                    let corner = b.coord(d, x, top);
                    b.quad(Mat::BASE, corner, p, q, corner, tone, 1.);
                }
            }
        }
        if let Some(board) = &r.board {
            for d in js::upto(centre - js::floor((centre - a) / 14.1) * 14.1, z, 14.1) {
                let half = board.width / 2. + 0.1;
                if spans.iter().any(|[u, v]| d - half > *u && d + half < *v) {
                    b.face((board.name)(s < 0.), d, x + s * 0.05, board.at, board.width, board.height, s * HALF, WHITE, 0.);
                }
            }
        }
    }
    for &[u, v] in &spans {
        for d in [u, v] {
            b.box_(Mat::BASE, d, (near + far) / 2., (f + top) / 2., far - near, top - f, 0.1, tone);
        }
    }
}

#[cfg(test)]
mod pier_tests {
    use super::*;

    #[test]
    fn long_piers_keep_clear_of_the_trains() {
        for gap in [3.86, 4., 4.3, 5., 8.] {
            let [thick, long, pitch] = pier_size("K2", true, gap);
            // Line 2's cars are 3.12 m wide.
            assert!(gap / 2. - thick / 2. - 0.006 > 1.56 + 0.18, "{gap}: {thick}");
            assert!((0.34..=0.6).contains(&thick) && pitch - long > 4.);
        }
        assert_eq!(pier_size("K3", false, 4.3), [0.34, 0.66, 5.6]);
    }
}

#[cfg(test)]
mod lamp_tests {
    use super::*;

    /// 마주 보는 두 계단 사이에서 천장을 나누어도 등의 줄은 나누지 않은 줄과 같다.
    #[test]
    fn a_parted_ceiling_keeps_its_row_of_lamps() {
        let row = |a: f64, z: f64, whole: Option<[f64; 2]>, step: f64| -> Vec<i64> {
            let [near, far] = lamp_insets(a, z, whole);
            js::upto(-js::floor((-a - near) / step) * step, z - far, step).map(|d| (d * 1000.).round() as i64).collect()
        };
        for middle in [2.2, 3.] {
            for step in [1.4, 2.8, 5.6] {
                let whole = Some([-82., 82.]);
                let parted = [row(-82., middle, whole, step), row(middle, 82., whole, step)].concat();
                assert_eq!(parted, row(-82., 82., None, step), "{middle} {step}");
            }
        }
    }
}

#[cfg(test)]
mod lift_tests {
    use super::*;

    /// 계단 대신 이동계단이 놓인 역 가운데 사진으로 확인한 세 역만 옆판이 유리다(41438, 46962, 18783).
    #[test]
    fn belts_have_glass_sides_where_photographs_show_them() {
        if WEB_LOOK {
            return;
        }
        let belts = FORMS.iter().filter(|(_, form)| matches!(form.flight_kind, Some(Flight::Lift | Flight::Pair)));
        let mut glass: Vec<_> = belts.filter(|((line, stop), _)| matches!(belt_side(line, stop), Side::Glass(_))).map(|(key, _)| *key).collect();
        glass.sort_unstable();
        assert_eq!(glass, [("K3", "351"), ("K3", "352"), ("K5", "557")]);
    }

    /// 경찰병원의 두 승강장에는 디딤계단 없이 이동계단 두 줄이 있다(41439는 오금행, 41438은 대화행). 계단 둘레의 깊이
    /// 7 m는 28548에서 어림했고, 오금 쪽의 휜 벽 앞은 5.3 m로 좁다(18762). 좁아지는 자리는 추정이다.
    /// 벽에서 0.44 m 떨어진 두 줄과 네모 기둥 사이로 한 사람이 지나갈 수 있어야 한다.
    #[test]
    fn the_belts_of_police_hospital_stand_in_pairs_behind_the_posts() {
        // 네모 기둥의 반폭.
        const POST: f64 = 0.48 * 0.8;
        let form = platform_form("K3", "351").unwrap();
        assert!(matches!(form.flight_kind, Some(Flight::Pair)), "두 줄이 아니다");
        let (depth, stairs) = (form.width.unwrap(), form.flight_width.unwrap());
        assert!(stairs > 2. * LIFT_WIDTH - 0.01, "두 줄의 폭 {stairs:.2} m");
        let free = depth - form.flight_gap.unwrap_or(0.44) - stairs - form.row.unwrap_or(2.35) - POST;
        assert!(free >= 0.9, "기둥과 이동계단 사이 {free:.2} m");
        // 두 벽 모두 발치(-9.5 m)부터 계단이 천장을 지나는 데까지는 깊고, 자기 열차의 앞쪽 끝에서 좁아진다.
        for s in [1., -1.] {
            let runs = wall_runs(Some(&form), -98., 98., 0., 0., s, Some(1.));
            let deep = runs.iter().find(|run| run.x == 0.).unwrap();
            assert!(deep.a <= -10. && deep.z >= 10., "{s}: 깊은 벽 {:.1}~{:.1} m", deep.a, deep.z);
            let narrow = runs.iter().find(|run| run.x != 0.).expect("좁아지는 벽");
            assert!((depth - (narrow.x * s) - 5.3).abs() < 1e-9 && (narrow.a + narrow.z) * s > 0., "{s}: 좁은 벽 {narrow:?}");
        }
    }

    /// 천장이 있는 7·8호선의 옆 승강장에서는 이동계단이 계단의 폭을 나눠 쓴다(station.rs의 `stair_width`).
    /// 기둥 줄 뒤가 좁으면 계단의 폭이 0보다 작아지고 이동계단이 벽 속에 선다.
    /// 다른 역에서는 나눠 쓰지 않으므로 표에 적은 폭만 본다.
    #[test]
    fn escalators_leave_room_for_the_steps() {
        const LEAST: f64 = 1.2;
        for ((route, id), form) in FORMS.iter() {
            for width in form.flight_width.into_iter().chain(form.flight.map(|f| f.0)) {
                assert!(width >= LEAST, "{route} {id}: 표의 계단 폭 {width:.2} m");
            }
        }
        let db: serde_json::Value = serde_json::from_slice(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut seen = 0;
        for route in ["K7", "K8"] {
            let line = &db[route];
            let (stops, sections) = (line["stops"].as_array().unwrap(), line["sections"].as_array().unwrap());
            assert_eq!(stops.len(), sections.len());
            for (stop, section) in stops.iter().zip(sections) {
                let id = stop[0].as_str().unwrap();
                // 섬에서는 이동계단이 계단의 폭을 덜지 않는다.
                if matches!(section.as_str().unwrap(), "RPR" | "RPRPR") {
                    continue;
                }
                let Some(form) = platform_form(route, id).filter(|form| form.ceiling.is_some() && form.flight_width.is_none()) else { continue };
                let (lanes, most) = match form.lift {
                    Lifts::None | Lifts::Only => continue,
                    Lifts::Pair => (2., 4.4),
                    Lifts::Beside | Lifts::One => (1., 3.5),
                };
                // 폭이 적히지 않은 승강장은 가장 좁은 계단으로 셈한다.
                let room = form.width.map_or(1.64, |width| (width - form.row.unwrap_or(2.35) - 1.06).clamp(1.64, most));
                let lean = if form.tilt { super::super::lean_wall::LEAN_DEPTH } else { 0. };
                let steps = room + 0.44 + lean - lanes * LIFT_WIDTH;
                assert!(steps >= LEAST, "{route} {id}: 계단 폭 {steps:.2} m");
                seen += 1;
            }
        }
        assert!(seen > 0);
        // 대림의 승강장 가운데 계단은 이동계단이 없는 보통 계단이다(83, 52094). 이동계단 두 줄은 승강장 끝의
        // 다른 계단 옆에 있다(47902).
        assert_eq!(platform_form("K7", "744").unwrap().lift, Lifts::None);
    }
}
