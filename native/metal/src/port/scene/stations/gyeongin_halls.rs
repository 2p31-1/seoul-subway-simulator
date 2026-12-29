//! src/scene/stations/gyeongin-halls.ts
use crate::course::{Course, Platform};
use super::bupyeong_front::WINGS;
use super::{dongincheon, osan_centre, suwon_front};
use crate::js;
use crate::material::WEB_LOOK;
use crate::scene::way::gap_at;

/// Station halls over the surface tracks of Line 1. The limits are the
/// OSM building footprints in seoul-buildings.bin, in metres from the stopping
/// centre and from the middle of the tracks to the right, for a train which
/// runs from Yeoncheon through Seoul to Incheon or Sinchang. The city layer
/// omits the same rows by their centres.
#[derive(Clone, Copy)]
pub struct Hall {
    pub from: f64,
    pub to: f64,
    /// A road bridge meets the `from` end, where stairs would climb through its
    /// deck. They are at the other end only.
    pub bridged: bool,
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub wall: u32,
    pub stripe: u32,
    pub roof: u32,
    pub glass: u32,
    /// Tiled columns and any suspended ceiling below the hall.
    pub round: bool,
    /// Painted sheet cladding without tile joints.
    pub plain: bool,
    /// Rough stone, darker up to the waist.
    pub stone: bool,
    /// One large tile a side.
    pub panel: bool,
    pub tile: u32,
    pub belt: Option<u32>,
    pub ceiling: Option<u32>,
    /// Rise of a curved roof, or 0.
    pub vault: f64,
    /// Glazed drum over the middle of the roof.
    pub drum: Option<u32>,
    /// Taller front standing before the middle of both street walls.
    pub block: Option<u32>,
    /// Glazed lift tower beside the street stairs.
    pub lift: Option<Lift>,
    /// Arched window over the eaves of both street walls.
    pub brow: Option<u32>,
    /// Overhang of the roof and the colour of its edge.
    pub eave: Option<f64>,
    pub trim: Option<u32>,
    /// Bowed roof along the front, over a glazed upper wall.
    pub bow: Option<u32>,
    /// Arched centre of both street fronts.
    pub arch: Option<Arch>,
    /// Share of each storey which is glass.
    pub pane: f64,
    /// Round corner drum of the front, up to the roof.
    pub corner: Option<u32>,
    /// Where the straight walls stop before the curved end of Uijeongbu.
    pub curved: Option<f64>,
    /// Bowed panelled front, on the side of exit 1. -1 or 1.
    pub bowed: Option<f64>,
    /// Dark roof climbing along the front, on the side of exit 1. Sides are to
    /// the right of the same train.
    pub swept: Option<f64>,
    /// Panels in the window rows, which leave narrow windows between them.
    pub bay: Option<u32>,
    /// Glazed bay standing out over the square. Sides as for `bowed`.
    pub oriel: Option<f64>,
    /// Colour of a half-round name sign on the roof.
    pub disc: Option<u32>,
    /// End over the square, to the right of the same train, which the
    /// roof climbs to.
    pub head: Option<Head>,
    /// Half length of a second roof on posts over the middle.
    pub float: Option<f64>,
    /// Hipped roof over the middle.
    pub hip: Option<u32>,
    /// Wide steps straight into the front under a glazed barrel. The ground
    /// floor has no windows.
    pub mouth: Option<u32>,
    /// Glass of the barrel over the street stairs.
    pub porch: Option<u32>,
    pub portal: Option<Portal>,
}
#[derive(Clone, Copy)]
pub struct Lift {
    pub glass: u32,
    pub crown: u32,
    pub rise: f64,
}
#[derive(Clone, Copy)]
pub struct Arch {
    pub half: f64,
    pub spring: f64,
    pub rise: f64,
    pub paint: u32,
    pub roof: u32,
    pub deep: f64,
    /// Foot of the glass and head of the open doorway below it.
    pub sill: Option<f64>,
    pub door: Option<f64>,
    pub porch: bool,
    /// Quarter rounds of green glass stepping down beside the arch.
    pub steps: f64,
}
const fn arch([half, spring, rise, deep]: [f64; 4], paint: u32, roof: u32) -> Arch {
    Arch { half, spring, rise, paint, roof, deep, sill: None, door: None, porch: false, steps: 0. }
}
#[derive(Clone, Copy)]
pub struct Head {
    pub rise: f64,
    pub kind: End,
    pub panels: &'static [u32],
}
#[derive(Clone, Copy, PartialEq)]
pub enum End {
    /// Folded into pale and dark facets.
    Facet,
    /// A deep glazed frame.
    Frame,
}
/// Porch in front of the street doors.
#[derive(Clone, Copy)]
pub struct Portal {
    pub paint: u32,
    pub crown: Crown,
    pub fill: u32,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Crown {
    Arch,
    Barrel,
    Gable,
}
/// Folded sheets with raised eaves and the later curved version stand on two
/// girders. Wings rise from a single girder, straight or on curved ribs.
/// Sheds and vaults cover both tracks, with translucent sheets over them.
#[derive(Clone, Copy, PartialEq)]
pub enum Roof {
    Fold,
    Arch,
    /// Flat between its two rows, rising over the edges.
    Dish,
    Wing,
    Gull,
    Shed,
    Vault,
    /// Rises from posts beside the outer wall towards the track.
    Lean,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Wall {
    Brick,
    /// From a low parapet to the eaves.
    Glazed,
}
pub struct Form {
    pub roof: Roof,
    pub rows: u8,
    /// Translucent sheets between the opaque ones.
    pub patch: Option<u32>,
    /// Four splayed tubes on a plinth replace each post.
    pub splay: bool,
    pub wall: Option<Wall>,
    /// Steelwork where platform-details.json has no reading.
    pub beam: Option<u32>,
    pub skylight: Option<u32>,
    /// Round lamps on the beams besides the tubes: Uiwang (#2966, #2917) and
    /// Seryu (#799, #3781).
    pub globes: bool,
    pub hall: Option<Hall>,
    /// Another building over the tracks, without stairs to the platforms.
    pub second: Option<Hall>,
}
impl Form {
    pub fn covers(&self) -> bool {
        matches!(self.roof, Roof::Shed | Roof::Vault)
    }
}
/// Hoeryong (#46618, #542) and Dobongsan (#41186): the sheets lie on straight arms.
const STRAIGHT: Roof = if WEB_LOOK { Roof::Gull } else { Roof::Wing };
const fn form(roof: Roof, rows: u8) -> Form {
    Form { roof, rows, patch: None, splay: false, wall: None, beam: None, skylight: None, globes: false, hall: None, second: None }
}
const fn hall([from, to, left, right]: [f64; 4], top: f64, [wall, stripe, roof, glass, tile]: [u32; 5]) -> Hall {
    Hall {
        from, to, bridged: false, left, right, top, wall, stripe, roof, glass, tile,
        round: false, plain: false, stone: false, panel: false, belt: None, ceiling: None, vault: 0., drum: None, block: None, lift: None, brow: None,
        eave: None, trim: None, bow: None, arch: None, pane: 0.42, corner: None, curved: None, bowed: None, swept: None, bay: None, oriel: None,
        disc: None, head: None, float: None, hip: None, mouth: None, porch: None, portal: None,
    }
}

// Photo readings in docs/seoul-line1-surface-stations.md. Colours and heights
// are estimates. The names in LOW_CONCOURSE
// (platform_access.rs) have their halls below the tracks.
// The footprints of Gunpo and Uiwang stop over the outer platform and are
// extended across it.
// Buildings next to the halls, on the footprints OSM draws for them (ways
// 380073456, 316509661 and 360495837). Their heights are estimates. The first
// two stop short of the stairs that climb to the halls.
const ANYANG_STORE: Option<Hall> = if WEB_LOOK {
    None
} else {
    Some(Hall { pane: 0., ..hall([-160., -69., -31., 25.], 38., [0x565a5e, 0x565a5e, 0x6a6e71, 0x2e3336, 0xdcdad4]) })
};
const SUWON_DECKS: Option<Hall> =
    if WEB_LOOK { None } else { Some(Hall { ceiling: Some(0xa9a7a0), ..hall([-38., 82., -46.4, 66.], 19., [0xdddfdc, 0xdddfdc, 0xb3b5b1, 0x3a4042, 0xd4d3cb]) }) };
const PYEONGTAEK_DECKS: Option<Hall> =
    if WEB_LOOK { None } else { Some(Hall { ceiling: Some(0xa9a7a0), ..hall([-231., -82., -38., 55.], 21., [0xd3d5d2, 0xd3d5d2, 0xb7bab8, 0x3a4042, 0xd4d3cb]) }) };
static FORMS: [(&str, Form); 82] = [
    ("100", form(Roof::Lean, 1)),
    ("100-1", form(Roof::Lean, 1)),
    ("100-2", Form { hall: Some(Hall { head: if WEB_LOOK { Some(Head { rise: 3.4, kind: End::Facet, panels: &[0xd3cabb, 0xa39b8e] }) } else { None }, ..hall([-28., 0., -16.2, if WEB_LOOK { 55.9 } else { 41.9 }], 13.4, [0xe3e1da, 0x8b8f90, 0xc9ccca, 0x5f8493, 0xdfe0dc]) }), ..form(Roof::Wing, 1) }),
    ("100-3", Form { skylight: Some(0xe2e6e4), hall: Some(Hall { head: Some(Head { rise: 4.2, kind: End::Frame, panels: &[0xb9bcbe, 0xd0d2d2, 0x3f4245] }), ..hall([-49., -19., -32.2, 61.9], 14.6, [0x7d8083, 0x55595d, 0x6e7274, 0x51626d, 0xe4e4df]) }), ..form(Roof::Dish, 2) }),
    ("101", Form { hall: Some(Hall { swept: Some(-1.), ..hall([-44.6, 0.1, -57.2, 59.1], 16.4, [0xd9dcdb, 0x9fb0b4, 0xc9cdcc, 0x6f9aa0, 0xdcdbd5]) }), ..form(Roof::Gull, 1) }),
    ("103", form(Roof::Vault, 1)),
    ("104", form(Roof::Vault, 1)),
    // A barrel between two rows of posts, #30104 and #32201.
    ("105", form(Roof::Arch, 2)),
    ("106", form(Roof::Vault, 1)),
    ("107", form(Roof::Vault, 1)),
    ("108", form(Roof::Vault, 1)),
    ("109", form(Roof::Shed, 1)),
    ("110", Form {
        hall: Some(Hall { stone: true, ceiling: Some(0xd6d2c8), curved: Some(-95.6), ..hall([-135.7, -66.5, -52., 51.2], 22., [0xbfc2c1, 0x9aa3a7, 0xb9bdbc, 0x55707c, 0xb9b2a5]) }),
        second: Some(Hall { stone: true, ceiling: Some(0xd6d2c8), ..hall([21.9, 51.1, -38.9, 22.5], 52., [0xb2b6b8, 0xc4c8c9, 0xaeb2b3, 0x6b7f88, 0xb9b2a5]) }),
        ..form(Roof::Wing, 1)
    }),
    ("111", Form { hall: Some(hall([-107.1, -15.9, -17.4, 31.9], 14.8, [0xcfd4d5, 0x8a5a52, 0xbfc3c2, 0x4f7580, 0xd8d7d0])), ..form(STRAIGHT, 1) }),
    ("112", form(Roof::Shed, 1)),
    ("113", form(STRAIGHT, 1)),
    ("114", form(Roof::Shed, 1)),
    ("115", form(Roof::Shed, 1)),
    ("116", Form { hall: Some(Hall { round: true, ..hall([6., 98., -17.8, 54.2], 42., [0xd9d8d3, 0x9a9c9b, 0xb5b6b3, 0x4f6873, 0xe4e2dc]) }), ..form(Roof::Wing, 1) }),
    ("117", Form { hall: Some(hall([91., 145.1, -11.5, 11.5], 12.4, [0xd5cbb8, 0x9c7a62, 0x9fae9b, 0x4b625f, 0xd9d5c8])), ..form(if WEB_LOOK { Roof::Gull } else { Roof::Lean }, 1) }),
    ("118", Form { hall: Some(hall([91.5, 143.2, -17.5, 11.5], 12.6, [0xd3d2ca, 0x5f8f7b, 0xaab4ae, 0x4b636a, 0xd9d7cd])), ..form(Roof::Wing, 1) }),
    ("119", form(Roof::Wing, 1)),
    ("120", form(Roof::Arch, 2)),
    ("121", Form { wall: Some(Wall::Brick), hall: Some(Hall { belt: Some(0x4f86b8), porch: Some(0x6f8f7c), eave: Some(0.9), trim: Some(0x9cc7d8), hip: Some(0x5d9484), ..hall([-144.3, 10.1, -11.5, 23.7], 12.2, [0xc9c1b4, 0xa04f45, 0xa9a69e, 0x4a5c62, 0xe4e4df]) }), ..form(Roof::Gull, 1) }),
    ("122", Form { hall: Some(Hall { porch: Some(0x45ab94), lift: Some(Lift { glass: 0x3c5563, crown: 0x45ab94, rise: 1.5 }), ..hall([97.7, 155.4, -21.5, 36.2], 13., [0xd6d2c7, 0x5b92c2, 0xb1aea6, 0x4d6870, 0xd8d5cb]) }), ..form(Roof::Wing, 1) }),
    ("123", Form { hall: Some(Hall { pane: 0.36, ..hall([-122.3, 0.2, -28.6, 21.2], 14.6, [0xd3d5d1, 0xbfc1bc, 0xbdc1c0, 0x587d88, 0xd3d0c6]) }), ..form(Roof::Arch, 2) }),
    ("134", form(Roof::Gull, 1)),
    // Two sheets rise from one deep girder over the island (#24753, #20101).
    ("137", form(Roof::Wing, 1)),
    ("138", form(Roof::Fold, 2)),
    ("143", Form { hall: Some(Hall { round: true, belt: Some(0x9f7770), ..hall([-19.4, 127.7, -25.5, 26.6], 13.2, [0xaeb3aa, 0x3b725c, 0x9a9d98, 0x4d6a74, 0xe4dac6]) }), ..form(Roof::Fold, 2) }),
    ("144", Form { hall: Some(hall([-8., 50., -14.2, 14.2], 13.2, [0xc08f86, 0x9c5f58, 0xb9b2a6, 0x3f6a64, 0xd9d7cf])), ..form(Roof::Fold, 2) }),
    // One row of posts under a single girder: straight sheets rise from it at
    // Onsu (#26754), Yeokgok (#503), Sosa (#274) and Bugae (#45592), sheets on
    // curved ribs at Baegun (#4324) and Dongam (#4321).
    ("145", Form { hall: Some(Hall { bow: Some(0xc0452f), portal: Some(Portal { paint: 0xc9d2d4, crown: Crown::Gable, fill: 0xc9d2d4 }), ..hall([-48.8, 25.6, -25., 28.6], 12.6, [0xc6aca2, 0x8f5e55, 0xb0a59c, 0x475960, 0xcfab9c]) }), ..form(Roof::Wing, 1) }),
    ("146", Form { hall: Some(hall([0.3, 72., -24.1, 32.8], 15.8, [0xc4ad95, 0x9a7e69, 0xa9a59b, 0x46565c, 0xd3c9b6])), ..form(Roof::Wing, 1) }),
    ("147", form(Roof::Wing, 1)),
    ("148", Form { hall: Some(Hall { ceiling: Some(0xac9f93), ..hall([-58.4, 53., -32.1, 27.6], 37., [0xd4d1c8, 0xa7a49b, 0xb0aea6, 0x53656d, 0xded8cd]) }), ..form(Roof::Fold, 2) }),
    ("149", Form { hall: Some(Hall { belt: Some(0x9d5a5e), bay: Some(0xd1beb0), portal: Some(Portal { paint: 0x74c9bb, crown: Crown::Arch, fill: 0xdcc9bb }), ..hall([-14.2, 45., -24.2, 27.], 14.2, [0xd1beb0, 0x479c92, 0xa6a49d, 0x3f5a5b, 0xd8c9b8]) }), ..form(Roof::Fold, 2) }),
    ("150", Form { hall: Some(Hall { belt: Some(0x7a3f4c), vault: 3.6, ..hall([-39., 22.8, -43.6, 32.1], 13.4, [0xc3c8c9, 0x8d979b, 0xd9dcdb, 0x42565e, 0xc79aa0]) }), ..form(Roof::Fold, 2) }),
    ("151", Form { hall: Some(Hall { round: true, belt: Some(0xb2986b), vault: if WEB_LOOK { 4.2 } else { 0. }, portal: Some(Portal { paint: 0xa58a78, crown: Crown::Barrel, fill: 0xe9ebe9 }), ..hall(if WEB_LOOK { [-30.8, 42.6, -24.4, 26.1] } else { [-30.8, 42.6, -17.5, 17.5] }, 13.6, [0xd2cbbf, 0x3b78a8, 0xd5d7d6, 0x3e6d92, 0xe5e4e8]) }), ..form(Roof::Wing, 1) }),
    ("152", Form { skylight: Some(0xbfe6d2), hall: Some(hall([16.8, 173.3, -51.1, 67.6], if WEB_LOOK { 31. } else { WINGS }, [0xd0bcb1, 0xa68f88, 0xa7a39c, 0x55646b, 0xd9d6cc])), ..form(Roof::Fold, 2) }),
    ("153", Form { hall: Some(Hall { vault: 1.7, porch: Some(0x4fa48c), lift: Some(Lift { glass: 0x4f9184, crown: 0xd6d8d8, rise: 0.2 }), mouth: Some(0x4fa48c), ..hall([-92.3, -38.1, -19.1, 29.2], 13.8, [0xd6d8d8, 0x9b7168, 0xc9cccc, 0x4f9184, 0xdcdcd6]) }), ..form(Roof::Gull, 1) }),
    ("154", form(Roof::Gull, 1)),
    // One girder with straight sheets rising to either side (#4319, #4320).
    ("155", Form { hall: Some(Hall { porch: Some(0xa9c4b8), lift: Some(Lift { glass: 0x5c8c80, crown: 0xb9b2aa, rise: 3.4 }), brow: Some(0xb5533a), ..hall([-35.5, 37.5, -17.2, 20.], 13., [0xa98078, 0x9cc3d3, 0x9c9a95, 0x487069, 0xe1ded3]) }), ..form(if WEB_LOOK { Roof::Fold } else { Roof::Wing }, if WEB_LOOK { 2 } else { 1 }) }),
    ("156", Form { hall: Some(Hall { porch: Some(0x5f9187), eave: Some(2.1), oriel: Some(-1.), disc: Some(0x2b4f9c), ..hall([-141., -58.5, -31.6, 41.9], 15., [0xcdcbc1, 0x8f9290, 0xbab8b0, 0x4b5d64, 0xd2cfc5]) }), ..form(Roof::Arch, 2) }),
    // Curved ribs from a single girder: Dohwa (#4315), Jemulpo (#4313), Dowon
    // (#4310), Dongincheon (#277), Suwon (#28003) and Seryu (#799).
    ("157", Form { hall: Some(Hall { porch: Some(0xc4cdc6), disc: Some(0x2b4f9c), ..hall([-0.9, 52.1, -15.6, 18.4], 14.2, [0xd5dfd9, 0x7fa49a, 0xc3c9c5, 0x4d7f7a, 0xd8d9d2]) }), ..form(Roof::Gull, 1) }),
    ("158", Form { hall: Some(Hall { belt: Some(0xcf7f84), ceiling: Some(0xdcd5c9), drum: Some(0x3f8f82), block: Some(0xdc9182), ..hall([17.9, 122.2, -23., 33.6], 15.2, [0xe4c6b0, 0xe0bfae, 0xb0a79d, 0x3f7f79, 0xe2d4cb]) }), ..form(Roof::Gull, 1) }),
    ("159", Form { hall: Some(Hall { bay: Some(0x86a3d4), corner: Some(0xdde1e1), ..hall([-25.7, 52.3, -23.5, 23.6], 12.8, [0xdde1e1, 0x86a3d4, 0xb9bebd, 0x4f6f86, 0xcfd9e2]) }), ..form(Roof::Gull, 1) }),
    ("160", Form { patch: Some(0x8fdccb), ..form(Roof::Gull, 1) }),
    // The hall over the tracks (#25653, #19868, #19647) is shorter than the OSM
    // footprint, which includes the stairs along the road (gasan_hall.rs).
    // Its east wall stands beyond the stairs of the platform there (#19647, #27780). At 14.6 m
    // the doors did not fit, and both flights ended at a plain wall. The 15.4 m are an estimate.
    ("P142", Form { hall: Some(Hall { round: true, belt: Some(0xa5644a), hip: Some(0x3d8ccb), eave: Some(0.7), trim: Some(0xd6cdb6), pane: 0.62, porch: Some(0x4fa48c), lift: Some(Lift { glass: 0x4f9184, crown: 0x6d9d92, rise: 0.6 }), ..hall([-12., 16., -15.4, 30.], 11.6, [0xd6cdb6, 0xc6c791, 0xd9d8cf, 0x4f9184, 0xe6e3da]) }), ..form(Roof::Fold, 2) }),
    ("P143", Form { splay: true, hall: Some(Hall { bridged: true, round: true, belt: Some(0x9c6248), vault: 3.4, ..hall([-26.2, 28.8, -15.4, 16.7], 12.6, [0xcbb692, 0xb6a17e, 0xa7a49a, 0x3f6a6c, 0xe2dfd8]) }), ..form(Roof::Gull, 1) }),
    ("P144", Form { hall: Some(hall([-47.7, -19.7, -22.5, 22.5], 12.4, [0xc9c7be, 0x4c8f7b, 0xa4a7a3, 0x4a6066, 0xd9d6cc])), ..form(Roof::Wing, 1) }),
    ("P145", Form { hall: Some(hall([102.8, 142.1, -16.3, 16.2], 11.8, [0xe2e0d8, 0xa77b5d, 0xd1d0c9, 0x54666d, 0xd5d3cb])), ..form(Roof::Wing, 1) }),
    ("P146", Form { hall: Some(Hall { disc: Some(0x8f9c93), ..hall([101.8, 138.2, if WEB_LOOK { -22.9 } else { -16. }, 43.4], 11.6, [0xd5cdb8, 0x5db09f, 0x79bba9, 0x47595e, 0xd5d3cb]) }), ..form(Roof::Wing, 1) }),
    ("P147", Form { hall: Some(Hall { plain: true, ceiling: Some(0xb9b6ae), pane: 0.74, ..hall([-50.8, 61.6, -33.3, 39.3], 15.6, [0x4f5355, 0x8c9698, 0xdbe0df, 0x5fa398, 0xdcdad4]) }), second: ANYANG_STORE, ..form(Roof::Gull, 1) }),
    ("P148", Form { hall: Some(hall([-139.3, -77.8, -37.1, 23.], 12., [0xcfd2d1, 0x7fa6a0, 0xc6cac9, 0x4d6b74, 0xd8d7cf])), ..form(Roof::Gull, 1) }),
    ("P150", Form { patch: Some(0xdfe9dd), hall: Some(hall([35.8, 66.8, -13., 16.8], 12.2, [0xd6cfbf, 0x9f978a, 0xb2b0a8, 0x4d6169, 0xd6d3c8])), ..form(Roof::Gull, 1) }),
    ("P151", Form { hall: Some(Hall { float: Some(15.), ..hall([-56., 32.8, -18.6, 19.2], 14.6, [0x8c8e8d, 0x5a5f63, 0xc3c6c6, 0x5b7a84, 0xd9d9d6]) }), ..form(Roof::Gull, 1) }),
    ("P152", Form { globes: true, hall: Some(Hall { corner: Some(0xc65a35), ..hall([-96.5, -61.9, -60.5, 24.], 14.8, [0xb9b2a4, 0xc65a35, 0xaeaca4, 0x46575c, 0xd6d2c7]) }), ..form(Roof::Wing, 1) }),
    ("P153", Form { hall: Some(Hall { disc: Some(0x2f3f3a), hip: Some(0x3da287), ..hall([12.2, 35.2, -22., 21.1], 11.4, [0xe0d6bb, 0xb8ad93, 0x3da287, 0x4b5a56, 0xd9d4c5]) }), ..form(Roof::Gull, 1) }),
    ("P154", Form { wall: Some(Wall::Brick), hall: Some(Hall { disc: Some(0x2f3f3a), ..hall([-150.6, -75.9, -21.1, 34.9], 10.9, [0xd9d0ac, 0x86c3b0, 0x8fb8a4, 0x49645f, 0xd9d6c8]) }), ..form(Roof::Wing, 1) }),
    ("P155", Form { hall: Some(Hall { ceiling: Some(0xa9a7a0), ..hall([-161.2, -56.8, if WEB_LOOK { -71.4 } else { suwon_front::STEP - 71.4 }, 34.8], if WEB_LOOK { 21. } else { suwon_front::TOP }, [0xc2bfb6, 0x8f9d9b, 0xb3b5b1, 0x4d848a, 0xd4d3cb]) }), second: SUWON_DECKS, ..form(Roof::Gull, 1) }),
    ("P156", Form { globes: true, ..form(Roof::Gull, 1) }),
    ("P157", Form { hall: Some(hall([-35.3, 43.9, -43., 40.1], 15.2, [0xe4e3dd, 0xd0693c, 0xbebdb6, 0x4c6e80, 0xdedcd4])), ..form(Roof::Gull, 1) }),
    // One low gable over all four roads and both platforms (52853).
    ("P158", form(if WEB_LOOK { Roof::Wing } else { Roof::Shed }, 1)),
    // Curved ribs from one girder here (#993, #20505), at Osan (#29658), Seojeongni (#5328),
    // Pyeongtaek-Jije (#37459) and, less clearly seen, Jinwi (#284).
    ("P159", Form { hall: Some(hall([-23.5, 29.7, if WEB_LOOK { -26.1 } else { -14.4 }, 36.], 13.4, [0xd2d4d2, 0x98a09f, 0xb9bcba, 0x4e7e7d, 0xe0dfd9])), ..form(if WEB_LOOK { Roof::Wing } else { Roof::Gull }, 1) }),
    ("P160", Form { hall: Some(Hall { panel: true, belt: Some(0xb46a58), ..hall([-98.1, -46.2, -46.1, 32.7], 14.8, [0xe0dfd8, 0xb7b6ad, 0xb4b5b0, 0x485963, 0xe6dcc8]) }), ..form(if WEB_LOOK { Roof::Wing } else { Roof::Gull }, 1) }),
    ("P161", Form { hall: Some(Hall { bowed: Some(-1.), ..hall([-6.8, 33.6, -24.2, 28.1], 14.4, [0xcfc5c0, 0xb9aaa6, 0xbab6b0, 0x5b9a92, 0xe7dedc]) }), ..form(if WEB_LOOK { Roof::Wing } else { Roof::Gull }, 1) }),
    ("P162", Form { hall: Some(Hall { plain: true, ceiling: Some(0xa3a6a9), ..hall([47.1, 101.2, -14., 22.3], 13.8, [0xd8d7d2, 0xd5795a, 0xc4c5c1, 0x5b8f92, 0xe0dccf]) }), ..form(Roof::Gull, 1) }),
    ("P163", Form { hall: Some(Hall { arch: Some(arch([5.4, 15.6, 4.6, 1.8], 0xddd6c6, 0xc2985e)), ..hall([-104.8, -26., -47.3, 37.3], 14.6, [0xe0dccd, 0xb59a66, 0xb8b6ac, 0x4b5f63, 0xdcd9cd]) }), ..form(if WEB_LOOK { Roof::Wing } else { Roof::Gull }, 1) }),
    ("P164", Form { hall: Some(Hall { pane: 0.78, ..hall([-4.5, 43.7, -34.4, 84.1], 14.2, [0xd8dbdb, 0xa3acb0, 0xc5cac9, 0x4f7683, 0xd9dad6]) }), ..form(if WEB_LOOK { Roof::Wing } else { Roof::Gull }, 1) }),
    ("P165", Form { second: PYEONGTAEK_DECKS, ..form(Roof::Gull, 1) }),
    ("P166", Form { hall: Some(Hall { vault: 3., arch: Some(Arch { sill: Some(7.6), door: Some(4.7), steps: 5., ..arch([6.2, 10.4, 4.6, 3.4], 0xc3c4be, 0x2f8a63) }), ..hall([-18.5, 59.3, -49.3, 45.5], 12.8, [0xc3c4be, 0xd3a59c, 0x2f8a63, 0x47776b, 0xd8d9d3]) }), ..form(Roof::Gull, 1) }),
    ("P167", Form { hall: Some(hall([4.5, 69.9, -24.5, 45.9], 15., [0xd8d8d2, 0xc88f8a, 0xb2b4b0, 0x3f6d66, 0xd8d8d0])), ..form(Roof::Gull, 1) }),
    ("P168", Form { hall: Some(Hall { vault: 4.2, arch: Some(Arch { porch: true, ..arch([12.5, 6.6, 5.6, 1.6], 0xe0b5ab, 0x4d9a80) }), ..hall([105., 140.3, -24., 25.], 12.6, [0xe0b5ab, 0xc88f8a, 0xcaa59d, 0x4f7a78, 0xdad5cc]) }), ..form(Roof::Gull, 1) }),
    // Cheonan: a row of posts near either edge and an arch between them (#52847, #27942).
    ("P169", Form { beam: Some(0x35806b), ..form(if WEB_LOOK { Roof::Wing } else { Roof::Arch }, if WEB_LOOK { 1 } else { 2 }) }),
    ("P170", Form { hall: Some(Hall { pane: 0.82, ..hall([0.1, 47.4, -18.4, 27.9], 15., [0xd6dadb, 0x9aa6ab, 0xc9cdcd, 0x5d8d96, 0xdddcd6]) }), ..form(Roof::Wing, 1) }),
    ("P171", form(Roof::Wing, 1)),
    ("P172", Form { wall: Some(Wall::Glazed), ..form(Roof::Shed, 1) }),
    ("P173", form(Roof::Lean, 1)),
    ("P174", form(Roof::Wing, 1)),
    ("P176", Form { wall: Some(Wall::Glazed), ..form(Roof::Vault, 1) }),
    ("P177", form(Roof::Wing, 1)),
    ("P157-1", form(Roof::Wing, 1)),
];
pub fn form_of(id: &str) -> Option<&'static Form> {
    FORMS.iter().find(|(code, _)| *code == id).map(|(_, form)| form)
}

/// Outermost mapped yard rail below each hall (seoul-yards.bin), in the same
/// frame as the limits. Walls and columns stay outside it.
fn yard(id: &str) -> Option<[f64; 2]> {
    Some(match id {
        "100-2" => [-6., 27.8],
        "100-3" => [-5.7, 41.8],
        "116" => [-25.8, 22.],
        "110" => [-16.8, 37.2],
        "101" => [-29.7, 37.7],
        "111" => [0., 12.4],
        "122" => [0., 6.2],
        "123" => [-23.7, 7.4],
        "148" => [-22., 0.],
        "152" => [-22.6, 25.5],
        "156" => [-21., 26.8],
        "P144" => [-20.9, 23.7],
        "P147" => [-24., 16.6],
        "P152" => [-40.6, 25.7],
        "P154" => [0., 20.2],
        "P155" => [-36.4, 44.],
        "P157" => [-22., 26.7],
        "P160" => [-36.8, 23.5],
        "P162" => [0., 17.4],
        "P163" => [-30.1, 22.7],
        "P164" => [0., 76.2],
        "P165" if !WEB_LOOK => [-35.3, 43.],
        "P166" => [-27.7, 32.7],
        "P167" => [0., 33.4],
        "P168" => [-20.4, 20.4],
        _ => return None,
    })
}
/// Free distance on one side of a hall, seen in the running direction.
pub fn beside_yard(c: &Course, st: &Platform, side: f64) -> f64 {
    yard(&st.stop.code).map_or(0., |row| js::abs(row[(side * c.dir >= 0.) as usize]) + 2.7)
}

pub fn gyeongin_form(c: &Course, st: &Platform) -> Option<&'static Form> {
    let id = &*st.stop.code;
    if !c.line.code.starts_with("K1") {
        return None;
    }
    // Codes 142-161 keep this model only where four tracks are drawn.
    let narrow = st.layout.as_deref() != Some("twin") && id.parse::<u32>().is_ok_and(|n| (142..=161).contains(&n));
    if narrow { None } else { form_of(id) }
}

