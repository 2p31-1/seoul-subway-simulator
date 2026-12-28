//! src/scene/stations/canopies.ts
use crate::scene::props::placing::platform::{along, away, front, vending};
use super::baegyang_edge;
use super::bridge_hall::deck_reach;
use super::drinks_case::{drinks, spirals};
use super::sangbong::kiosk;
use super::susaek_roof;
use super::undercroft::{croft_bay, croft_hall, undercroft};
use super::unjeong_roof;
use crate::course::{Course, Platform};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::catenary::{supports_on, suspension};
use crate::scene::geometry::*;
use crate::scene::open_concrete::deck as roof_sheet;
use crate::scene::open_station::Apron;
use crate::scene::platform_details::platform_details;
use crate::scene::props::placing::platform::lamps;
use crate::scene::props::placing::platform::machines;
use crate::scene::station_survey::station_survey;
use crate::scene::turnout::platform_end;
use crate::scene::way::{gap_at, siding_at};

const DANGSAN_SKYLIGHT: Mat = mat("dangsan-skylight");
const ROOF_DECK: Mat = mat("roof-deck");

// Distances from the centre line between the two middle tracks: the edge of
// the platform facing it, the far edge, and the row of columns.
#[derive(Clone, Copy)]
struct Edge {
    near: f64,
    far: f64,
    post: f64,
}
#[derive(Clone, Copy, PartialEq)]
enum Rib {
    Beam,
    Truss,
    Tube,
}
/// Drink machines: a red or amber Gyeongchun stand, or a row in these colours.
#[derive(Clone, Copy)]
enum Machines {
    Red,
    Amber,
    Row(&'static [u32]),
}
/// A steel machine beside a cream one.
const STEEL: Option<Machines> = row(&[0xb9bec1, 0xe0dcae]);
const fn row(paint: &'static [u32]) -> Option<Machines> {
    Some(Machines::Row(paint))
}
const RED: Option<Machines> = Some(Machines::Red);
const AMBER: Option<Machines> = Some(Machines::Amber);
#[derive(Clone, Copy)]
enum Shape {
    /// Eave, rise and overhang.
    Barrel(f64, f64, f64),
    /// Heights at the near edge, the columns and the far edge, and overhang.
    Bent(f64, f64, f64, f64),
    /// Edge over the tracks, ridge, eave, overhang and exponent.
    Vaulted(f64, f64, f64, f64, f64),
    /// Lowest over the columns. Bowed beams climb from there to both edges and lie level at
    /// them: heights at the columns and the edges, and overhang.
    Winged(f64, f64, f64),
    Points(fn(Edge) -> Vec<ProfilePoint>),
}
use Shape::*;
pub struct Roof {
    /// Soffit of the generic fittings: lights, signs and column shafts stop here.
    pub h: f64,
    shape: Shape,
    rib: Rib,
    /// The contact line hangs from the roof instead of a separate portal.
    pub hung: bool,
    /// One pane per bay: first segment of the profile, length along the track
    /// and the last segment.
    sky: Option<(usize, f64, usize)>,
    /// Continuous panel over the tracks between the two halves of the roof.
    crown: Option<u32>,
    /// Half the width of the panes in the crown where they run along the track;
    /// otherwise the last fifth of each bay is glazed from side to side.
    lantern: Option<f64>,
    /// Paint of the edge over the tracks, where it differs from the gutter.
    rim: Option<u32>,
    pub wall: Option<f64>,
    pub windows: bool,
    /// Every frame carries on across the opening over the tracks.
    tie: bool,
    arches: bool,
    forks: bool,
    pub cladding: bool,
    /// Colour that sets the casing apart from the post above it.
    casing: Option<u32>,
    /// Dark pipes bundled round the post above the casing.
    pipes: Option<u32>,
    /// Dark square stone set in the floor round each column.
    mat: Option<u32>,
    pub booth: Option<u32>,
    /// Depth of the pipe lattice between the columns, along and across.
    girder: Option<f64>,
    /// Square stone under the foot of each column.
    block: Option<u32>,
    /// Drink machines on the platform.
    machines: Option<Machines>,
    /// Columns stand in the outside wall and leave the platform clear.
    pub wall_posts: bool,
    /// Lamp posts that end below the roof, and a blue rail along the wall.
    pub mast: bool,
    /// One segment of the profile lined with flat panels: index and colour.
    soffit: Option<(usize, u32)>,
    /// Pairs of wide clad cylinders lean in from the outside wall.
    raking: bool,
    /// Raking struts from each column to both edges.
    pub limbs: bool,
    /// Height above the platform where the struts leave the column.
    pub foot: Option<f64>,
    /// The column passes from its own colour to the frame colour at the roof.
    pub cap: bool,
    /// Lower part of each column, up to 1.42 m.
    skirt: Option<u32>,
    /// Flared cone around the foot of a round column.
    cone: Option<u32>,
    /// Radius of the round columns, where it differs from 0.19 m.
    pub shaft: Option<f64>,
    /// Mirror-finished stainless cladding.
    pub polished: bool,
    /// Four tubes tied by diagonals replace the single column.
    pub lattice: bool,
    /// Four stainless tubes rise from a clad square foot.
    pub tubes: bool,
    /// Two tubes tied by rungs on a stone foot, side by side across the platform.
    pub twin: bool,
    /// Two rows of columns: distance from the middle.
    pub pair: Option<f64>,
    /// How far the single row of columns stands from the middle, away from the tracks.
    pub aside: f64,
    /// The island is wide enough to carry both rows past the stairs.
    pub wide: bool,
    /// Segments of the profile glazed from end to end.
    clear: &'static [usize],
    /// Leading segments left open to the sky between the ribs.
    open: usize,
    /// One sweep from the outer row of columns up to the tracks (unjeong_roof.rs).
    pub sweep: bool,
    /// The whole roof rises and falls along the platform (susaek_roof.rs).
    wave: bool,
    tint: Option<u32>,
    /// Louvred screen outside the loop tracks.
    screen: Option<u32>,
    /// Glazed windbreak outside the loop tracks, curving in at the top.
    windbreak: Option<u32>,
}
const fn roof(h: f64, shape: Shape, rib: Rib) -> Roof {
    Roof {
        h,
        shape,
        rib,
        hung: false,
        sky: None,
        crown: None,
        lantern: None,
        rim: None,
        wall: None,
        windows: false,
        tie: false,
        arches: false,
        forks: false,
        cladding: false,
        casing: None,
        pipes: None,
        mat: None,
        booth: None,
        girder: None,
        block: None,
        machines: None,
        wall_posts: false,
        mast: false,
        soffit: None,
        raking: false,
        limbs: false,
        foot: None,
        cap: false,
        skirt: None,
        cone: None,
        shaft: None,
        polished: false,
        lattice: false,
        tubes: false,
        twin: false,
        pair: None,
        aside: 0.,
        wide: false,
        clear: &[],
        open: 0,
        sweep: false,
        wave: false,
        tint: None,
        screen: None,
        windbreak: None,
    }
}
impl Shape {
    fn line(self, e: Edge) -> Vec<ProfilePoint> {
        let Edge { near, far, post } = e;
        match self {
            Barrel(eave, rise, over) => js::range(0., 9.)
                .map(|i| {
                    let t = i / 8.;
                    P(near - over + (far - near + 2. * over) * t, eave + rise * (1. - js::pow(2. * t - 1., 2.)))
                })
                .collect(),
            Bent(low, middle, high, over) => vec![
                P(near - over, low),
                P((near + post) / 2., (low + middle) / 2.),
                P(post, middle),
                P((far + post) / 2., (high + middle) / 2.),
                P(far + over, high),
            ],
            Vaulted(slit, ridge, eave, over, power) => js::range(0., 9.)
                .map(|i| {
                    let t = i / 8.;
                    P(slit + (far + over - slit) * t, ridge - (ridge - eave) * js::pow(t, power))
                })
                .collect(),
            Winged(low, high, over) => js::range(0., 9.)
                .map(|i| {
                    // From -1 at the near edge to 1 at the far one.
                    let t = i / 4. - 1.;
                    let reach = if t < 0. { post - near + over } else { far - post + over };
                    P(post + t * reach, high - (high - low) * js::pow(1. - js::abs(t), 2.))
                })
                .collect(),
            Points(f) => f(e),
        }
    }
}

// Roof sections read from platform photographs of each station
// (docs/seoul-station-survey.md). Heights above the rail are estimates made
// against the 1.65 m doors and the platform width.
#[rustfmt::skip]
fn gyeongchun(id: &str) -> Option<Roof> {
    Some(match id {
        "K120" => Roof { pair: Some(2.85), wide: true, skirt: Some(0x94806a), booth: Some(0x1f66a8), ..roof(5.3, Barrel(5.35, 1.25, 0.5), Rib::Beam) },
        // Nearly level from the posts in the wall over the columns to the tracks (7053, 26755).
        "P122" if !WEB_LOOK => Roof {
            wall: Some(5.08),
            ..roof(4.95, Points(|e| vec![P(e.near - 0.4, 5.), P(e.post, 5.08), P(e.far + 0.1, 5.15)]), Rib::Beam)
        },
        "P124" => Roof { machines: AMBER, hung: true, rim: Some(0x4fa184), tubes: true, sky: Some((5, 2.4, 5)), wall: Some(5.68), booth: Some(0x2c4f7c), ..roof(5.35, Vaulted(1.25, 8.15, 5.72, 0.1, 1.), Rib::Beam) },
        "P125" => Roof { shaft: Some(0.27), machines: STEEL, pair: Some(1.6), wide: true, hung: true, tie: true, windows: true, block: Some(0xbab5aa), booth: Some(0x9db4b0), ..roof(5.55, Vaulted(1.9, 8.3, 5.7, 3.75, 1.8), Rib::Tube) },
        "P126" => Roof { machines: STEEL, booth: Some(0xa3b9b0), ..roof(5.05, Bent(5.82, 5.16, 5.82, 0.5), Rib::Beam) },
        "P127" => Roof { machines: if WEB_LOOK { None } else { AMBER }, hung: true, wall: Some(5.7), mast: true, tubes: true, ..roof(5.4, Vaulted(0.95, 8.3, 5.74, 0.12, 2.1), Rib::Truss) },
        "P128" => Roof { shaft: Some(0.3), machines: RED, hung: true, sky: Some((1, 1.35, 7)), windows: true, tie: true, booth: Some(0x86b7a8), ..roof(5.55, Vaulted(1.35, 8.35, 6.95, 3.75, 1.8), Rib::Beam) },
        "P130" => Roof { machines: AMBER, twin: true, booth: Some(0x5fa39f), ..roof(5., Barrel(5.02, 1.02, 0.55), Rib::Truss) },
        // The beams bow up from the columns to the edges (26757, 27834).
        "P131" => Roof { shaft: Some(0.24), booth: Some(0x9fb3b4), ..roof(4.95, Winged(4.98, 5.8, 0.55), Rib::Beam) },
        "P132" => Roof { machines: AMBER, booth: Some(0x8fb0bb), lattice: true, ..roof(5., Bent(5.68, 5.1, 5.68, 0.7), Rib::Beam) },
        // The same, a little flatter (510, 37240).
        "P133" => Roof { skirt: Some(0x4f9ea2), booth: Some(0x2f5f95), ..roof(4.98, Winged(5.02, 5.65, 0.4), Rib::Beam) },
        "P134" => Roof { machines: RED, hung: true, tie: true, booth: Some(0x55b3ae), ..roof(5.3, Points(|e| vec![P(0.62, 7.12), P(e.near - 2.1, 7.06), P(e.near, 6.86), P((e.near + e.post) / 2., 6.6), P(e.post, 6.28), P((e.far + e.post) / 2., 5.92), P(e.far - 0.35, 5.56), P(e.far + 0.25, 5.2), P(e.far + 0.42, 4.86)]), Rib::Beam) },
        "P135" => Roof { wall: Some(4.98), wall_posts: true, ..roof(4.95, Barrel(5., 1.05, 0.35), Rib::Beam) },
        "P136" => Roof { shaft: Some(0.28), machines: STEEL, hung: true, forks: true, booth: Some(0x2f5f95), ..roof(5.5, Vaulted(0., 7.75, 5.75, if WEB_LOOK { 0.75 } else { baegyang_edge::OVER }, 2.2), Rib::Truss) },
        "P137" => Roof { shaft: Some(0.24), machines: RED, hung: true, sky: Some((0, 2.2, 0)), arches: true, booth: Some(0x3f8d70), ..roof(5.5, Points(|e| vec![P(1.15, 7.5), P(e.near - 2.5, 7.32), P(e.near, 6.98), P((e.near + e.post) / 2., 6.72), P(e.post, 6.42), P((e.far + e.post) / 2., 6.3), P(e.far + 0.1, 6.2)]), Rib::Tube) },
        "P138" => Roof { shaft: Some(0.24), booth: Some(0x33517c), ..roof(4.95, Bent(5.02, 6., 5.02, 0.75), Rib::Beam) },
        "P139" => Roof { machines: RED, booth: Some(0x4f8a7f), hung: true, crown: Some(0xa5cd78), lantern: Some(0.6), tie: true, wall: Some(6.3), cladding: true, ..roof(5.75, Vaulted(3.2, 8.35, 6.35, 0.1, 1.), Rib::Beam) },
        // And again under grey sheets (19372, 26761).
        "P140" => Roof { shaft: Some(0.28), machines: RED, booth: Some(0x7fae95), ..roof(5., Winged(5.04, 5.85, 0.5), Rib::Beam) },
        _ => return None,
    })
}
/// The round casing of a column, 2.9 m high. Slabs of cast stone meet at chest height, under a
/// collar and above a grey foot, and stand up in four quarters (4236 Daegok, 1053 Tanhyeon,
/// 24713 Munsan). Deokso has the same in glossy enamel (18586). At Namchuncheon it is of painted
/// steel in four rings on a thin dark foot (26759, 2015). Joints are measured against its height.
fn jacket(b: &Batch, id: &str, d: f64, x: f64, f: f64, r: f64, color: u32) {
    if WEB_LOOK {
        b.pole(Mat::BASE, d, x, f + 1.45, r, 2.9, color);
        b.pole(Mat::STEEL, d, x, f + 1.46, r + 0.004, 0.018, 0x8a8781);
        b.pole(Mat::BASE, d, x, f + 0.05, r + if r > 0.35 { 0.025 } else { 0.02 }, 0.1, 0x8f8c86);
        return;
    }
    let steel = id == "P139";
    let skin = if steel || id == "K126" { Mat::PAINT } else { Mat::BASE };
    b.pole(skin, d, x, f + 1.45, r, 2.9, color);
    if steel {
        for y in [0.88, 1.52, 2.17] {
            b.pole(Mat::RUBBER, d, x, f + y, r + 0.002, 0.01, 0x7d7a78);
        }
        b.pole(Mat::RUBBER, d, x, f + 0.03, r + 0.006, 0.06, 0x3c3b3b);
        return;
    }
    for y in [1.46, 2.64] {
        b.pole(Mat::STEEL, d, x, f + y, r + 0.003, 0.014, 0x8a8781);
    }
    for [u, v] in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
        let (long, deep) = if u == 0. { (0.014, 0.008) } else { (0.008, 0.014) };
        b.box_(Mat::STEEL, d + u * r, x + v * r, f + 1.5, deep, 2.8, long, 0x8a8781);
    }
    b.pole(Mat::BASE, d, x, f + 0.07, r + 0.006, 0.14, 0x8f8c86);
}
/// Jungang Line from Dosim to Jipyeong, same reading.
#[rustfmt::skip]
fn jungang(id: &str) -> Option<Roof> {
    Some(match id {
        "K127" => Roof { machines: row(&[0xaeb1bb, 0xaeb1bb]), hung: true, crown: Some(0x9c8f7e), sky: Some((0, 5.4, 0)), clear: &[4], soffit: Some((3, 0xdcc9ae)), wall: Some(6.1), wall_posts: true, raking: true, ..roof(5.7, Points(|e| vec![P(0.95, 7.95), P(3.9, 7.75), P(e.far - 3.2, 7.2), P(e.far - 1.7, 5.75), P(e.far + 0.1, 6.15)]), Rib::Beam) },
        "K128" => Roof { sky: Some((5, 2.6, 5)), booth: Some(0xb4c6c4), ..roof(5., Barrel(5.05, 1.12, 0.6), Rib::Truss) },
        "K129" => Roof { machines: row(&[0xc3c6c7]), sky: Some((0, 2.4, 0)), limbs: true, pair: Some(0.78), windbreak: Some(0x7fb79c), ..roof(5.35, Bent(6.02, 5.6, 6.02, 0.8), Rib::Beam) },
        "K130" => Roof { machines: STEEL, booth: Some(0x24508e), ..roof(4.98, Barrel(5.02, 0.95, 0.6), Rib::Beam) },
        "K131" => roof(4.98, Barrel(5.02, 0.9, 0.6), Rib::Beam),
        "K132" => Roof { machines: STEEL, ..roof(4.98, Barrel(5.02, 0.72, 0.6), Rib::Beam) },
        "K133" => roof(4.98, Barrel(5.02, 0.82, 0.6), Rib::Beam),
        "K134" => Roof { wall: Some(4.95), wall_posts: true, ..roof(4.92, Points(|e| vec![P(e.near - 0.45, 5.72), P((e.near + e.far) / 2., 5.36), P(e.far + 0.1, 4.98)]), Rib::Beam) },
        "K135" => Roof { machines: STEEL, booth: Some(0xb9c6c6), ..roof(4.98, Barrel(5.04, 1., 0.7), Rib::Beam) },
        "K136" => Roof { booth: Some(0x2a5f9e), ..roof(4.98, Barrel(5.02, 0.86, 0.6), Rib::Beam) },
        "K137" => roof(4.98, Barrel(5.04, 1., 0.6), Rib::Beam),
        "K138" => Roof { booth: Some(0xb9c6c6), cone: Some(0x9b9da8), ..roof(4.98, Barrel(5.02, 0.9, 0.6), Rib::Beam) },
        _ => return None,
    })
}
/// An arch between the two column rows with flat wings outside them.
fn nave(Edge { near, far, post }: Edge, y: f64) -> Vec<ProfilePoint> {
    vec![
        P(near - 0.6, 5.22 + y),
        P(post - 2.1, 5.42 + y),
        P(post - 1.7, 5.95 + y),
        P(post - 1.1, 6.32 + y),
        P(post, 6.5 + y),
        P(post + 1.1, 6.32 + y),
        P(post + 1.7, 5.95 + y),
        P(post + 2.1, 5.42 + y),
        P(far + 0.6, 5.22 + y),
    ]
}
/// Gyeongui Line from Munsan to Goksan. The Seohae Line calls at the last
/// four and shares their platforms.
#[rustfmt::skip]
fn gyeongui(id: &str) -> Option<Roof> {
    Some(match id {
        // Dorasan: edges tilted up on open trusses, green panes near them (27276, 25739). The
        // heights are estimates. The higher roof beside the building is not drawn.
        "K338" if !crate::material::WEB_LOOK => Roof { sky: Some((0, 2.6, 0)), tint: Some(0x3fae92), ..roof(5.1, Bent(6.05, 5.3, 6.05, 0.7), Rib::Truss) },
        "K335" => Roof { machines: STEEL, booth: Some(0xb9c6c6), pair: Some(1.96), cap: true, cladding: true, ..roof(5.05, Points(|e| nave(e, -0.22)), Rib::Beam) },
        "K334" => Roof { machines: row(&[0xb3202a, 0xe6e2cf]), cladding: true, ..roof(5.05, Barrel(5.08, 0.62, 0.7), Rib::Beam) },
        "K333" => Roof { machines: STEEL, sky: Some((1, 3.2, 1)), tint: Some(0x9cc4ba), cladding: true, pipes: Some(0x3d3835), ..roof(5.25, Points(|e| vec![P(e.near - 0.7, 5.62), P(e.near + 1.5, 5.54), P(e.post, 5.46), P(e.far - 1.5, 5.54), P(e.far + 0.7, 5.62)]), Rib::Beam) },
        "K331" => Roof { machines: row(&[0xbfc3c6, 0xd08a30]), hung: true, clear: &[1, 2, 3], screen: Some(0x7f9bb0), cladding: true, casing: Some(0xd3c4b0), ..roof(5.35, Points(|e| vec![P(0., 8.05), P(e.near * 0.42, 7.88), P(e.near * 0.8, 7.38), P(e.near + 0.55, 6.5), P(e.post, 5.95), P(e.far + 0.35, 5.42)]), Rib::Beam) },
        "K330" => Roof { machines: STEEL, limbs: true, ..roof(5.25, Bent(6., 5.45, 6., 0.7), Rib::Beam) },
        // Two rows of round columns; the beams rise from the outer row to the tracks
        // (20626, 32950, 2015).
        "K329" => Roof { machines: STEEL, pair: Some(unjeong_roof::ROW), sweep: true, ..roof(unjeong_roof::HANG, Points(|e| unjeong_roof::section(e.near, e.far)), Rib::Beam) },
        "K328" => Roof { mat: Some(0x45484b), machines: row(&[0xe0b21e, 0x8e9396]), ..roof(5.05, Bent(5.95, 5.2, 5.95, 0.6), Rib::Beam) },
        "K327" => Roof { machines: row(&[0xe6e2bf, 0xc3c6c7]), clear: &[2, 3], tint: Some(0x23a07c), cladding: true, casing: Some(0xd4d6d0), ..roof(5.05, Bent(5.12, 5.88, 5.12, 0.6), Rib::Truss) },
        "K326" => Roof { machines: STEEL, pair: Some(1.96), cladding: true, ..roof(4.98, Barrel(5.02, 1.02, 0.6), Rib::Beam) },
        "K325" => Roof { sky: Some((6, 2.8, 6)), booth: Some(0x9fb8b4), ..roof(4.98, Barrel(5.02, 1.12, 0.6), Rib::Beam) },
        "K324" => Roof { machines: row(&[0xc3c6c7, 0x9fa3ab]), cladding: true, booth: Some(0x9cc0ba), ..roof(5.1, Bent(5.92, 5.26, 5.92, 0.6), Rib::Beam) },
        "K323" => roof(5.1, Bent(5.72, 5.24, 5.72, 0.6), Rib::Beam),
        // An arch between the two rows of columns, flat wings outside them (355).
        "K322" => Roof {
            booth: Some(0x9fb0b4),
            machines: STEEL,
            pair: Some(1.96),
            cladding: true,
            ..roof(5.3, Points(|e| nave(e, 0.)), Rib::Beam)
        },
        "K321" => Roof { sky: Some((0, 2.6, 0)), tint: Some(0xe2e3d2), ..roof(5.1, Bent(5.98, 5.24, 5.98, 0.6), Rib::Beam) },
        "K320" => Roof { booth: Some(0xa8b4b6), cladding: true, ..roof(5.1, Bent(5.76, 5.3, 5.76, 0.6), Rib::Beam) },
        "K319" => Roof { machines: row(&[0x8d9396, 0x8d9396]), pair: Some(1.96), girder: Some(0.95), booth: Some(0x9fb0b4), ..roof(5.25, Bent(5.95, 5.5, 5.95, 0.6), Rib::Truss) },
        "K318" => Roof { cladding: true, booth: Some(0x93a4a8), ..roof(4.98, Barrel(5.04, 0.72, 0.6), Rib::Beam) },
        "K317" => Roof { limbs: true, foot: Some(0.1), pair: Some(1.5), wide: true, wave: true, booth: Some(0x2a6fae), ..roof(5.35, Bent(5.62, 6.05, 5.62, 0.7), Rib::Beam) },
        "K316" => Roof { machines: STEEL, limbs: true, cladding: true, ..roof(5.05, Bent(5.2, 5.62, 5.2, 0.7), Rib::Beam) },
        _ => return None,
    })
}
/// Dorasan: truss wings rise from a row of columns on the far side of the platform to
/// the tracks, with a short wing behind it and blue edges (2102, 27276, 28067).
fn dorasan(id: &str) -> Option<Roof> {
    (id == "K338").then(|| Roof {
        aside: 0.8,
        sky: Some((1, 1.8, 1)),
        tint: Some(0x3f9c86),
        ..roof(4.95, Points(|e| vec![P(e.near - 0.7, 6.3), P(e.near + 1.1, 5.98), P((e.near + e.post) / 2. + 0.7, 5.6), P(e.post, 5.14), P(e.far + 0.5, 5.52)]), Rib::Truss)
    })
}
/// The Seoul Station branch leaves Gajwa from a separate surface platform.
fn branch(id: &str) -> Option<Roof> {
    (id == "K315").then(|| roof(4.95, Barrel(5., 0.85, 0.6), Rib::Beam))
}
/// Hoegi to Deokso. At Jungnang, Guri and Yangjeong one arch spans all four
/// tracks. The Gyeongchun Line uses the platforms from Hoegi to Mangu.
#[rustfmt::skip]
fn namyangju(id: &str) -> Option<Roof> {
    Some(match id {
        "K118" => Roof { pair: Some(1.96), cap: true, cladding: true, ..roof(5.05, Barrel(5.1, 1.2, 0.6), Rib::Beam) },
        "K119" => Roof { hung: true, clear: &[1, 2], wall: Some(5.43), wall_posts: true, ..roof(5.35, Vaulted(0., 8.5, 5.45, 0.1, 1.8), Rib::Beam) },
        "K120" => roof(5., Barrel(5.05, 0.95, 0.6), Rib::Beam),
        "K121" => Roof { machines: STEEL, ..roof(4.98, Barrel(5.04, 0.95, 0.6), Rib::Beam) },
        "K122" => Roof { machines: STEEL, polished: true, booth: Some(0xb9c6c6), ..roof(5.05, Bent(5.62, 5.22, 5.62, 0.6), Rib::Beam) },
        "K123" => Roof { machines: row(&[0xc9cccd, 0xdad9d4]), booth: Some(0x5c8f7c), hung: true, clear: &[2, 3, 4], wall: Some(5.4), wall_posts: true, ..roof(5.3, Vaulted(0., 8.45, 5.42, 0.1, 1.8), Rib::Beam) },
        "K124" => Roof { shaft: Some(0.3), machines: STEEL, ..roof(5.05, Barrel(5.08, 1.15, 0.6), Rib::Beam) },
        "K125" => Roof { machines: STEEL, hung: true, open: 4, wall: Some(5.3), wall_posts: true, booth: Some(0x2b4f86), ..roof(5.2, Vaulted(0., 8.2, 5.32, 0.1, 1.8), Rib::Beam) },
        "K126" => Roof { machines: STEEL, clear: &[1, 2, 4, 5], tint: Some(0x0a704f), cladding: true, ..roof(5.1, Points(|e| vec![P(e.near - 0.6, 5.98), P((e.near + e.post) / 2. - 0.2, 5.8), P(e.post - 0.65, 5.32), P(e.post + 0.65, 5.32), P((e.far + e.post) / 2. + 0.2, 5.8), P(e.far + 0.6, 5.98)]), Rib::Beam) },
        _ => return None,
    })
}
pub fn station_roof(route: &str, id: &str) -> Option<Roof> {
    if route.starts_with("Kf") {
        return gyeongchun(id).or_else(|| namyangju(id));
    }
    if route.starts_with("Kc") {
        let own = if route == "KcS" { branch(id) } else { None };
        return own.or_else(|| dorasan(id)).or_else(|| jungang(id)).or_else(|| gyeongui(id)).or_else(|| namyangju(id));
    }
    if route.starts_with("Ki") {
        return gyeongui(match id {
            "S07" => "K326",
            "S08" => "K325",
            "S09" => "K324",
            "S10" => "K323",
            _ => return None,
        });
    }
    None
}

/// Both edges of the sheets over the platform between `left` and `right`, as `canopies`
/// lays them.
pub fn canopy_edges(c: &Course, st: &Platform, left: f64, right: f64) -> Option<[f64; 2]> {
    let row = station_roof(&c.line.code, &st.stop.code)?;
    let axis = gap_at(c, st.d) / 2.;
    let s = if (left + right) / 2. >= axis - 0.01 { 1. } else { -1. };
    let lone = left < axis && right > axis;
    let (p, q) = (js::abs(left - axis), js::abs(right - axis));
    let (near, far) = (if lone { left - axis } else { js::min(p, q) }, js::max(p, q));
    let line = row.shape.line(Edge { near, far, post: (near + far) / 2. + row.aside });
    let inner = if row.crown.is_some() { 0. } else { line[row.open][0] };
    let [p, q] = [inner, line[line.len() - 1][0]].map(|q| axis + s * q);
    Some([js::min(p, q), js::max(p, q)])
}

/// One bay of the green sheets over the tracks at Namchuncheon, with a narrow pane
/// along the middle that ends just past a frame (photographs 31618, 2015 and 26759).
/// The frame stands halfway along the bay. Widths and lengths are estimates.
fn lantern(b: &Batch, [d, step]: [f64; 2], [q, y, w]: [f64; 3], color: u32, centre: &dyn Fn(f64) -> f64) {
    let top = |x: f64| P(x, y + 0.12 * (1. - js::abs(x) / q));
    let sheet = |from: f64, to: f64, line: &[ProfilePoint]| {
        let sweep = Sweep { shift: Some(centre), lum: Some(&|_, _, _| 2.2), ..Sweep::default() };
        b.sweep_with(ROOF_DECK, d + from * step, d + to * step, line, color, 0.8, 3.2, sweep);
    };
    sheet(0.1, 0.5, &[top(-q), top(0.), top(q)]);
    for [from, to] in [[0., 0.1], [0.5, 1.]] {
        sheet(from, to, &[top(-q), top(-w)]);
        sheet(from, to, &[top(w), top(q)]);
        let sweep = Sweep { shift: Some(centre), ..Sweep::default() };
        b.sweep_with(Mat::GLASS, d + from * step, d + to * step, &[top(-w), top(0.), top(w)], 0xe6ece8, 1., 3.2, sweep);
    }
}