/// The deck of the Oryu-dong park spans the same tracks towards Gaebong.
/// Estimated from the 2020 aerial photographs.
pub mod oryu_deck {
    pub const FROM: f64 = -182.;
    pub const TO: f64 = -62.;
    pub const LEFT: f64 = -47.;
    pub const RIGHT: f64 = 52.;
    pub const SOFFIT: f64 = 7.12;
    pub const TOP: f64 = 9.05;
}
/// Common section of the sheds, estimated from Banghak (#26748).
pub mod shed {
    pub const EAVE: f64 = 4.95;
    pub const RIDGE: f64 = 7.55;
    pub const SOFFIT: f64 = 6.86;
    /// Eaves and ridge. Those of Sema are read from its north end against the width of the
    /// four roads (52853), an estimate.
    pub fn levels(code: &str) -> [f64; 2] {
        if code == "P158" { [6.3, 7.5] } else { [EAVE, RIDGE] }
    }
}
/// Underside of the halls.
pub const SLAB: f64 = 6.46;

struct Cover {
    a: f64,
    z: f64,
    soffit: f64,
}
struct Halls(Vec<Cover>);
/// Height of the structure which carries the overhead line, if any.
pub fn soffit_at(c: &Course, d: f64) -> Option<f64> {
    let halls = c.memo.peek(|| {
        let mut rows = vec![];
        let stations = if c.line.code.starts_with("K1") { &c.stations[..] } else { &[] };
        for st in stations {
            let mut add = |from: f64, to: f64, soffit: f64| {
                let (p, q) = (st.d + c.dir * from, st.d + c.dir * to);
                rows.push(Cover { a: js::min(p, q), z: js::max(p, q), soffit });
            };
            let form = gyeongin_form(c, st);
            for hall in form.iter().flat_map(|form| [&form.hall, &form.second]).flatten() {
                add(hall.from, hall.to, SLAB);
            }
            if form.is_some_and(Form::covers) {
                add(-st.half, st.half, shed::SOFFIT);
            }
            if st.stop.code == "P160" {
                add(osan_centre::FROM, osan_centre::TO, osan_centre::SOFFIT);
            }
            if st.stop.code == "144" && st.layout.as_deref() == Some("twin") {
                add(oryu_deck::FROM, oryu_deck::TO, oryu_deck::SOFFIT);
            }
        }
        Halls(rows)
    });
    let over = halls.0.iter().find(|h| d >= h.a - 0.6 && d <= h.z + 0.6).map(|h| h.soffit);
    if over.is_some() || c.line.code != "K1" {
        return over;
    }
    let st = c.nearest(d);
    let u = (d - st.d) * c.dir;
    let bridge = &dongincheon::BRIDGE;
    (st.stop.code == "160" && u > bridge.from - 0.8 && u < bridge.to + 0.8).then_some(bridge.soffit)
}
pub fn middle(c: &Course, d: f64) -> f64 {
    gap_at(c, d) / 2.
}