fn level(line: &[ProfilePoint], q: f64) -> f64 {
    for w in line.windows(2) {
        let ([u, y, _], [v, h, _]) = (w[0], w[1]);
        if q <= v {
            return y + (h - y) * js::max(0., (q - u) / (v - u));
        }
    }
    line[line.len() - 1][1]
}

/// Ceiling colours are sampled from photographs, where the underside is lit by
/// the ballast and the platform. The scene has no such bounce, so raise them.
/// Brightening also deepens the warm cast of the samples, so halve that.
pub fn lift(color: u32) -> u32 {
    let part = |k: u32| (color >> k & 255) as f64;
    let mean = (part(16) + part(8) + part(0)) / 3.;
    [16, 8, 0].iter().fold(0, |sum, &k| sum | (js::min(230., js::round((part(k) + mean) * 0.85)) as u32) << k)
}

/// Blue name strip on a column, on the side `o` of it. Slim round shafts carry
/// it bent, the others flat on a shallow back.
#[allow(clippy::too_many_arguments)]
pub fn name_strip(b: &Batch, key: Mat, d: f64, x: f64, y: f64, reach: f64, o: f64, along: bool, bent: bool) {
    let face = if !along {
        o * HALF
    } else if o < 0. {
        0.
    } else {
        PI
    };
    if bent {
        return b.wrap(key, d, x, y, reach + 0.006, 1.1, face, WHITE);
    }
    let (t, k) = if along { (o, 0.) } else { (0., o) };
    let (w, l) = if along { (0.33, 0.045) } else { (0.045, 0.33) };
    b.box_(Mat::PAINT, d + t * reach, x + k * reach, y, w, 1.1, l, 0x1a4aa5);
    b.face(key, d + t * (reach + 0.026), x + k * (reach + 0.026), y, 0.33, 1.1, face, WHITE, 0.);
}

/// Four stainless tubes on a clad square foot, with floodlights on the ones
/// that end below the roof.
pub fn tube_post(b: &Batch, d: f64, x: f64, f: f64, top: f64, lamps: bool) {
    for k in [-0.13, 0.13] {
        for t in [-0.13, 0.13] {
            b.pole(Mat::CHROME, d + t, x + k, (f + 1.5 + top) / 2., 0.045, top - f - 1.5, 0xc9cccb);
        }
    }
    b.box_(Mat::STEEL, d, x, f + 0.78, 0.42, 1.56, 0.42, 0xb4b7b5);
    if lamps {
        for t in [-1., 1.] {
            b.box_(Mat::STEEL, d + t * 0.3, x, top + 0.06, 0.44, 0.1, 0.3, 0xdadddb);
        }
    }
}


// `cut` is the bay left open where a stair climbs to a concourse overhead.
#[allow(clippy::too_many_arguments)]
pub fn canopies(b: &Batch, st: &Platform, aprons: &[Apron], a: f64, z: f64, f: f64, access: f64, cut: bool, name: Option<Mat>) {
    let beside = super::arex_belts::beside(&b.course, st);
    let c = &b.course;
    let Some(row) = station_roof(&c.line.code, &st.stop.code) else { return };
    let common = station_survey(&c.line.code, &st.stop.code);
    let gap = gap_at(c, st.d);
    // From the middle to the outermost track.
    let outer = gap / 2. - js::min(0., siding_at(c, st.d));
    let centre = |d: f64| gap_at(c, d) / 2.;
    let bays = js::ceil((z - a) / 7.3);
    let pitch = (z - a) / bays;
    let croft = undercroft(c, st);
    let clear = js::or(croft, 6.);
    let spans = if cut { vec![[a, access - clear], [access + clear, z]] } else { vec![[a, z]] };
    if croft > 0. {
        let left = js::min_of(aprons.iter().map(|p| p.left));
        let right = js::max_of(aprons.iter().map(|p| p.right));
        if deck_reach(c, st).is_none() {
            croft_hall(b, st, access, left, right, croft);
        }
        for p in aprons {
            croft_bay(b, st, access - croft, access - 6.1, p.left, p.right, f);
            croft_bay(b, st, access + 6.1, access + croft, p.left, p.right, f);
        }
    }
    for &Apron { left, right, fence } in aprons {
        let count = along(c, st, [left, right], fence, aprons.len() == 1);
        let mid = (left + right) / 2.;
        let s = if mid >= gap / 2. - 0.01 { 1. } else { -1. };
        // A lone island lies across the centre line.
        let lone = left < gap / 2. && right > gap / 2.;
        let near = if lone { left - gap / 2. } else { js::min(js::abs(left - gap / 2.), js::abs(right - gap / 2.)) };
        let far = js::max(js::abs(left - gap / 2.), js::abs(right - gap / 2.));
        let post = (near + far) / 2. + row.aside;
        let line = row.shape.line(Edge { near, far, post });
        let last = line[line.len() - 1];
        let active = left <= st.edge + 0.05 && right >= -st.edge - 0.05;
        let details = platform_details(&c.line.code, &st.stop.code, if active { c.dir } else { -c.dir });
        let fascia = common.fascia;
        let post_color = details.post_color.or(common.post_color);
        let paint = details.beam.or(common.beam).unwrap_or(0x8e9592);
        let ceiling = lift(details.ceiling.or(common.ceiling).unwrap_or(0x77736c));
        // Ribbed green sheets at Dorasan (27276).
        let ceiling = if !WEB_LOOK && &*st.stop.code == "K338" { lift(0x55806a) } else { ceiling };
        // Bright sheets with ribs across the platform (61004, 21553).
        let skin = 0xc8cdcc;
        let at = |d: f64, q: f64, y: f64| b.coord(d, centre(d) + s * q, y);
        let strip = |u: f64, v: f64, i: usize, glass: bool| {
            let top = [line[i - 1], line[i]].map(|[q, y, _]| P(s * q, y));
            if glass {
                // The tinted sheets are lit from above.
                let lum = |_: f64, _: f64, _: f64| 3.4;
                let (key, color) = row.tint.map_or((Mat::GLASS, 0xdfe7e4), |tint| (DANGSAN_SKYLIGHT, tint));
                let lum = row.tint.map(|_| &lum as &dyn Fn(f64, f64, f64) -> f64);
                b.sweep_with(key, u, v, &top, color, 1., 3.2, Sweep { shift: Some(&centre), lum, ..Sweep::default() });
                return;
            }
            b.sweep_with(roof_sheet(b), u, v, &top, skin, 1.6, 3.2, Sweep { shift: Some(&centre), ..Sweep::default() });
            let lining = row.soffit.filter(|soffit| soffit.0 == i);
            let (key, color, tile) = lining.map_or((ROOF_DECK, ceiling, 0.8), |(_, color)| (Mat::BASE, color, 2.));
            b.sweep_with(
                key,
                u,
                v,
                &top.map(|[q, y, _]| P(q, y - 0.06)),
                color,
                tile,
                3.2,
                Sweep { shift: Some(&centre), lum: Some(&|_, _, _| 1.5), ..Sweep::default() },
            );
        };
        let ride = |d: f64| if row.wave { susaek_roof::ride(d, a, pitch) } else { 0. };
        for &[u, v] in &spans {
            if row.wave {
                susaek_roof::waves(b, [u, v], [a, pitch], [line[0][0], last[0]], s, &|q| level(&line, q), &centre, ceiling);
                continue;
            }
            for i in 1 + row.open..line.len() {
                let Some((_, pane, _)) = row.sky.filter(|sky| (sky.0..=sky.2).contains(&(i - 1))) else {
                    strip(u, v, i, row.clear.contains(&i));
                    continue;
                };
                let n = js::ceil((v - u) / pitch);
                let step = (v - u) / n;
                let l = pane / 2.;
                for j in js::range(0., n) {
                    let d = u + (j + 0.5) * step;
                    strip(u + j * step, d - l, i, false);
                    strip(d - l, d + l, i, true);
                    strip(d + l, u + (j + 1.) * step, i, false);
                }
            }
            if row.sweep {
                unjeong_roof::frame(b, [u, v], [a, pitch], &line, post, s, &centre, paint);
            }
            for &[q, y, _] in line[row.open.max(1)..line.len() - 1].iter().filter(|_| !row.sweep) {
                b.sweep_with(
                    Mat::PAINT,
                    u,
                    v,
                    &[P(s * q - 0.035, y - 0.07), P(s * q - 0.035, y - 0.17), P(s * q + 0.035, y - 0.17), P(s * q + 0.035, y - 0.07)],
                    paint,
                    1.,
                    3.2,
                    Sweep { shift: Some(&centre), ..Sweep::default() },
                );
            }
            // Rolled edges. The far one carries the rain gutter.
            let near = Some(line[0]).filter(|p| p[0] != 0.);
            for [q, y, _] in near.into_iter().chain([last]) {
                b.sweep_with(
                    Mat::PAINT,
                    u,
                    v,
                    &[P(s * q - 0.05, y + 0.07), P(s * q - 0.05, y - 0.23), P(s * q + 0.05, y - 0.23), P(s * q + 0.05, y + 0.07)],
                    if q == line[0][0] { row.rim.or(fascia).unwrap_or(paint) } else { fascia.unwrap_or(paint) },
                    1.,
                    3.2,
                    Sweep { shift: Some(&centre), ..Sweep::default() },
                );
            }
            if let Some(rim) = row.rim.filter(|_| line[0][0] != 0.) {
                // The opening over the tracks is lined with deep boards and tied
                // across once per frame.
                let [q, y, _] = line[0];
                b.sweep_with(
                    Mat::PAINT,
                    u,
                    v,
                    &[P(s * q - 0.03, y + 0.05), P(s * q - 0.03, y - 0.5), P(s * q + 0.03, y - 0.5), P(s * q + 0.03, y + 0.05)],
                    rim,
                    1.,
                    3.2,
                    Sweep { shift: Some(&centre), ..Sweep::default() },
                );
            }
            if let Some(crown) = row.crown.filter(|_| s > 0.) {
                let q = line[0][0];
                let y = line[0][1];
                let n = js::ceil((v - u) / pitch);
                let step = (v - u) / n;
                for j in js::range(0., n) {
                    let d = u + j * step;
                    if let Some(w) = row.lantern {
                        lantern(b, [d, step], [q, y, w], crown, &centre);
                        continue;
                    }
                    b.sweep_with(
                        Mat::BASE,
                        d,
                        d + step * 0.8,
                        &[P(-q, y), P(0., y + 0.12), P(q, y)],
                        crown,
                        2.,
                        3.2,
                        Sweep { shift: Some(&centre), ..Sweep::default() },
                    );
                    b.sweep_with(
                        Mat::GLASS,
                        d + step * 0.8,
                        d + step,
                        &[P(-q, y), P(0., y + 0.12), P(q, y)],
                        0xe6ece8,
                        1.,
                        3.2,
                        Sweep { shift: Some(&centre), ..Sweep::default() },
                    );
                }
            }
        }
        let beyond = (row.forks && !WEB_LOOK).then_some(baegyang_edge::Side { s, far, f, centre: &centre });
        if let Some(side) = beyond {
            side.ground(b, a, z);
        }
        for i in js::range(0., bays) {
            let d = a + (i + 0.5) * pitch;
            if cut && js::abs(d - access) < clear + 0.1 {
                continue;
            }
            let line: Vec<ProfilePoint> = line.iter().map(|&[q, y, k]| [q, y + ride(d), k]).collect();
            let drop = 0.16;
            let r = if row.rib == Rib::Tube { 0.075 } else { 0.07 };
            for j in js::range(1., if row.sweep { 1. } else { line.len() as f64 }) {
                if row.soffit.is_some_and(|soffit| soffit.0 == j as usize) {
                    continue;
                }
                let ([u, y, _], [v, h, _]) = (line[j as usize - 1], line[j as usize]);
                if row.rib == Rib::Tube {
                    b.rod(Mat::PAINT, at(d, u, y - drop - 0.1), at(d, v, h - drop - 0.1), r, paint, 0.);
                } else {
                    b.rod(Mat::PAINT, at(d, u, y - drop), at(d, v, h - drop), r, paint, if row.rib == Rib::Truss { 0.1 } else { 0.24 });
                }
                if row.rib != Rib::Truss {
                    continue;
                }
                let low = |k: f64| line[k as usize][1] - drop - row.girder.unwrap_or(0.52) * js::sin(PI * (0.12 + 0.76 * k / (line.len() as f64 - 1.)));
                b.rod(Mat::PAINT, at(d, u, low(j - 1.)), at(d, v, low(j)), 0.05, paint, 0.09);
                b.rod(
                    Mat::PAINT,
                    at(d, if j % 2. != 0. { u } else { v }, if j % 2. != 0. { y - drop } else { h - drop }),
                    at(d, if j % 2. != 0. { v } else { u }, low(if j % 2. != 0. { j } else { j - 1. })),
                    0.032,
                    paint,
                    0.06,
                );
            }
            if row.tie && s > 0. {
                let [q, y, _] = line[0];
                b.rod(Mat::PAINT, at(d, -q, y - drop), at(d, q, y - drop), r, paint, 0.2);
            }
            let stair = !row.wide && !row.sweep && js::abs(d - access) < 11.;
            let x = centre(d) + s * post;
            let columns = match row.pair {
                Some(offset) if !stair => vec![-offset, offset],
                _ => vec![0.],
            };
            let sides = [-beside, beside];
            let posts: &[f64] = if stair { &sides } else { &columns };
            if row.raking {
                // Dosim, photographs 23136, 4535, 33560 and 34988.
                for o in [-0.8, 0.8] {
                    let foot = far - 1.5;
                    let head = far - 2.4;
                    let top = level(&line, head) - 0.05;
                    let own = post_color.unwrap_or(paint);
                    if super::kce_far::column(b, d + o, centre(d + o), s, [foot, head], [f, top], own, name) {
                        continue;
                    }
                    let p = |t: f64| at(d + o, foot + (head - foot) * t, f + (top - f) * t);
                    b.rod(Mat::PAINT, p(0.), p(1.), 0.35, post_color.unwrap_or(paint), 0.);
                    for t in [0.36, 0.68] {
                        b.rod(Mat::PAINT, p(t - 0.004), p(t + 0.004), 0.362, 0x8d9193, 0.);
                    }
                    b.box_(Mat::BASE, d + o, centre(d + o) + s * (foot - 0.04), f + 0.3, 0.92, 0.6, 0.92, 0xb3aea6);
                }
            }
            // Rooms and machines share the column row; where the columns stand in the
            // wall they back onto it (#36221, #37831, #38017).
            let mid = if count > 0. { d + pitch / 2. } else { a + z - d - pitch / 2. };
            let back = |q: f64| centre(mid) + s * if row.wall_posts { far - q } else { post };
            if let Some(booth) = row.booth.filter(|_| (i == 5. || i == bays - 6.) && js::abs(mid - access) > 11.) {
                waiting_room(b, mid, back(1.12), f, booth);
                super::kcw_goyang::plant_cabin(b, &st.stop.code, mid, back(1.12), s, f, right - left);
            }
            if let Some(machines) = row.machines.filter(|_| i == bays - 7. && js::abs(mid - access) > 11. && vending(&c.line.code, &st.stop.code).is_none()) {
                let stand = |amber: bool| kiosk(b, mid, centre(mid) + s * post, f, amber);
                match machines {
                    Machines::Red => stand(false),
                    Machines::Amber => stand(true),
                    Machines::Row(paint) => {
                        let look = if fence != 0. { -s } else { front(&c.line.code, &st.stop.code, away(c, st, [left, right], count)) };
                        super::kcw_goyang::machines(b, &st.stop.code, [mid, count], back(0.62), f, look, paint)
                    }
                }
            }
            if row.wall_posts {
                if !stair {
                    b.upright(d, centre(d) + s * (far - 0.3), 0.1, f);
                }
                continue;
            }
            // The plain shafts are drawn, and used, in open_station.rs.
            if !stair && row.lattice {
                // One tube of the four, the same for trains of either direction.
                b.upright(d + c.dir * 0.42, x + s * 0.42, 0.085, f);
            } else if !stair && (row.tubes || row.twin || row.mast) {
                b.upright(d, x, if row.twin { 0.15 } else { 0.21 }, f);
            }
            if stair {
                b.box_(Mat::PAINT, d, x, row.h, 2. * beside + 0.38, 0.2, 0.22, paint);
                // At Yadang, Mangu and Yongmun square panels box in the columns
                // beside the stairs (27756, 33098, 6001, 19369, 30605, 34070).
                if matches!(&*st.stop.code, "K328" | "K121" | "K137") {
                    for o in [-beside, beside] {
                        b.box_(Mat::BASE, d, x + s * o, (f + row.h) / 2., 0.56, row.h - f, 0.8, 0xdfe3df);
                        for y in [1.2, 2.4, 3.6] {
                            b.box_(Mat::STEEL, d, x + s * o, f + y, 0.564, 0.016, 0.804, 0x8a8f8c);
                        }
                        b.box_(Mat::BASE, d, x + s * o, f + 0.05, 0.58, 0.1, 0.82, 0x3f4245);
                    }
                }
                // The clad columns also flank the stairs (Daegok 355, Munsan 24713).
                if row.cladding {
                    for o in [-beside, beside] {
                        // Glossy white under the station of Deokso, with a blue band
                        // over the name strip (18586).
                        let banded = st.stop.code == "K126";
                        let casing = if banded { Some(0xe6e7e4) } else { row.casing.or(post_color) };
                        jacket(b, &st.stop.code, d, x + s * o, f, 0.3, casing.unwrap_or(0xded6c9));
                        if banded {
                            b.pole(Mat::PAINT, d, x + s * o, f + 2.72, 0.306, 0.24, 0x2c4d70);
                        }
                        if let Some(bare) = if row.cap { Some(paint) } else { row.pipes } {
                            b.box_(Mat::PAINT, d, x + s * o, (f + 2.9 + row.h) / 2., 0.42, row.h - f - 2.9, 0.42, bare);
                        }
                    }
                }
            }
            for &o in columns.iter().filter(|_| !row.sweep) {
                let top = level(&line, post + o) - 0.2;
                if top > row.h && (!row.mast || stair) {
                    b.box_(
                        Mat::PAINT,
                        d,
                        x + s * o,
                        (row.h + top) / 2.,
                        0.2,
                        top - row.h,
                        0.22,
                        if row.cap { paint } else { post_color.unwrap_or(paint) },
                    );
                }
                // Munsan and Hoegi (3172): the green shaft shows above the white casing.
                if row.cap && !stair {
                    b.box_(Mat::PAINT, d, x + s * o, (f + 2.9 + row.h) / 2., 0.46, row.h - f - 2.9, 0.46, paint);
                }
                if let Some(pipes) = row.pipes.filter(|_| !stair) {
                    b.box_(Mat::PAINT, d, x + s * o, (f + 2.9 + row.h) / 2., 0.44, row.h - f - 2.9, 0.44, pipes);
                }
                if let Some(mat) = row.mat.filter(|_| !stair) {
                    b.box_(Mat::BASE, d, x + s * o, f + 0.001, 1.25, 0.014, 1.25, mat);
                }
                if row.cladding && !stair {
                    jacket(b, &st.stop.code, d, x + s * o, f, 0.37, row.casing.or(post_color).unwrap_or(0xc0bec1));
                    // Deokso ties a red band with yellow edges below every other
                    // name strip (24723, 33363).
                    if st.stop.code == "K126" && i % 2. == 1. {
                        b.pole(Mat::PAINT, d, x + s * o, f + 1.27, 0.376, 0.26, 0xb5422e);
                        for y in [1.12, 1.42] {
                            b.pole(Mat::PAINT, d, x + s * o, f + y, 0.377, 0.045, 0xd9a24a);
                        }
                    }
                }
            }
            if !stair {
                if let Some(&o) = columns.first() {
                    super::kf_chuncheon::post_things(b, &st.stop.code, d, x + s * o, f, i);
                }
            }
            if let Some(skirt) = row.skirt {
                for &o in posts {
                    b.pole(Mat::PAINT, d, x + s * o, f + 0.71, 0.2, 1.42, skirt);
                }
            }
            if let Some(girder) = row.girder.filter(|_| !stair) {
                // Gangmae, photographs 357 and 25245: heavy pipes lean out from the
                // columns to both edges, with a lattice girder over each row.
                let top = |q: f64| level(&line, post + q) - drop;
                for &o in &columns {
                    let low = |e: f64| at(e, o, top(o) - girder);
                    let high = |e: f64| at(e, o, top(o) - 0.06);
                    if i < bays - 1. && !(cut && js::abs(d + pitch - access) < clear + 0.1) {
                        b.rod(Mat::PAINT, low(d), low(d + pitch), 0.08, paint, 0.);
                        for j in js::range(0., 4.) {
                            let (e, g) = (d + pitch * j / 4., d + pitch * (j + 1.) / 4.);
                            let (from, to) = if j % 2. != 0. { (low(e), high(g)) } else { (high(e), low(g)) };
                            b.rod(Mat::PAINT, from, to, 0.05, paint, 0.);
                        }
                        // Pipes fan out from the girder to a chord under the eaves,
                        // and cross the middle between the two girders.
                        let k = js::sign(o);
                        let edge = js::min(js::abs(far - post), js::abs(near - post)) - 0.7;
                        let eave = |e: f64| at(e, k * edge, top(k * edge) - 0.16);
                        b.rod(Mat::PAINT, eave(d), eave(d + pitch), 0.05, paint, 0.);
                        for j in [0., 1.] {
                            for end in [j, j + 1.] {
                                b.rod(Mat::PAINT, low(d + pitch * (j + 0.5) / 2.), eave(d + pitch * end / 2.), 0.045, paint, 0.);
                            }
                        }
                        if o > 0. {
                            let other = |e: f64| at(e, -o, top(-o) - girder);
                            for j in [0., 0.5] {
                                b.rod(Mat::PAINT, low(d + pitch * j), other(d + pitch * (j + 0.5)), 0.045, paint, 0.);
                                b.rod(Mat::PAINT, low(d + pitch * (j + 0.5)), other(d + pitch * j), 0.045, paint, 0.);
                            }
                        }
                    }
                    let k = js::sign(o);
                    let end = js::min(js::abs(far - post), js::abs(near - post)) - 0.4;
                    b.rod(Mat::PAINT, at(d, o, f + 2.95), at(d, k * end, top(k * end) - 0.05), 0.085, paint, 0.);
                }
            }
            if let Some(block) = row.block {
                // Toegyewon, photograph 25733.
                for &o in &columns {
                    b.box_(Mat::BASE, d, x + s * o, f + 0.16, 0.62, 0.32, 0.62, block);
                }
            }
            if let Some(cone) = row.cone.filter(|_| !stair) {
                // Jipyeong, photograph 6006.
                let ring = |i: f64, r: f64, y: f64| b.coord(d + js::cos(i * PI / 6.) * r, x + js::sin(i * PI / 6.) * r, f + y);
                for i in js::range(0., 12.) {
                    let foot = [ring(i, 0.39, 0.), ring(i + 1., 0.39, 0.)];
                    b.quad(Mat::PAINT, foot[0], foot[1], ring(i + 1., 0.2, 0.36), ring(i, 0.2, 0.36), cone, 1.);
                }
            }
            if st.stop.code == "P134" {
                // White to head height under a turquoise collar (511, 26758).
                for &o in posts {
                    b.pole(Mat::PAINT, d, x + s * o, f + 2.74, 0.36, 0.34, 0x4f9fa8);
                    b.pole(Mat::PAINT, d, x + s * o, f + 1.22, 0.27, 2.44, 0xd5d8d6);
                }
            }
            if let Some(rim) = row.rim.filter(|_| s > 0.) {
                b.box_(Mat::PAINT, d, centre(d), line[0][1] - 0.2, 2. * line[0][0], 0.14, 0.12, rim);
            }
            if row.tubes && !stair {
                // Those of Geumgok end below the roof (567, 5325, 33412).
                tube_post(b, d, x, f, if row.mast { f + 4.1 } else { row.h }, row.mast);
            }
            if row.lattice && !stair {
                // Blue to shoulder height at Cheongpyeong.
                for k in [-1., 1.] {
                    for t in [-1., 1.] {
                        b.pole(Mat::PAINT, d + t * 0.42, x + k * 0.42, (f + row.h) / 2., 0.085, row.h - f, post_color.unwrap_or(paint));
                        b.pole(Mat::PAINT, d + t * 0.42, x + k * 0.42, f + 1.05, 0.092, 2.1, 0x3a88c4);
                        // Each tube stands on its own stone (37256).
                        b.box_(Mat::BASE, d + t * 0.42, x + k * 0.42, f + 0.09, 0.44, 0.18, 0.44, 0xaaa7a0);
                    }
                }
                for y in [2.2, 3.1] {
                    for k in [-1., 1.] {
                        b.rod(
                            Mat::PAINT,
                            b.coord(d - 0.42, x + k * 0.42, f + y),
                            b.coord(d + 0.42, x + k * 0.42, f + y + 0.75),
                            0.04,
                            paint,
                            0.07,
                        );
                        b.rod(
                            Mat::PAINT,
                            b.coord(d + k * 0.42, x - 0.42, f + y),
                            b.coord(d + k * 0.42, x + 0.42, f + y + 0.75),
                            0.04,
                            paint,
                            0.07,
                        );
                    }
                }
            }
            // Name strips of Maseok (#33956), Cheongpyeong (#33408), Geumgok (#33412)
            // and Byeollae (#33205), whose columns are not plain shafts.
            if let Some(name) = name.filter(|_| !stair) {
                for k in [-1., 1.] {
                    if row.twin {
                        name_strip(b, name, d, x + k * 0.33, f + 2.1, 0.15, k, false, true);
                    } else if row.lattice {
                        name_strip(b, name, d, x + k * 0.42, f + 2.55, 0.11, k, false, false);
                    } else if row.mast || row.tubes {
                        name_strip(b, name, d, x, f + 2.2, 0.2, k, false, false);
                    }
                }
            }
            if row.twin && !stair {
                let color = post_color.unwrap_or(paint);
                b.box_(Mat::BASE, d, x, f + 0.17, 1.16, 0.34, 0.62, 0xb7b5b0);
                for k in [-0.33, 0.33] {
                    b.pole(Mat::PAINT, d, x + k, (f + 0.34 + row.h) / 2., 0.15, row.h - f - 0.34, color);
                }
                for y in js::upto(1.05, row.h - f - 0.4, 0.95) {
                    b.box_(Mat::PAINT, d, x, f + y, 0.4, 0.2, 0.2, color);
                }
            }
            if !stair && row.pair.is_none() && !row.limbs && !row.forks && !row.lattice && !row.tubes {
                for k in [-1., 1.] {
                    b.rod(
                        Mat::PAINT,
                        b.coord(d, x, row.h - 0.62),
                        at(d, post + k * 1.36, level(&line, post + k * 1.36) - 0.26),
                        0.065,
                        paint,
                        0.12,
                    );
                }
            }
            if row.limbs && !stair {
                for k in [-1., 1.] {
                    let reach = (far - near) / 2. - 0.5;
                    let q = post + k * reach;
                    let foot = f + row.foot.unwrap_or(2.35);
                    let color = post_color.unwrap_or(paint);
                    if row.foot.is_some() {
                        // Susaek: two rows of straight tubes, each with bent ones
                        // opening from the floor along the platform and out over
                        // the track (photographs 26732, 33679 and 23566).
                        let from = k * row.pair.unwrap_or(0.);
                        let out = k * reach - from;
                        let bend = |t: f64| [js::pow(t, 2.1), foot + (level(&line, q) - 0.3 - foot) * t];
                        const SPREAD: f64 = 2.1;
                        let sag = ride(d) - ride(d + SPREAD);
                        for j in js::range(0., 3.) {
                            let [u, y] = bend(j / 3.);
                            let [v, h] = bend((j + 1.) / 3.);
                            b.rod(Mat::PAINT, at(d, post + from + out * u, y), at(d, post + from + out * v, h), 0.13, color, 0.);
                            for e in [-1., 1.] {
                                b.rod(Mat::PAINT, at(d + e * SPREAD * u, post + from, y - sag * j / 3.), at(d + e * SPREAD * v, post + from, h - sag * (j + 1.) / 3.), 0.12, color, 0.);
                            }
                        }
                        continue;
                    }
                    // Ungilsan: the struts start from twin columns tied by a beam.
                    let twin = k * row.pair.unwrap_or(0.);
                    if twin > 0. {
                        b.box_(Mat::PAINT, d, x, foot + 0.3, 2. * twin + 0.5, 0.22, 0.26, color);
                    }
                    b.rod(Mat::PAINT, at(d, post + twin, foot), at(d, q, level(&line, q) - 0.3), 0.13, color, 0.);
                    b.rod(
                        Mat::PAINT,
                        at(d, post + twin + (k * reach - twin) * 0.5, foot + (level(&line, q) - 0.3 - foot) * 0.5),
                        at(d, post + k * reach * 0.42, level(&line, post + k * reach * 0.42) - 0.3),
                        0.08,
                        color,
                        0.,
                    );
                }
            }
            if row.forks {
                // Raking tubes at the outer edge spread from one foot to the truss.
                if let Some(side) = beyond {
                    side.post(b, d, last[1], (i + 1. < bays).then_some(pitch), paint);
                }
                let ways: &[f64] = if beyond.is_some() { &[] } else { &[-1., 1.] };
                for &k in ways {
                    b.rod(
                        Mat::PAINT,
                        at(d, far - 0.2, f + 1.5),
                        at(d + k * 2.35, far + 0.45, level(&line, far + 0.45) - 0.45),
                        0.085,
                        paint,
                        0.,
                    );
                }
                if beyond.is_none() {
                    b.rod(Mat::PAINT, at(d, far - 0.2, f), at(d, far - 0.2, f + 1.55), 0.12, paint, 0.);
                }
                if !stair {
                    for k in [-1., 1.] {
                        b.rod(
                            Mat::PAINT,
                            b.coord(d, x, f + 3.2),
                            at(d, post + k * 1.75, level(&line, post + k * 1.75) - 0.55),
                            0.12,
                            post_color.unwrap_or(paint),
                            0.,
                        );
                    }
                }
            }
            if row.arches {
                // White hoops spring from the columns over the loop track to a
                // line of slender posts beside the retaining wall.
                let end = outer + 2.5;
                let from = post + 0.2;
                let n = 7.;
                for j in js::range(0., n) {
                    let p = |k: f64| at(d, from + (end - from) * k / n, 4.55 + 1.85 * js::sin(PI * (0.1 + 0.8 * k / n)));
                    b.rod(Mat::PAINT, p(j), p(j + 1.), 0.075, paint, 0.);
                }
                b.rod(Mat::PAINT, at(d, end, -0.45), at(d, end, 6.75), 0.1, paint, 0.);
                b.rod(Mat::PAINT, at(d, far + 0.1, 6.05), at(d, end + 0.3, 6.75), 0.055, paint, 0.);
            }
        }
        for &[u, v] in spans.iter().filter(|_| row.mast) {
            let q = far - 0.62;
            let n = js::ceil((v - u) / 2.1);
            for y in [0.42, 0.78, 1.12] {
                let rail = [P(s * q - 0.022, f + y), P(s * q, f + y + 0.044), P(s * q + 0.022, f + y)];
                b.sweep_with(Mat::PAINT, u, v, &rail, 0x35568a, 1., 3.2, Sweep { shift: Some(&centre), ..Sweep::default() });
            }
            for j in js::range_to(0., n) {
                let d = u + (v - u) * j / n;
                b.box_(Mat::PAINT, d, centre(d) + s * q, f + 0.56, 0.045, 1.12, 0.045, 0x35568a);
            }
        }
        if let Some(color) = row.screen {
            louvers(b, a, z, s, outer + 3.15, color, &centre);
        }
        if let Some(color) = row.windbreak {
            windbreak(b, a, z, s, outer + 3.05, color, &centre);
        }
        if row.windows {
            outside_wall(b, a, z, s, outer + 2.45, f, level(&line, outer + 2.3), &centre);
        }
    }
}
/// Glass waiting rooms on the island and side platforms (2010s fit-out).
pub fn waiting_room(b: &Batch, d: f64, x: f64, f: f64, color: u32) {
    let w = 2.02;
    let l = 5.2;
    let h = 2.35;
    for s in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + s * w / 2., f + h / 2., 0.03, h, l, color);
        b.box_(Mat::GLASS, d + s * l / 2., x, f + h / 2., w, h, 0.03, color);
        for i in js::range_to(0., 4.) {
            b.box_(Mat::STEEL, d + (i / 4. - 0.5) * l, x + s * w / 2., f + h / 2., 0.07, h, 0.06, 0xaeb4b5);
        }
        b.box_(Mat::STEEL, d, x + s * w / 2., f + 0.05, 0.09, 0.1, l, 0x8b9294);
    }
    let [head, rib] = super::kcw_goyang::booth_head(&b.course, d);
    b.box_(Mat::BASE, d, x, f + h + 0.21, w + 0.16, 0.42, l + 0.16, head);
    for j in js::range(0., 3.) {
        b.box_(Mat::STEEL, d, x, f + h + 0.08 + j * 0.13, w + 0.19, 0.025, l + 0.19, rib);
    }
    b.box_(Mat::LAMP, d, x, f + h - 0.03, 0.2, 0.03, l - 0.9, 0xdce8f9);
}
/// Paint of a green drink machine and a cream snack machine.
pub const VENDORS: [u32; 2] = [0x2f7d4b, 0xd9d5bf];
/// Drink and snack machines side by side, without the operators' marks. With
/// `cabinet` the first of them is a stock cabinet. The keys and the coin slot are
/// on the right for somebody in front (37986, 39576, 38185, 35753, 40098), the
/// handle of a cupboard on the left (40223, 37841, 39449).
#[allow(clippy::too_many_arguments)]
pub fn vendors(b: &Batch, d: f64, x: f64, f: f64, s: f64, paint: &[u32], cabinet: bool) {
    let count = paint.len() as f64;
    for (k, &color) in paint.iter().enumerate() {
        // A bit above the colour marks a store cupboard anywhere in the row.
        let store = cabinet && k == 0 || color & (1 << 24) != 0;
        let own = if machines::OWN_FRONTS { color } else { 0 };
        let cups = own & lamps::CUPS != 0;
        let kind = own & machines::KINDS;
        let color = color & 0xffffff;
        let o = (k as f64 - if count > 2. { (count - 1.) / 2. } else { 0.5 }) * 1.24;
        b.box_(Mat::PAINT, d + o, x, f + 0.93, 0.78, 1.84, 1.14, color);
        if store {
            // A print over a plain door with a flush handle.
            b.box_(Mat::PAINT, d + o, x + s * 0.395, f + 1.42, 0.02, 0.5, 0.92, 0x8fa9b5);
            b.box_(Mat::STEEL, d + o, x + s * 0.392, f + 1.11, 0.02, 0.02, 1.1, 0x8a8f92);
            b.box_(Mat::RUBBER, d + o - s * 0.45, x + s * 0.395, f + 0.93, 0.02, 0.22, 0.05, 0x2e3338);
            continue;
        }
        if cups {
            lamps::cup_front(b, d + o, x + s * 0.39, f, s);
            continue;
        }
        if kind != 0 {
            machines::front(b, [d + o, x + s * 0.39], f, s, kind, color);
            continue;
        }
        // Black ones show bottles on spirals (39272), the others three lit shelves.
        let front = b.beside(d + o, x, s * 0.39);
        if (color >> 16) + (color >> 8 & 255) + (color & 255) < 0xf0 {
            spirals(b, d + o, front, s, f, 1.14, false);
        } else {
            drinks(b, d + o, front, s, f, 1.14, k + (color >> 4) as usize);
        }
    }
    if count > 1. {
        b.face(Mat::SHADOW, d, x, f + 0.03, 1.5, 0.72 + 1.24 * count, 0., 0xffffff, -HALF);
    }
}
/// Geumchon: blue louvres on steel posts behind the loop tracks.
fn louvers(b: &Batch, a: f64, z: f64, s: f64, q: f64, color: u32, centre: &dyn Fn(f64) -> f64) {
    b.sweep_with(
        Mat::CEMENT,
        a,
        z,
        &[P(s * (q - 0.12), -1.2), P(s * (q - 0.12), 0.95), P(s * (q + 0.12), 0.95), P(s * (q + 0.12), -1.2)],
        0xa09d96,
        2.,
        3.2,
        Sweep { shift: Some(centre), ..Sweep::default() },
    );
    for y in js::upto(1.1, 4.7, 0.3) {
        b.sweep_with(
            Mat::PAINT,
            a,
            z,
            &[P(s * (q - 0.1), y), P(s * (q + 0.05), y + 0.27)],
            color,
            2.,
            3.2,
            Sweep { shift: Some(centre), ..Sweep::default() },
        );
    }
    let n = js::ceil((z - a) / 4.);
    let step = (z - a) / n;
    for i in js::range_to(0., n) {
        b.box_(Mat::PAINT, a + i * step, centre(a + i * step) + s * (q + 0.02), 2.85, 0.16, 3.9, 0.14, 0x66798a);
    }
}
/// Ungilsan: green panes between white ribs on the viaduct parapets.
fn windbreak(b: &Batch, a: f64, z: f64, s: f64, q: f64, color: u32, centre: &dyn Fn(f64) -> f64) {
    let line = [[0., 0.95], [0., 2.7], [0.2, 3.6], [0.7, 4.35]];
    b.sweep_with(
        Mat::BASE,
        a,
        z,
        &[P(s * (q - 0.15), -1.2), P(s * (q - 0.15), 0.95), P(s * (q + 0.15), 0.95), P(s * (q + 0.15), -1.2)],
        0xdad9d3,
        2.,
        3.2,
        Sweep { shift: Some(centre), ..Sweep::default() },
    );
    b.sweep_with(
        Mat::GLASS,
        a,
        z,
        &line.map(|[o, y]| P(s * (q - o), y)),
        color,
        1.,
        3.2,
        Sweep { shift: Some(centre), ..Sweep::default() },
    );
    for y in [1.85, 2.7] {
        b.sweep_with(
            Mat::PAINT,
            a,
            z,
            &[P(s * (q - 0.05), y - 0.03), P(s * (q - 0.05), y + 0.03), P(s * (q + 0.05), y + 0.03)],
            0xd5dad8,
            1.,
            3.2,
            Sweep { shift: Some(centre), ..Sweep::default() },
        );
    }
    let n = js::ceil((z - a) / 2.5);
    let step = (z - a) / n;
    for i in js::range_to(0., n) {
        for j in js::range(1., line.len() as f64) {
            let d = a + i * step;
            let at = |[o, y]: [f64; 2]| b.coord(d, centre(d) + s * (q - o), y);
            b.rod(Mat::PAINT, at(line[(j - 1.) as usize]), at(line[j as usize]), 0.05, 0xdfe3e1, 0.09);
        }
    }
}
// Pyeongnaehopyeong: the shed walls stand outside the loop tracks.
#[allow(clippy::too_many_arguments)]
fn outside_wall(b: &Batch, a: f64, z: f64, s: f64, q: f64, f: f64, top: f64, centre: &dyn Fn(f64) -> f64) {
    let sill = f + 0.95;
    let head = f + 2.7;
    b.sweep_with(
        Mat::BASE,
        a,
        z,
        &[P(s * q, -1.3), P(s * q, sill), P(s * (q - 0.12), sill), P(s * (q - 0.12), -1.3)],
        0xb9b8b2,
        2.,
        3.2,
        Sweep { shift: Some(centre), ..Sweep::default() },
    );
    b.sweep_with(Mat::GLASS, a, z, &[P(s * q, sill), P(s * q, head)], 0xc7d6da, 1., 3.2, Sweep { shift: Some(centre), ..Sweep::default() });
    b.sweep_with(
        Mat::BASE,
        a,
        z,
        &[P(s * q, head), P(s * q, top), P(s * (q - 0.1), top), P(s * (q - 0.1), head)],
        0x9fa3a2,
        2.,
        3.2,
        Sweep { shift: Some(centre), ..Sweep::default() },
    );
    for y in [sill, (sill + head) / 2., head] {
        b.sweep_with(
            Mat::PAINT,
            a,
            z,
            &[P(s * (q - 0.13), y - 0.035), P(s * (q - 0.13), y + 0.035), P(s * q, y + 0.035)],
            0xc9ccca,
            1.,
            3.2,
            Sweep { shift: Some(centre), ..Sweep::default() },
        );
    }
    let n = js::ceil((z - a) / 1.8);
    let step = (z - a) / n;
    for i in js::range_to(0., n) {
        let d = a + i * step;
        let main = i % 4. == 0.;
        b.box_(
            Mat::PAINT,
            d,
            centre(d) + s * (q - 0.08),
            if main { (top - 0.4) / 2. } else { (sill + head) / 2. },
            if main { 0.2 } else { 0.08 },
            if main { top + 0.4 } else { head - sill },
            if main { 0.18 } else { 0.06 },
            0xb9bfbd,
        );
    }
}
/// Contact line under a shed. The middle pair hangs from the roof frames;
/// loop tracks outside the islands get cantilever masts of their own.
pub fn canopy_wires(b: &Batch, st: &Platform) {
    let c = &b.course;
    let Some(row) = station_roof(&c.line.code, &st.stop.code) else { return };
    let top = 6.32;
    if c.line.train.wire == 0. {
        return;
    }
    supports_on(c, platform_end(c, st, -1.), platform_end(c, st, 1.), |d, _| {
        let gap = gap_at(c, d);
        let siding = siding_at(c, d);
        let twin = st.siding.as_deref() == Some("outer");
        let loops = twin || st.siding.as_deref() == Some("inner");
        let edge = js::min(0., siding);
        let x = gap / 2.;
        let pair = if twin {
            vec![siding, gap - siding]
        } else if st.siding.as_deref() == Some("through") {
            vec![0., siding, gap - siding, gap]
        } else {
            vec![0., gap]
        };
        let half = x - pair[0];
        let near = half + st.edge;
        let far = if loops { x - edge - st.edge } else { near + 5.3 };
        let line = row.shape.line(Edge { near, far, post: (near + far) / 2. });
        let hang = half + 1.25;
        b.box_(Mat::STEEL, d, x, top, 2. * hang, 0.123, 0.32, 0x797f81);
        for &q in &pair {
            let s = if q < x { -1. } else { 1. };
            let y = level(&line, js::abs(q - x)) - 0.2;
            b.box_(Mat::BASE, d, q, (top + y) / 2., 0.09, y - top, 0.12, 0x757f7f);
            b.box_(Mat::STEEL, d, q, top + 0.093, 0.52, 0.086, 0.37, 0x8b9294);
            suspension(b, d, q, s, top, None);
        }
        if loops {
            for [q, s] in [[edge, -1.], [gap - edge, 1.]] {
                if !row.windows {
                    b.pole(Mat::STEEL, d, q + s * 2.72, 3.2, 0.14, 7.4, 0xa2aaa8);
                }
                b.box_(Mat::STEEL, d, q + s * 1.15, top, 3.1, 0.14, 0.2, 0x8d9694);
                suspension(b, d, q, s, top, None);
            }
        }
    });
}