// Centres of the matching OSM rows, including the clipped annexes.
#[rustfmt::skip]
const REPLACED: [(f64, f64); 57] = [
    (7857., 46597.), (-10545., 7924.), (-11796., 7951.), (-13609., 8163.), (-14709., 8970.), (-16123., 9238.), (-17260., 9093.),
    (-18920., 8798.), (-19911., 8700.), (-20978., 8604.), (-22500., 8480.), (-23917., 9162.), (-25160., 11238.),
    (-26305., 11204.), (-27375., 11086.), (-28388., 11005.), (-29669., 10786.),
    (-8437., 9375.), (-7827., 11082.), (-7414., 12240.), (-6677., 14617.), (-6102., 16342.), (-4860., 18271.),
    (-3767., 20060.), (-2611., 23560.), (-2624., 24701.), (-2622., 27181.), (-599., 29491.), (986., 31209.),
    (1914., 33167.), (4885., 39880.), (7519., 44027.), (7848., 46660.), (7459., 50614.), (6747., 54464.),
    (6627., 56486.), (8147., 60733.), (13160., 72139.), (14671., 77178.), (15117., 81354.), (13951., 84872.), (6631., 87500.),
    (6010., -19161.), (6033., -19026.), (6787., -40152.), (6127., -17587.), (6527., -8613.), (7148., -7318.), (7912., -4038.), (7518., -3256.), (7081., -2648.), (8280., -50897.),
    (8459., -59357.), (7353., -42398.), (7323., -42400.),
    (-30591., 10037.), (-30511., 10085.),
];
pub fn gyeongin_hall_row(x: f64, z: f64) -> bool {
    REPLACED.contains(&(x, z))
}
