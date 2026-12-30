//! src/scene/stations/station-front.ts
//!
//! Street fronts of the elevated stations of Lines 3 and 4. Without them a
//! station seen from the road is only a long shed on piers. The links to the
//! photographs are in docs/seoul-line34-platforms.md. Which part is glass or
//! panel, the colours and the shape of the name board come from the pictures.
//! All sizes are estimates in metres. Heights are measured from the street.
use super::ansan_line::station_key;
use super::hall_stands::plain_halls;
use super::line_sheds::line_shed;
use super::station_yard::{Paving, Yard, exit_board};
use crate::canvas::{Align, Baseline, Font, canvas_map, css, hex};
use crate::course::{Course, Platform};
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::platform_access::{UNDERPASS_DROP, below_concourse};
use crate::scene::platform_finish::{ROOF_DECK, Wall};
use crate::scene::verge::verge_land;
use crate::scene::way::gap_at;
use std::f64::consts::PI;
use std::sync::Arc;

const SKYLIGHT: Mat = mat("dangsan-skylight");

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Letters,
    Board,
    Slats,
    Dome,
}
#[derive(Clone, Copy)]
struct Name {
    style: Style,
    color: u32,
    text: Option<u32>,
    width: f64,
    /// Bottom edge above the street, or above the parapet when missing.
    y: Option<f64>,
    at: f64,
}
const NAME: Name = Name { style: Style::Letters, color: 0, text: None, width: 0., y: None, at: 0. };
#[derive(Clone, Copy)]
enum Base {
    Wall(Wall),
    Cement,
}
impl Base {
    fn material(self) -> Mat {
        match self {
            Base::Wall(wall) => wall.material(),
            Base::Cement => Mat::CEMENT,
        }
    }
    fn pitch(self) -> f64 {
        match self {
            Base::Wall(wall) => wall.pitch(),
            Base::Cement => 2.,
        }
    }
}
#[derive(Clone, Copy)]
enum Kind {
    Grid,
    Keystone,
    Drum,
    Arch,
}
#[derive(Clone, Copy)]
struct Feature {
    kind: Kind,
    width: f64,
    y: f64,
    top: f64,
    color: u32,
}
#[derive(Clone, Copy)]
struct Canopy {
    color: u32,
    out: f64,
    height: f64,
    piers: Option<u32>,
    /// Depth of the fascia.
    tall: f64,
}
const CANOPY: Canopy = Canopy { color: 0, out: 0., height: 0., piers: None, tall: 0.72 };
/// Lower building with a deep fascia under a tiled hip roof and a lantern.
#[derive(Clone, Copy)]
struct Pavilion {
    at: f64,
    length: f64,
    fascia: u32,
    tiles: u32,
    lantern: u32,
}
/// Barrel roof of tinted panes behind the parapet.
#[derive(Clone, Copy)]
struct Vault {
    rise: f64,
    color: u32,
}
/// Round posts under an edge beam.
#[derive(Clone, Copy)]
struct Posts {
    every: f64,
    height: f64,
    shaft: u32,
    foot: u32,
}
#[derive(Clone, Copy)]
struct Lift {
    at: f64,
    width: f64,
    top: f64,
    color: u32,
}
/// Stairs beside the building under a half round roof of coloured glass.
#[derive(Clone, Copy)]
struct Porch {
    /// Centre along the front.
    at: f64,
    /// Clear width.
    width: f64,
    color: u32,
}
/// Brick drum and broad steps at the end of a building, under two round roofs
/// that run out over the square, the outer one higher.
#[derive(Clone, Copy)]
struct Arcade {
    /// Centre of the steps along the front.
    at: f64,
    /// Clear width between the posts.
    width: f64,
    /// Centre of the drum.
    drum: f64,
    color: u32,
}
/// Roofed footbridge over the road, with a flight and a lift on the far pavement.
#[derive(Clone, Copy)]
struct Bridge {
    /// Centre along the front.
    at: f64,
    reach: f64,
    /// Height of the deck.
    deck: f64,
    /// Place of the pier on the near pavement.
    pier: f64,
    /// Colour of the frame.
    color: u32,
    /// The way the flight goes down.
    turn: f64,
}
/// Ground in front of the building, see station_yard.rs. Places along the front
/// are counted as for the doors.
#[derive(Clone, Copy)]
struct Square {
    paving: Paving,
    /// Reach along the front and away from the wall.
    span: (f64, f64),
    out: f64,
    /// Height of the landing at the doors above the paving, 0 without steps.
    landing: f64,
    /// Far end of the ramp beside the steps, from the edge of the landing.
    ramp: f64,
    /// Doors with glazed leaves. Otherwise the passage is open.
    leaves: bool,
    /// Beds: ends along the front, near and far edge.
    beds: &'static [(f64, f64, f64, f64)],
    lamps: &'static [(f64, f64)],
    /// Shop windows: centre, width and colour of the board.
    shops: &'static [(f64, f64, u32)],
    vending: &'static [f64],
    bollards: bool,
    /// Glass roof over the way to the doors: centre, width and reach.
    glass: Option<(f64, f64, f64)>,
}
const SQUARE: Square = Square {
    paving: Paving::Slabs,
    span: (0., 0.),
    out: 0.,
    landing: 0.,
    ramp: 0.,
    leaves: true,
    beds: &[],
    lamps: &[],
    shops: &[],
    vending: &[],
    bollards: false,
    glass: None,
};
/// Glazed stairs or passage along the wall, from one end to the other.
#[derive(Clone, Copy)]
struct Tube {
    /// Place along the front and height of the floor at both ends.
    from: (f64, f64),
    to: (f64, f64),
    /// Distance of its middle from the wall.
    out: f64,
    /// Railings under a pale translucent roof instead of glazed sides.
    open: bool,
}
struct Front {
    /// Side of the track in the direction of rising station codes.
    sides: &'static [f64],
    /// Centre along the track in the same direction.
    at: f64,
    /// How much further the front on the left side stands.
    slip: f64,
    length: f64,
    depth: f64,
    /// Free strip between the platform edge or outer track and the front.
    gap: Option<f64>,
    /// Height of the parapet and of the open space below the front.
    top: f64,
    foot: Option<f64>,
    wall: u32,
    finish: Wall,
    /// Masonry or painted base course.
    base: Option<(f64, u32, Base)>,
    /// Window strips: sill, head and glass colour.
    ribbons: &'static [(f64, f64, u32)],
    /// Painted strips: bottom, height and colour.
    stripes: &'static [(f64, f64, u32)],
    /// Painted fields left and right of the middle.
    fields: &'static [(f64, f64, f64, f64, u32)],
    /// Glass in the middle of the front.
    feature: Option<Feature>,
    /// Single windows: centre, width, sill, height.
    windows: &'static [(f64, f64, f64, f64)],
    /// Doorways: centre and width.
    doors: &'static [(f64, f64)],
    canopy: Option<Canopy>,
    lift: Option<Lift>,
    stair: Option<Porch>,
    /// Open stairs through the end wall nearer to the platforms.
    portal: Option<Portal>,
    pavilion: Option<Pavilion>,
    bridge: Option<Bridge>,
    arcade: Option<Arcade>,
    tubes: &'static [Tube],
    /// Round window: centre along the front, height and radius.
    disc: Option<(f64, f64, f64)>,
    posts: Option<Posts>,
    vault: Option<Vault>,
    /// Blocks that step forward and up: centre, width, top and depth.
    blocks: &'static [(f64, f64, f64, f64)],
    square: Option<Square>,
    /// Number of the exit where a front has a single door.
    exit: Option<&'static str>,
    name: Name,
}
const FRONT: Front = Front {
    sides: &[1., -1.],
    at: 0.,
    slip: 0.,
    length: 0.,
    depth: 0.,
    gap: None,
    top: 0.,
    foot: None,
    wall: 0,
    finish: Wall::Panel,
    base: None,
    ribbons: &[],
    stripes: &[],
    fields: &[],
    feature: None,
    windows: &[],
    doors: &[],
    canopy: None,
    lift: None,
    stair: None,
    portal: None,
    pavilion: None,
    bridge: None,
    arcade: None,
    tubes: &[],
    disc: None,
    posts: None,
    vault: None,
    blocks: &[],
    square: None,
    exit: None,
    name: NAME,
};
/// Pale lift shaft of Daegok, the only one that is not glazed.
const SHAFT: u32 = 0xc9c6ba;
/// Portal in an end wall: distance of its middle in front of the long wall and
/// clear width.
#[derive(Clone, Copy)]
struct Portal {
    o: f64,
    width: f64,
    head: u32,
}
/// Underside of the brow of a portal, and how far its posts stand out.
const PORTAL_HEAD: f64 = 6.2;
const PORTAL_OUT: f64 = 2.8;
/// Springing of the round roof over the stairs of Singiloncheon.
const PORCH_HEAD: f64 = 5.6;
/// How far the stairs start in front of the wall.
const PORCH_OUT: f64 = 2.6;

/// 신길온천에서 승강장을 보는 벽의 작은 창: 가운데 높이(승강장 바닥에서), 폭, 키, 간격.
/// 높이와 간격은 6698에서 어림했다.
const PEEP_ROWS: [f64; 2] = [1.6, 3.4];
const PEEP: [f64; 2] = [0.5, 0.6];
const PEEP_PITCH: f64 = 2.5;
/// 길이 `length`인 벽에서 창의 자리(벽 가운데에서)와 높이. `room`은 바닥에서 벽 위 끝까지다.
fn peep_holes(length: f64, room: f64) -> Vec<[f64; 2]> {
    let n = js::floor((length / 2. - 1.) / PEEP_PITCH);
    let rows = PEEP_ROWS.into_iter().filter(|h| h + PEEP[1] / 2. < room - 0.2);
    rows.flat_map(|h| js::range_to(-n, n).map(move |i| [i * PEEP_PITCH, h])).collect()
}

fn station_front_of(c: &Course, st: &Platform) -> Option<Front> {
    if st.stop.code == "K256" {
        return None;
    }
    Some(match station_key(&c.line.code, &st.stop.code) {
        // Daegok. Red tiled building with dark ribs, a strip of dark windows below
        // the eaves, a pale lift shaft and a blue board on the roof.
        ("K3", "314") => Front {
            sides: &[-1.],
            length: 72.,
            depth: 3.2,
            top: 12.6,
            wall: 0xb9807a,
            finish: Wall::Square,
            ribbons: &[(10.2, 11.9, 0x33454c), (5.3, 6.9, 0x3e5158)],
            stripes: &[(9.6, 0.34, 0x96655c), (7.5, 0.3, 0x96655c), (4.5, 0.3, 0x96655c)],
            doors: &[(-9., 6.), (2., 6.)],
            canopy: Some(Canopy { color: 0x7a5650, out: 1.4, height: 3.5, ..CANOPY }),
            lift: Some(Lift { at: 15., width: 6., top: 7.6, color: SHAFT }),
            name: Name { style: Style::Board, color: 0x2f66b4, width: 7., ..NAME },
            ..FRONT
        },
        // Wondang. White panels with orange bands. The road passes below.
        ("K3", "316") => Front {
            length: 190.,
            depth: 1.6,
            top: 12.9,
            foot: Some(5.2),
            wall: 0xdcdfde,
            ribbons: &[(10.4, 11.9, 0x2e3b42), (6.2, 7.5, 0x2e3b42)],
            stripes: &[(12.1, 0.6, 0xc9694a), (8.3, 0.42, 0xc9694a)],
            // Stairs of exits 1 and 6 along the wall. Only the first is photographed (#23874).
            tubes: &[Tube { from: (55., 0.), to: (65., 5.6), out: 2.2, open: true }],
            // Pavement around the foot of the stairs up to the wide road (#18948).
            square: Some(Square { span: (40., 68.), out: 6.5, ..SQUARE }),
            name: Name { style: Style::Board, color: 0x2f7fa6, width: 7., ..NAME },
            ..FRONT
        },
        // Surisan, side of exits 2 and 3. Pale panels, two covered stairs that meet
        // halfway up, a third that goes on to the hall on slanted green struts and a
        // green glass lift (#44243, #44246, #44249).
        ("K4", "445") => Front {
            sides: &[1.],
            at: 22.,
            length: 70.,
            depth: 3.4,
            top: 16.8,
            foot: Some(6.4),
            base: Some((3.4, 0xdcd9d0, Base::Wall(Wall::Panel))),
            wall: 0xd9d8d3,
            ribbons: &[(10., 12.8, 0x3f5a62)],
            disc: Some((-5., 11., 3.1)),
            square: Some(Square { span: (-34., 34.), out: 9., lamps: &[(-24., 7.), (14., 7.)], ..SQUARE }),
            lift: Some(Lift { at: -5., width: 4., top: 12.4, color: 0x5fa28e }),
            tubes: &[
                Tube { from: (9., 0.), to: (-1.5, 4.6), out: 4.2, open: false },
                Tube { from: (-16.3, 0.), to: (-5.5, 4.6), out: 4.2, open: false },
                Tube { from: (-5.5, 4.6), to: (-1.5, 4.6), out: 4.2, open: false },
                Tube { from: (-2.5, 4.6), to: (12., 9.9), out: 1.5, open: false },
                Tube { from: (12., 9.9), to: (22., 9.9), out: 1.5, open: false },
            ],
            name: Name { style: Style::Slats, color: 0xe4e6e3, text: Some(0x2f66b4), width: 9., at: 4., ..NAME },
            ..FRONT
        },
        // Daeyami. An orange concrete edge on round posts above the road and a
        // slatted board (#28697).
        ("K4", "446") => Front {
            sides: &[-1.],
            depth: 0.6,
            top: 9.4,
            wall: 0xd9d9d2,
            stripes: &[(5.9, 1.35, 0xcf8a4a)],
            posts: Some(Posts { every: 9.6, height: 5.9, shaft: 0xdcd3bd, foot: 0xc98a56 }),
            name: Name { style: Style::Slats, color: 0xd9dcd9, text: Some(0x2f55a8), width: 9.4, y: Some(8.2), ..NAME },
            ..FRONT
        },
        // Banwol. Low brick house below the railway: an entrance pavilion under a
        // brown hip roof, a flat wing and a slatted board on it (#18990, #46570).
        // Place and size follow the footprint on the map.
        ("K4", "447") => Front {
            sides: &[-1.],
            // The hall with the deep eaves stands at the end towards Sangnoksu (18990,
            // 46570, 46579 and way 508068964).
            at: 64.,
            length: 56.,
            depth: 16.,
            gap: Some(14.),
            top: 4.1,
            wall: 0x9a6a5c,
            finish: Wall::Brick,
            stripes: &[(3.4, 0.72, 0xb7c0cc)],
            doors: &[(13., 6.4), (-4., 3.4)],
            windows: &[(4.5, 3.6, 1., 1.5), (-12., 4.6, 1., 1.5), (-21., 4.6, 1., 1.5)],
            pavilion: Some(Pavilion { at: 14., length: 25., fascia: 0xc2cad4, tiles: 0x7d5b4c, lantern: 0x9cc4ba }),
            canopy: Some(Canopy { color: 0xb7c0cc, out: 2.1, height: 3.05, ..CANOPY }),
            name: Name { style: Style::Slats, color: 0xe4e6e3, text: Some(0x2f55a8), width: 8., at: -5., ..NAME },
            ..FRONT
        },
        // Sangnoksu. Cream panels, one window strip between fine pink lines and
        // large blue letters on the wall itself.
        ("K4", "448") => Front {
            at: 29.,
            slip: -3.,
            length: 84.,
            depth: 1.5,
            top: 13.,
            foot: Some(3.6),
            wall: 0xe3ded0,
            ribbons: &[(7., 8.7, 0x2c363d)],
            stripes: &[(8.75, 0.62, 0xcdb3a4), (6.35, 0.6, 0xcdb3a4)],
            base: Some((3.6, 0x7b5a54, Base::Wall(Wall::Brick))),
            doors: &[(-30., 10.), (31., 10.)],
            // Ribbed white eaves carry the blue board (#25678).
            canopy: Some(Canopy { color: 0xe3e6e6, out: 1.7, height: 3.3, tall: 0.95, ..CANOPY }),
            square: Some(Square {
                paving: Paving::Slabs,
                span: (-44., 44.),
                out: 16.,
                leaves: false,
                vending: &[-33.2, 34.2],
                shops: &[(-21., 5., 0x3f8a6a), (21., 5., 0xb8574a)],
                lamps: &[(-14., 7.), (14., 7.)],
                beds: &[(-10., 10., 5., 8.)],
                ..SQUARE
            }),
            name: Name { color: 0x3b62a6, width: 15., y: Some(8.8), ..NAME },
            ..FRONT
        },
        // Jungang. A long cream wall over red brick.
        ("K4", "450") => Front {
            at: -27.,
            slip: -20.,
            length: 110.,
            depth: 1.5,
            top: 12.4,
            foot: Some(3.8),
            wall: 0xe6dfca,
            ribbons: &[(7.6, 9.1, 0x323d42)],
            stripes: &[(9.15, 0.55, 0x8fb8cc), (7., 0.55, 0x8fb8cc), (5.1, 0.26, 0xdcbca8)],
            base: Some((3.8, 0x9c7268, Base::Wall(Wall::Brick))),
            windows: &[
                (-47., 7., 1.7, 1.5),
                (-22., 8., 1.7, 1.5),
                (15.8, 5., 1.7, 1.5),
                (27., 8., 1.7, 1.5),
                (40., 8., 1.7, 1.5),
                (50., 5., 1.7, 1.5),
            ],
            doors: &[(0., 9.), (-34., 5.)],
            square: Some(Square {
                paving: Paving::Brick,
                span: (-44., 30.),
                out: 26.,
                landing: 0.45,
                ramp: 6.,
                shops: &[(-9.4, 6., 0xc9743a), (9.8, 6., 0xc25a62)],
                lamps: &[(-16., 9.), (16., 9.)],
                beds: &[(9., 21., 11., 15.), (-30., -14., 11., 15.)],
                ..SQUARE
            }),
            name: Name { color: 0x35404f, width: 6.4, y: Some(4.4), at: -14., ..NAME },
            ..FRONT
        },
        // Gojan. Pale stone panels under a strip of green glass, a black porch,
        // a green glass lift tower and the pale blue vault of the shed (#26208).
        ("K4", "451") => Front {
            at: -26.,
            slip: -11.,
            length: 60.,
            depth: 2.4,
            top: 12.2,
            wall: 0xd3cbc6,
            ribbons: &[(9., 11.6, 0x62907f)],
            base: Some((0.9, 0xaaa49c, Base::Cement)),
            windows: &[(-25., 6., 1.6, 2.), (-15., 6., 1.6, 2.), (25., 6., 1.6, 2.)],
            doors: &[(0., 8.)],
            canopy: Some(Canopy { color: 0x2b2b30, out: 1.6, height: 3.1, piers: None, tall: 1.5 }),
            vault: Some(Vault { rise: 1.7, color: 0x9cc6d6 }),
            lift: Some(Lift { at: 17., width: 4.6, top: 14.6, color: 0x86b8ad }),
            square: Some(Square {
                paving: Paving::Patches,
                span: (-30., 32.),
                out: 24.,
                landing: 0.15,
                lamps: &[(-7., 7.), (8.5, 7.)],
                beds: &[(-26., -9., 5., 11.), (10., 27., 6.5, 12.)],
                ..SQUARE
            }),
            name: Name { color: 0x2f6a9a, width: 9., ..NAME },
            ..FRONT
        },
        // Choji. White panels with blue and lilac fields, tall glass above the
        // porch and blue letters on the roof edge.
        ("K4", "452") => Front {
            length: 62.,
            depth: 2.4,
            top: 12.,
            wall: 0xe2e0d8,
            windows: &[(-20., 5., 7.6, 1.9), (14., 6., 7.6, 1.9), (25., 6., 7.6, 1.9), (20., 5., 1.4, 1.7)],
            fields: &[(-14., 9., 0., 6.4, 0x9cc6dc), (-11., 4.4, 6.4, 2.8, 0xc9b4cf), (13., 4., 0., 3.4, 0xdcc0c8)],
            feature: Some(Feature { kind: Kind::Grid, width: 11., y: 4.6, top: 11.2, color: 0x4f8c98 }),
            doors: &[(0., 7.)],
            canopy: Some(Canopy { color: 0xd2cfc6, out: 3.4, height: 3.6, piers: Some(0x8a4a3c), ..CANOPY }),
            name: Name { color: 0x3d5fa8, width: 10., ..NAME },
            ..FRONT
        },
        // Ansan. Brick house with one strip of windows over a teal glass floor, a
        // blue board on the roof and the way in beside a brick drum (#18992). It
        // stands on the side of exit 1, left of the way in as on the picture, in the
        // place of the only footprint the map has there.
        ("K4", "453") => Front {
            sides: &[1.],
            at: -18.5,
            length: 43.,
            depth: 13.,
            gap: Some(14.6),
            top: 9.6,
            wall: 0x9c7d74,
            finish: Wall::Brick,
            base: Some((3.4, 0xa9bdb6, Base::Wall(Wall::Panel))),
            stripes: &[(3.4, 0.14, 0x8fc4bc), (7.5, 0.2, 0xd8d4cb), (9.5, 0.12, 0xd8d4cb)],
            ribbons: &[(6.3, 7.45, 0x3a4549)],
            windows: &[(-14., 6., 0.9, 2.), (2., 8., 0.9, 2.)],
            arcade: Some(Arcade { at: 29.2, width: 6.6, drum: 23.4, color: 0xcfcac3 }),
            square: Some(Square {
                paving: Paving::Squares,
                span: (-21., 42.),
                out: 34.,
                lamps: &[(20., 4.5), (37., 9.)],
                beds: &[(-16., -2., 10., 15.), (4., 14., 16., 21.)],
                ..SQUARE
            }),
            name: Name { style: Style::Board, color: 0x2f86c9, width: 6.6, at: 6., ..NAME },
            ..FRONT
        },
        // Singiloncheon. White panels with brown joints, green glass strips and a
        // tapering window that ends in a half circle. The map has an exit on each side,
        // both at the lower end, where the round roofs over the stairs are (#44474, #44485).
        ("K4", "454") => Front {
            at: -21.,
            length: 36.,
            depth: 5.3,
            gap: Some(2.2),
            top: 12.,
            wall: 0xe3dfda,
            ribbons: &[(8., 10.4, 0x3f8f86), (3.4, 5.8, 0x274a50)],
            feature: Some(Feature { kind: Kind::Keystone, width: 8.6, y: 0.9, top: 13.2, color: 0x4aa294 }),
            doors: &[(-12., 3.)],
            canopy: Some(Canopy { color: 0x77736b, out: 1.6, height: 3.2, tall: 0.4, ..CANOPY }),
            stair: Some(Porch { at: -22., width: 6.6, color: 0x2f9c76 }),
            square: Some(Square { paving: Paving::Blocks, span: (-32., 20.), out: 14., landing: 0.15, lamps: &[(-16.5, 5.), (10., 6.)], ..SQUARE }),
            name: Name { color: 0x4f7fb0, width: 10., y: Some(14.1), ..NAME },
            ..FRONT
        },
        // Jeongwang. A great white arch between dark gridded glass.
        ("K4", "455") => Front {
            at: 18.,
            length: 52.,
            depth: 2.,
            top: 12.,
            wall: 0x4a4d4c,
            feature: Some(Feature { kind: Kind::Arch, width: 19., y: 0., top: 16.4, color: 0xe6e5e0 }),
            doors: &[(0., 8.)],
            vault: Some(Vault { rise: 2.7, color: 0x8d8074 }),
            square: Some(Square {
                paving: Paving::Ochre,
                span: (-28., 28.),
                out: 22.,
                landing: 0.15,
                beds: &[(-25., -11., 3., 7.), (11., 25., 3., 7.)],
                lamps: &[(-10., 7.), (10., 7.)],
                glass: Some((0., 11., 11.)),
                bollards: true,
                ..SQUARE
            }),
            name: Name { style: Style::Dome, color: 0xe8ebe4, width: 6.4, y: Some(14.3), ..NAME },
            ..FRONT
        },
        // Oido. Stepped white building with a glazed half drum above the porch
        // (#46319). It stands south of the platforms on the map.
        ("K4", "456") => Front {
            sides: &[-1.],
            at: -92.,
            blocks: &[(-8.6, 7., 13.4, 1.6), (8.6, 7., 13.4, 1.6), (-18.5, 11., 12.2, 2.8), (19.5, 12., 9.2, 2.8)],
            length: 64.,
            depth: 10.,
            gap: Some(4.),
            top: 11.4,
            wall: 0xe6e6e1,
            ribbons: &[(4.6, 6.2, 0x3f7f78)],
            feature: Some(Feature { kind: Kind::Drum, width: 9., y: 3.9, top: 14.6, color: 0x4c8f86 }),
            doors: &[(0., 9.)],
            // Exit 2 in the end wall: white tiled posts, a brow clad again in dark
            // ribbed metal and broad stairs (#46321, #46320, #32255).
            portal: Some(Portal { o: -4.4, width: 6., head: 0x55585b }),
            canopy: Some(Canopy { color: 0x8b8d8c, out: 3.6, height: 3.6, ..CANOPY }),
            name: Name { color: 0x3b6fc4, width: 9., y: Some(15.6), ..NAME },
            ..FRONT
        },
        _ => return None,
    })
}
/// The opposite side where it looks different.
fn back_front_of(c: &Course, st: &Platform) -> Option<Front> {
    // Surisan, side of exit 1. Stairs along the wall lead to the green footbridge
    // over the road and on to the hall (#44222, #44230, #44233, #44235).
    (station_key(&c.line.code, &st.stop.code) == ("K4", "445")).then(|| Front {
        sides: &[-1.],
        at: 72.,
        length: 62.,
        depth: 3.4,
        top: 16.,
        wall: 0xd6d3ca,
        ribbons: &[(8.8, 11., 0x3f5a62)],
        square: Some(Square { span: (-30., 44.), out: 8., lamps: &[(-20., 6.), (40., 6.)], ..SQUARE }),
        tubes: &[
            Tube { from: (36., 0.), to: (20.5, 5.9), out: 1.6, open: false },
            Tube { from: (15.5, 5.9), to: (5., 9.9), out: 1.6, open: false },
            Tube { from: (5., 9.9), to: (-8., 9.9), out: 1.6, open: false },
        ],
        bridge: Some(Bridge { at: 18., reach: 22.6, deck: 5.9, pier: 12.6, color: 0x4f9d6e, turn: -1. }),
        name: Name { style: Style::Slats, color: 0xe4e6e3, text: Some(0x2f66b4), width: 9., at: -12., ..NAME },
        ..FRONT
    })
}
/// Way in under an open deck: a small house with one glazed door. It stands against
/// the wall of the hall under the tracks and reaches out past the edge of the deck.
fn kiosk(side: &'static [f64], at: f64, exit: &'static str, wall: u32, finish: Wall, paving: Paving) -> Front {
    Front {
        sides: side,
        at,
        length: 9.6,
        depth: 2.6,
        gap: Some(0.12),
        top: 4.5,
        wall,
        finish,
        doors: &[(0., 5.)],
        square: Some(Square { paving, span: (-8., 8.), out: 9., ..SQUARE }),
        exit: Some(exit),
        ..FRONT
    }
}
const LEFT: &[f64] = &[-1.];
const RIGHT: &[f64] = &[1.];
const DAEYAMI_WAY: f64 = if WEB_LOOK { 24. } else { 17. };
/// Ways in at the numbered exits of the map. No photograph shows exits 2 to
/// 5 of Wondang, so they share the plain house. At Daeyami the wall beside the
/// underpass is brick (#28697). The map has both exits at 24 m, where the houses
/// would reach into the road, so they stand 7 m before it against the hall.
fn kiosks(c: &Course, st: &Platform) -> Vec<Front> {
    match station_key(&c.line.code, &st.stop.code) {
        ("K3", "316") => [(RIGHT, 17., "2"), (RIGHT, -35., "3"), (LEFT, -40., "4"), (LEFT, 12., "5")]
            .map(|(side, at, exit)| kiosk(side, at, exit, 0xcfd1cd, Wall::Panel, Paving::Slabs))
            .into(),
        ("K4", "446") => [(LEFT, DAEYAMI_WAY, "1"), (RIGHT, DAEYAMI_WAY, "2")]
            .map(|(side, at, exit)| kiosk(side, at, exit, 0x9a5f4c, Wall::Brick, Paving::Brick))
            .into(),
        _ => vec![],
    }
}
/// Footprints on the map that the fronts at Banwol and Ansan replace.
pub fn front_site(line: &str, x: f64, z: f64) -> bool {
    match (x as i32, z as i32) {
        (-6568, 28211) => line == "K4",
        (-16674, 26494) => matches!(line, "K4" | "Kd"),
        _ => false,
    }
}
/// Exits whose steps and roof belong to the front of the building.
pub fn front_mouth(line: &str, station: &str, exit: &str) -> bool {
    if super::house_doors_metro::built(line, station, exit) {
        return true;
    }
    // These fronts are only there on Line 1 (daebang_hall.rs, singil_front.rs, gyeongin.rs and others).
    !crate::material::WEB_LOOK && line.starts_with("K1") && matches!((station, exit), ("대방", "6") | ("서동탄" | "서정리" | "진위" | "세류" | "소사" | "신길" | "신창" | "안양", "1") | ("광운대" | "아산" | "온양온천" | "전곡" | "녹천" | "석수" | "당정" | "부개" | "방학", _) | ("개봉", _) | ("화서", "1" | "4") | ("월계", "3") | ("관악", "2") | ("독산" | "금천구청", "1") | ("오류동", "1" | "2" | "3") | ("회기", "1" | "2") | ("회룡" | "석계", "5") | ("청산", "2") | ("남영", "1"))
        || !crate::material::WEB_LOOK && (line, station, exit) == ("K3", "대곡", "5")
        || matches!(line, "K3" | "K4") && matches!(station, "원당" | "대야미" | "불암산" | "상계" | "창동")
        || matches!((line, station, exit), ("K4" | "Kd", "안산" | "중앙" | "고잔" | "정왕", _) | ("K4" | "Kd", "한대앞" | "오이도", "2") | ("K4" | "Kd", "초지", "1") | ("K4", "상록수", _) | ("K4", "신길온천", "1" | "2") | ("K4", "수리산", _))
}

fn font(px: f64) -> Font {
    Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, px)
}
/// Printed name of the station. Letters on a frame leave the rest open.
fn name_sign(b: &Batch, st: &Platform, name: &Name) -> Mat {
    let id = format!("Seoul station front {}{}", b.course.line.code, st.stop.code);
    let key = mat(&id);
    if b.kit.has(key) {
        return key;
    }
    let plain = name.style == Style::Letters;
    let dome = name.style == Style::Dome;
    let map = canvas_map(1024., 384., |g, w, h| {
        g.clear_rect(0., 0., w, h);
        if dome {
            g.set_fill_style(css("#3f8a70"));
            g.begin_path();
            g.ellipse(w / 2., h * 0.78, w / 2., h * 0.78, 0., PI, 0.);
            g.fill();
            g.set_fill_style(hex(name.color));
            g.begin_path();
            g.ellipse(w / 2., h * 0.78, w * 0.46, h * 0.7, 0., PI, 0.);
            g.fill();
            g.set_fill_style(css("#2a2d2a"));
            g.fill_rect(0., h * 0.78, w, h * 0.22);
        } else if !plain {
            g.set_fill_style(hex(name.color));
            g.fill_rect(0., 0., w, h);
            if name.style == Style::Slats {
                g.set_fill_style(css("#a9b0b2"));
                for y in js::upto(10., h, 30.) {
                    g.fill_rect(0., y, w, 7.);
                }
            }
        }
        g.set_text_align(Align::Center);
        g.set_text_baseline(Baseline::Middle);
        g.set_fill_style(hex(if plain {
            name.color
        } else if dome {
            0x2c5a80
        } else {
            name.text.unwrap_or(0xf4f6f6)
        }));
        let letters: Vec<_> = st.stop.name.chars().chain(['역']).collect();
        let count = letters.len() as f64;
        let pitch = js::min(230., (w - 120.) / count);
        g.set_font(font(js::min(218., pitch * 1.02)));
        for (i, t) in letters.iter().enumerate() {
            let x = w / 2. + (i as f64 - (count - 1.) / 2.) * pitch;
            g.fill_text(t.encode_utf8(&mut [0; 4]), x, if dome { h * 0.46 } else { h * 0.36 }, None);
        }
        if dome {
            g.set_fill_style(css("#e8c65a"));
        }
        g.set_font(font(if dome { 58. } else { 72. }));
        g.fill_text(&format!("{} Station", st.stop.en), w / 2., if dome { h * 0.89 } else { h * 0.82 }, w - 60.);
    });
    let alpha_test = if plain || dome { 0.5 } else { 0. };
    b.kit.set(&id, Material { map: Some(Arc::new(map)), roughness: 0.6, alpha_test, ..Material::standard() });
    key
}
/// Number of the exit behind a door or stairs, by the map. `None` where the doors
/// have not been told apart.
fn exit_number(key: (&str, &str), side: f64, t: f64) -> Option<&'static str> {
    let right = side > 0.;
    Some(match key {
        ("K3", "316") => ["6", "1"][right as usize],
        ("K4", "445") if right => ["3", "2"][(t > 0.) as usize],
        ("K4", "445") => "1",
        ("K4", "448") => [["1", "2"], ["3", "4"]][(t > 0.) as usize][right as usize],
        ("K4", "450" | "451") if t == 0. => ["2", "1"][right as usize],
        ("K4", "455") => ["1", "2"][right as usize],
        // Of the two ways in only the stairs under the round roof have a number.
        ("K4", "454") if t < -20. => ["1", "2"][right as usize],
        ("K4", "450" | "454") => "",
        _ => return None,
    })
}
fn porch_sign(b: &Batch, st: &Platform, exit: &str) -> Mat {
    exit_board(b, &b.course.line.code, &st.stop, exit)
}

/// One face of the building. `t` runs along the track, `h` is the height
/// above the street and `o` the distance in front of the wall.
struct Face<'a> {
    b: &'a Batch,
    mid: f64,
    dir: f64,
    street: f64,
    out: f64,
    s: f64,
}
impl Face<'_> {
    fn y(&self, h: f64) -> f64 {
        self.street + h
    }
    fn at(&self, t: f64) -> f64 {
        self.mid + t * self.dir
    }
    fn span(&self, t0: f64, t1: f64) -> [f64; 2] {
        let [a, z] = [self.at(t0), self.at(t1)];
        if a > z { [z, a] } else { [a, z] }
    }
    fn point(&self, t: f64, h: f64, o: f64) -> Vector3 {
        self.b.coord(self.at(t), self.out + self.s * o, self.y(h))
    }
    fn block(&self, key: Mat, t: f64, h: f64, o: f64, along: f64, tall: f64, deep: f64, color: u32) {
        self.b.box_(key, self.at(t), self.out + self.s * o, self.y(h), deep, tall, along, color);
    }
    fn strip(&self, key: Mat, t0: f64, t1: f64, h0: f64, h1: f64, o: f64, color: u32, pitch: f64) {
        let [a, z] = self.span(t0, t1);
        let x = self.out + self.s * o;
        self.b.sweep(key, a, z, &[P(x, self.y(h0)), P(x, self.y(h1))], color, pitch, 6.);
    }
    /// Broad stairs in two flights between two walls, partly in front of the
    /// building. The round glass roof is narrower and rests on deep soffits (#44474).
    fn porch(&self, &Porch { at, width: w, color }: &Porch, depth: f64, wall: u32) {
        const FRAME: u32 = 0x3d5f58;
        let panel = Wall::Panel.material();
        let (head, front) = (PORCH_HEAD, PORCH_OUT);
        let long = front + depth;
        let mid = front - long / 2.;
        // The roof spans the middle, a soffit fills both sides.
        let r = w * 0.36;
        for k in [-1., 1.] {
            self.block(panel, at + k * (w / 2. + 0.3), head / 2. - 0.3, mid, 0.6, head + 0.6, long, wall);
            let side = at + k * (r + (w / 2. + 0.6 - r) / 2.);
            self.block(panel, side, head + 0.35, mid + 0.1, w / 2. + 0.6 - r, 0.9, long + 0.2, wall);
            for i in js::range(0., 4.) {
                self.block(Mat::LIGHT, side, head - 0.12, front - (i + 0.5) * long / 4., 0.24, 0.03, 0.24, 0xfff3d6);
            }
        }
        let (flight, rise) = (12., 0.165);
        let landing = 1.3;
        let tread = (long - landing - 0.3) / (2. * flight);
        for i in js::range(0., flight * 2.) {
            let up = (i + 1.) * rise;
            let o = front - 0.2 - i * tread - if i >= flight { landing } else { 0. };
            let deep = tread + if i == flight - 1. { landing } else { 0. };
            let tone = if i % 2. == 0. { 0xc3bdb2 } else { 0xb7b1a6 };
            self.block(Mat::CEMENT, at, up / 2. - 0.3, o - deep / 2., w, up + 0.6, deep, tone);
        }
        let top = flight * 2. * rise;
        // Railings on both walls and down the middle.
        for k in [-1., 0., 1.] {
            let x = at + k * (w / 2. - 0.12);
            let bend = [
                (front - 0.2, 0.),
                (front - 0.2 - (flight - 1.) * tread, flight * rise),
                (front - 0.2 - flight * tread - landing, flight * rise),
                (-depth + 0.1, top),
            ];
            for pair in bend.windows(2) {
                let end = |(o, h): (f64, f64)| self.point(x, h + 0.9, o);
                self.b.rod(Mat::STEEL, end(pair[0]), end(pair[1]), 0.03, 0xc9cdcc, 0.);
            }
            if k == 0. {
                for (o, h) in bend {
                    self.block(Mat::STEEL, x, h + 0.45, o, 0.05, 0.9, 0.05, 0xc9cdcc);
                }
            }
        }
        // Lit windows of the hall over the last step.
        let gap = head - top;
        self.block(Mat::BASE, at, head - gap / 2. + 0.3, -depth + 0.06, w, gap + 0.6, 0.06, 0xb9d3d2);
        for i in js::range_to(0., 6.) {
            self.block(Mat::STEEL, at + (i / 6. - 0.5) * w, head - gap / 2., -depth + 0.1, 0.07, gap, 0.05, FRAME);
        }
        self.block(Mat::PAINT, at, head + 0.45, front + 0.06, r * 2., 0.72, 0.18, 0x2467b5);
        let n = 10.;
        let ring = |i: f64, o: f64| self.point(at - js::cos(i * PI / n) * r, head + 0.8 + js::sin(i * PI / n) * r, o);
        let bays = js::max(2., js::round(long / 1.25));
        let end = front + 0.2;
        for i in js::range(0., n) {
            self.b.quad(SKYLIGHT, ring(i, end), ring(i + 1., end), ring(i + 1., -depth), ring(i, -depth), color, 1.);
            for j in js::range_to(0., bays) {
                let o = end - (depth + end) * j / bays;
                self.b.rod(Mat::STEEL, ring(i, o), ring(i + 1., o), 0.05, FRAME, 0.);
            }
            for o in [end - 0.04, -depth + 0.02] {
                let hub = self.point(at, head + 0.8, o);
                self.b.quad(SKYLIGHT, ring(i, o), ring(i + 1., o), hub, hub, color, 1.);
            }
        }
        for i in [2.5, 5., 7.5] {
            self.b.rod(Mat::STEEL, self.point(at, head + 0.8, end), ring(i, end), 0.04, FRAME, 0.);
        }
    }
    /// Broad stairs through the end wall at `end`, under a brow on two square posts.
    fn portal(&self, &Portal { o, width: w, head: brow }: &Portal, end: f64, wall: u32, sign: Mat) {
        let b = self.b;
        let panel = Wall::Panel.material();
        let (head, out) = (PORTAL_HEAD, PORTAL_OUT);
        let (steps, rise, tread) = (24., 0.165, 0.32);
        let front = end + out - 0.5;
        let back = front - steps * tread - 1.6;
        let mid = (end + out + back) / 2.;
        let long = end + out - back;
        for k in [-1., 1.] {
            // The post ends the side wall of the stairs.
            self.block(panel, mid, head / 2. - 0.3, o + k * (w / 2. + 0.15), long, head + 0.6, 0.3, wall);
            self.block(panel, end + out - 0.35, head / 2. - 0.3, o + k * (w / 2. + 0.35), 0.7, head + 0.6, 0.7, wall);
        }
        self.block(Mat::BASE, mid, head + 0.05, o, long, 0.1, w + 0.2, 0xe3dcc6);
        for (i, j) in [(0., -1.), (0., 1.), (1., -1.), (1., 1.)] {
            let t = end + out - 1.6 - i * 2.6;
            self.block(Mat::PAINT, t, head - 0.01, o + j * w * 0.22, 1.5, 0.03, 1.7, 0xd9a59c);
            self.block(Mat::LIGHT, t, head - 0.03, o + j * w * 0.22, 0.6, 0.03, 0.9, 0xfff3d6);
        }
        // The brow juts out over the pavement.
        let ribbed = Wall::Ribbed.material();
        let (deep, tall) = (out + 1.8, 2.7);
        self.block(ribbed, end + deep / 2., head + 0.1 + tall / 2., o, deep, tall, w + 1.5, brow);
        self.block(Mat::PAINT, end + deep / 2., head + 0.08, o, deep + 0.02, 0.06, w + 1.52, 0x3a3c3e);
        self.block(Mat::STEEL, end + deep / 2., head + 0.12 + tall, o, deep + 0.12, 0.12, w + 1.62, 0x46494b);
        let yaw = if self.dir > 0. { PI } else { 0. };
        b.face(sign, self.at(end + deep + 0.05), self.out + self.s * o, self.y(head + 0.5), w, w / 8., yaw, WHITE, 0.);
        for i in js::range(0., steps) {
            let up = (i + 1.) * rise;
            let tone = if i % 2. == 0. { 0xb4b1aa } else { 0xa8a59e };
            self.block(Mat::CEMENT, front - (i + 0.5) * tread, up / 2. - 0.4, o, tread, up + 0.8, w, tone);
        }
        let top = steps * rise;
        self.block(Mat::CEMENT, (front - steps * tread + back) / 2., top / 2. - 0.4, o, 1.6, top + 0.8, w, 0xb4b1aa);
        self.block(Mat::CEMENT, end + out - 0.1, -0.35, o, 0.8, 0.82, w + 1.4, 0xb4b1aa);
        for k in [-1., 0., 1.] {
            let x = o + k * (w / 2. - 0.1);
            let foot = self.point(front, 0.9, x);
            let high = self.point(front - steps * tread, top + 0.9, x);
            b.rod(Mat::STEEL, foot, high, 0.03, 0xc9cdcc, 0.);
            if k == 0. {
                for i in js::range_to(0., 4.) {
                    self.block(Mat::STEEL, front - steps * tread * i / 4., top * i / 4. + 0.45, x, 0.05, 0.9, 0.05, 0xc9cdcc);
                }
            }
        }
        // Light of the hall over the last step.
        self.block(Mat::BASE, back + 0.05, (top + head) / 2., o, 0.06, head - top, w, 0xe0e3dc);
        self.block(Mat::LIGHT, back + 0.6, head - 0.04, o, 0.3, 0.04, w * 0.7, 0xfff3d6);
    }
    fn arcade(&self, &Arcade { at, width: w, drum, color }: &Arcade, top: f64, depth: f64, wall: u32) {
        let b = self.b;
        let brick = Wall::Brick.material();
        let tall = top + 2.1;
        // Curved brick. The courses run on from facet to facet.
        let (r, n, pitch) = (2.15, 24., Wall::Brick.pitch());
        let spot = |i: f64, h: f64| {
            let turn = i / n * PI * 2.;
            (self.point(drum + js::cos(turn) * r, h, js::sin(turn) * r - 1.3), [h / pitch, turn * r / pitch])
        };
        for i in js::range(0., n) {
            b.quad_uv(brick, [spot(i, -1.2), spot(i + 1., -1.2), spot(i + 1., tall), spot(i, tall)], wall);
        }
        for h in [6.2, 8., tall] {
            b.pole(Mat::PAINT, self.at(drum), self.out - self.s * 1.3, self.y(h), 2.17, 0.06, 0x6b4d46);
        }
        // Twelve steps up to the doors, between dark panels.
        let steps = 12.;
        for i in js::range(0., steps) {
            let rise = (i + 1.) * 0.165;
            self.block(Mat::CEMENT, at, rise / 2. - 0.3, 0.6 - (i + 0.5) * 0.32, w, rise + 0.6, 0.32, 0xa9a69f);
        }
        let landing = steps * 0.165;
        let back = 0.6 - steps * 0.32;
        self.block(Mat::CEMENT, at, landing / 2. - 0.3, (back - depth) / 2., w, landing + 0.6, depth + back, 0xa9a69f);
        self.block(Mat::BASE, at, landing + 1.3, -depth + 0.1, w, 2.6, 0.06, 0xe0b45c);
        self.block(Mat::PAINT, at, landing + 2.86, -depth + 0.2, w, 0.6, 0.18, 0x24407c);
        for k in [-1., 1.] {
            self.block(Mat::STEEL, at + k * (w / 2. + 0.1), 2.6, -depth / 2., 0.2, 5.8, depth, 0x565a5c);
            let rail = |o: f64, h: f64| self.point(at + k * (w / 2. - 0.12), h, o);
            b.rod(Mat::STEEL, rail(0.9, 0.95), rail(back, landing + 0.95), 0.03, 0xb5b9b8, 0.);
        }
        // Each roof bends over ribs on two rows of posts, with clear sheets along the crown.
        let n = 8.;
        for (from, to, spring, rise, bays) in [(-0.4, 5.4, 4.5, 0.95, 3.), (4.8, 15.6, 6.2, 1.25, 4.)] {
            let half = w / 2. + if spring > 5. { 1.5 } else { 0.9 };
            let arch = |i: f64, o: f64| {
                let u = i / n * 2. - 1.;
                self.point(at + u * half, spring + rise * (1. - u * u), o)
            };
            for i in js::range(0., n) {
                let clear = i == 3. || i == 4.;
                let (key, tint) = if clear { (SKYLIGHT, 0xd9d6c6) } else { (Mat::PAINT, 0x9c9ea0) };
                b.quad(key, arch(i, from), arch(i + 1., from), arch(i + 1., to), arch(i, to), tint, 1.);
                b.quad(key, arch(i, to), arch(i + 1., to), arch(i + 1., from), arch(i, from), tint, 1.);
                for j in js::range_to(0., bays) {
                    let o = from + (to - from) * j / bays;
                    b.rod(Mat::PAINT, arch(i, o), arch(i + 1., o), 0.07, color, 0.);
                }
            }
            for k in [-1., 1.] {
                let edge = |o: f64| self.point(at + k * w / 2., spring + 0.1, o);
                b.rod(Mat::PAINT, edge(from), edge(to), 0.1, color, 0.);
                for o in [from + 0.9, to - 0.9] {
                    b.pole(Mat::PAINT, self.at(at + k * w / 2.), self.out + self.s * o, self.y((spring - 0.3) / 2.), 0.13, spring + 0.5, color);
                }
            }
        }
    }
    /// A deep pale fascia round the entrance, the hip roof and its lantern.
    fn pavilion(&self, g: &Pavilion, top: f64, depth: f64) {
        let b = self.b;
        let &Pavilion { at: t, length: l, fascia, tiles, lantern } = g;
        let over = 1.5;
        let front = over;
        let back = -depth - 0.4;
        let h = top + 0.12;
        self.block(Mat::PAINT, t, h - 0.42, (front + back) / 2., l + 2. * over, 0.84, front - back, fascia);
        // Four slopes up to a flat ridge.
        let rise = 2.1;
        let run = 5.;
        let ring = |k: f64, y: f64| {
            [[-1., front - k], [1., front - k], [1., back + k], [-1., back + k]]
                .map(|[e, o]| self.point(t + e * (l / 2. + over - 0.15 - k), y, o))
        };
        let low = ring(0.15, h);
        let high = ring(run, h + rise);
        for i in 0..4 {
            let j = (i + 1) % 4;
            b.quad(ROOF_DECK, low[i], low[j], high[j], high[i], tiles, 1.);
            b.rod(Mat::BASE, low[i], high[i], 0.09, 0x6b4b3e, 0.);
        }
        b.quad(Mat::CEMENT, high[0], high[1], high[2], high[3], 0x8b8f8a, 1.);
        self.block(Mat::PAINT, t, h + rise + 0.35, (front + back) / 2., l - 2. * run - 1., 0.9, front - back - 2. * run - 0.6, lantern);
        self.block(Mat::STEEL, t, h + rise + 0.84, (front + back) / 2., l - 2. * run - 0.6, 0.08, front - back - 2. * run - 0.2, 0xb9cfc9);
        // Pale piers splay out under the eaves on both sides of the doors.
        for k in [-1., 1.] {
            b.rod(Mat::PAINT, self.point(t + k * 5.4, -0.2, 0.95), self.point(t + k * 4.7, h - 0.8, 0.5), 0.62, 0xc9cfca, 0.5);
        }
    }
    fn footbridge(&self, &Bridge { at: t, reach: r, deck: y, pier, color, turn }: &Bridge) {
        const GLASS: u32 = 0x8fa9ab;
        const RAIL: u32 = 0x6d7675;
        const ROOF: u32 = 0xb3b5b0;
        let b = self.b;
        let (w, half, head) = (3., 1.5, y + 2.75);
        // The deck ends in a landing, where the flight and the lift stand.
        let end = r + w;
        let n = js::round(end / 2.3);
        self.block(Mat::PAINT, t, y - 0.42, end / 2., w, 0.84, end, color);
        self.block(Mat::CEMENT, t, y + 0.02, end / 2., w - 0.1, 0.06, end, 0xa9a8a2);
        self.block(Mat::PAINT, t, head + 0.1, end / 2. + 0.2, w + 1.1, 0.2, end + 0.5, ROOF);
        self.block(Mat::BASE, t, head - 0.03, end / 2. + 0.1, w + 0.7, 0.06, end + 0.2, 0x8d908c);
        for k in [-1., 1.] {
            let u = t + k * half;
            for i in js::range_to(0., n) {
                self.block(Mat::PAINT, u, (y + head) / 2., end * i / n - if i == n { 0.07 } else { 0. }, 0.14, head - y, 0.14, color);
            }
            let to = if k == turn { r } else { end };
            self.block(Mat::GLASS, u, y + 1.95, to / 2., 0.03, 1.5, to, GLASS);
            for h in [0.3, 0.62, 0.94, 1.16] {
                self.block(Mat::STEEL, u, y + h, to / 2., 0.05, 0.05, to, RAIL);
            }
            if k == turn {
                self.block(Mat::PAINT, u, head - 0.12, r + half, 0.14, 0.24, w, color);
            }
        }
        self.block(Mat::GLASS, t, y + 1.95, end, w, 1.5, 0.03, GLASS);
        for h in [0.3, 0.62, 0.94, 1.16] {
            self.block(Mat::STEEL, t, y + h, end, w, 0.05, 0.05, RAIL);
        }
        // Round piers with a cross head on both pavements.
        for o in [pier, r + 0.55] {
            b.rod(Mat::PAINT, self.point(t, -0.8, o), self.point(t, y - 1.2, o), 0.36, color, 0.);
            self.block(Mat::PAINT, t, y - 1.02, o, w - 0.2, 0.4, 0.8, color);
        }
        // The flight goes down along the far pavement.
        let (run, a, o, wide) = (y * 1.75, t + turn * half, r + half + 0.1, 2.);
        let steps = js::round(y / 0.17);
        for i in js::range(0., steps) {
            let (at, h) = (a + turn * run * (i + 0.5) / steps, y * (1. - (i + 1.) / steps) + 0.05);
            self.block(Mat::CEMENT, at, h, o, run / steps + 0.04, 0.16, wide, 0xaaa79f);
        }
        for k in [-1., 1.] {
            let side = |q: f64, h: f64| self.point(a + turn * run * q, y * (1. - q) + h, o + k * (wide / 2. + 0.06));
            b.quad(Mat::PAINT, side(0., -0.36), side(1., -0.1), side(1., 0.26), side(0., 0.26), color, 1.);
            for h in [0.62, 1.1] {
                b.rod(Mat::STEEL, side(0., h), side(1., h), 0.05, RAIL, 0.);
            }
            for i in js::range_to(0., 5.) {
                b.rod(Mat::PAINT, side(i / 5., 0.1), side(i / 5., 2.5), 0.1, color, 0.);
            }
            b.quad(Mat::GLASS, side(0., 1.15), side(1., 1.15), side(1., 2.45), side(0., 2.45), GLASS, 1.);
        }
        let lid = |q: f64, k: f64, h: f64| self.point(a + turn * run * q, y * (1. - q) + h, o + k * (wide / 2. + 0.45));
        for (h, color) in [(2.52, 0x8d908c), (2.68, ROOF)] {
            b.quad(Mat::PAINT, lid(-0.02, -1., h), lid(1.04, -1., h), lid(1.04, 1., h), lid(-0.02, 1., h), color, 1.);
        }
        for k in [-1., 1.] {
            b.quad(Mat::PAINT, lid(-0.02, k, 2.52), lid(1.04, k, 2.52), lid(1.04, k, 2.68), lid(-0.02, k, 2.68), ROOF, 1.);
        }
        // Glazed lift with a pale head behind the landing.
        let (lift, top, q) = (t - turn * (half + 1.25), head + 1.4, r + half);
        self.block(Mat::GLASS, lift, top / 2., q, 2.3, top, 2.3, 0xa9c0c0);
        self.block(Mat::STEEL, lift, top / 2., q - 0.6, 0.2, top, 0.2, 0x59625f);
        self.block(Mat::PAINT, lift, 1.35, q, 1.7, 2.4, 1.7, 0x8f9a98);
        for u in [-1., 1.] {
            for v in [-1., 1.] {
                self.block(Mat::STEEL, lift + u * 1.15, top / 2., q + v * 1.15, 0.14, top, 0.14, 0x9aa09d);
            }
        }
        for h in js::upto(2.4, top - 1., 2.4) {
            self.block(Mat::STEEL, lift, h, q, 2.36, 0.1, 2.36, 0x9aa09d);
        }
        self.block(Wall::Panel.material(), lift, top - 0.3, q, 2.5, 1.7, 2.5, 0xc3b8a4);
    }
    fn tube(&self, g: &Tube, sign: Mat) {
        const PALE: u32 = 0xe0ddd4;
        const FRAME: u32 = 0x4b5553;
        const STRUT: u32 = 0x3f9a7c;
        let b = self.b;
        let ((t0, h0), (t1, h1)) = (g.from, g.to);
        let (run, rise, half) = (t1 - t0, h1 - h0, 1.3);
        let p = |q: f64, h: f64, o: f64| self.point(t0 + run * q, h0 + rise * q + h, g.out + o);
        // Floor, pale edges and a flat roof that hangs over.
        for h in [-0.55, -0.02] {
            b.quad(Mat::CEMENT, p(0., h, -half), p(1., h, -half), p(1., h, half), p(0., h, half), 0xb4b1a8, 1.);
            b.quad(Mat::CEMENT, p(0., h, half), p(1., h, half), p(1., h, -half), p(0., h, -half), 0xb4b1a8, 1.);
        }
        for (h, color) in [(2.85, 0xc9c6bc), (3.1, 0x9d9c92)] {
            let e = half + 0.5;
            if g.open {
                b.quad(SKYLIGHT, p(0., h, -e), p(1., h, -e), p(1., h, e), p(0., h, e), 0xe8eeee, 1.);
                continue;
            }
            b.quad(Mat::PAINT, p(0., h, -e), p(1., h, -e), p(1., h, e), p(0., h, e), color, 1.);
            b.quad(Mat::PAINT, p(0., h, e), p(1., h, e), p(1., h, -e), p(0., h, -e), color, 1.);
        }
        if g.open {
            // Pale ribs across the roof.
            for i in js::range_to(0., 6.) {
                b.rod(Mat::PAINT, p(i / 6., 3., -half - 0.5), p(i / 6., 3., half + 0.5), 0.08, 0xe6e8e6, 0.);
            }
        }
        let bays = js::max(1., js::round(run.abs() / 1.6));
        for k in [-1., 1.] {
            let (o, e) = (k * half, k * (half + 0.5));
            for (key, low, high, o, color) in [
                (Mat::PAINT, -0.6, 0.35, o, PALE),
                (Mat::GLASS, 0.35, 2.85, o, 0x6f8a88),
                (Mat::PAINT, 2.85, 3.1, e, if g.open { 0xe6e8e6 } else { 0xa9a89e }),
            ] {
                if g.open && low == 0.35 {
                    continue;
                }
                b.quad(key, p(0., low, o), p(1., low, o), p(1., high, o), p(0., high, o), color, 1.);
                b.quad(key, p(1., low, o), p(0., low, o), p(0., high, o), p(1., high, o), color, 1.);
            }
            for i in js::range_to(0., bays) {
                b.rod(Mat::STEEL, p(i / bays, 0.3, o), p(i / bays, 2.85, o), 0.07, if g.open { 0xdfe2e0 } else { FRAME }, 0.);
            }
            for h in [0.95, 1.9] {
                b.rod(Mat::STEEL, p(0., h, o), p(1., h, o), 0.05, FRAME, 0.);
            }
        }
        let steps = js::round(rise.abs() / 0.17);
        for i in js::range(0., steps) {
            let q = (i + 0.5) / steps;
            self.block(Mat::BASE, t0 + run * q, h0 + rise * (i + 1.) / steps - 0.12, g.out, run.abs() / steps + 0.03, 0.24, half * 2. - 0.1, 0x9b9891);
        }
        if h0 == 0. {
            // A flared slab on leaning posts over the foot, and the blue board.
            let d = js::sign(run);
            self.block(Mat::PAINT, t0 - d * 0.2, 3.5, g.out, 3., 0.34, half * 2. + 1.5, 0xd2cfc6);
            for k in [-1., 1.] {
                b.rod(Mat::PAINT, self.point(t0 - d * 0.1, 0., g.out + k * 1.45), self.point(t0 - d * 0.7, 3.4, g.out + k * 1.45), 0.2, FRAME, 0.);
            }
            self.block(Mat::PAINT, t0 - d * 0.2, 2.75, g.out, 0.08, 0.5, 2.5, 0x2467b5);
            for yaw in [0., PI] {
                b.plate(sign, self.at(t0 - d * 0.2), self.out + self.s * g.out, self.y(2.75), 2.5, 0.42, yaw, 0.06, WHITE);
            }
        } else if g.out < 2. {
            // Slanted struts out of the wall.
            for q in [0.3, 0.8] {
                for k in [-1., 1.] {
                    b.rod(Mat::PAINT, self.point(t0 + run * q + k * 0.2, 3.2, 0.2), p(q + k * 0.9 / run.abs(), -0.5, 0.6), 0.22, STRUT, 0.);
                }
            }
        }
    }
    fn vault(&self, g: &Vault, half: f64, top: f64, deep: f64) {
        let b = self.b;
        let n = 6.;
        let arc = |i: f64, o: f64| [top + 0.15 + js::sin(i * PI / 2. / n) * (g.rise + o), -(1. - js::cos(i * PI / 2. / n)) * deep + o];
        let bays = js::round(half * 2. / 3.1);
        for i in js::range(0., n) {
            let [h, o] = arc(i, 0.);
            let [k, q] = arc(i + 1., 0.);
            b.quad(
                Mat::BASE,
                self.point(-half, h, o),
                self.point(half, h, o),
                self.point(half, k, q),
                self.point(-half, k, q),
                g.color,
                1.,
            );
            let [u, v] = arc(i + 1., 0.05);
            b.rod(Mat::STEEL, self.point(-half, u, v), self.point(half, u, v), 0.05, 0xb3aca2, 0.);
            for j in js::range_to(0., bays) {
                let t = -half + j * half * 2. / bays;
                let [a, c] = arc(i, 0.05);
                b.rod(Mat::STEEL, self.point(t, a, c), self.point(t, u, v), 0.07, 0xb3aca2, 0.);
            }
        }
        self.strip(Mat::PAINT, -half, half, top - 0.35, top + 0.2, 0.1, 0xd9d8d2, 2.);
    }
    fn feature(&self, g: &Feature) {
        let b = self.b;
        let point = |t: f64, h: f64, o: f64| self.point(t, h, o);
        let &Feature { width: w, y: low, top, color, .. } = g;
        let frame = 0x5d6766;
        match g.kind {
            Kind::Grid => {
                self.strip(Mat::BASE, -w / 2., w / 2., low, top, 0.1, color, 2.);
                self.strip(Mat::GLASS, -w / 2., w / 2., low, top, 0.14, 0xa9c6ca, 2.);
                let n = js::round(w / 1.35);
                let m = js::round((top - low) / 1.3);
                for i in js::range_to(0., n) {
                    self.block(Mat::STEEL, (i / n - 0.5) * w, (low + top) / 2., 0.16, 0.08, top - low, 0.1, frame);
                }
                for i in js::range_to(0., m) {
                    self.block(Mat::STEEL, 0., low + (top - low) * i / m, 0.16, w, 0.08, 0.1, frame);
                }
            }
            Kind::Keystone => {
                // Narrow at the foot, a half circle at the head.
                let r = w / 2.;
                let spring = top - r;
                let n = 10.;
                let reach = |h: f64| {
                    if h < spring {
                        r * (0.56 + 0.44 * (h - low) / (spring - low))
                    } else {
                        js::sqrt(js::max(0., r * r - js::pow(h - spring, 2.)))
                    }
                };
                let mut hs = vec![low, low + (spring - low) * 0.34, low + (spring - low) * 0.67, spring];
                hs.extend(js::range(0., n / 2.).map(|i| spring + r * js::sin((i + 1.) * PI / n)));
                for i in 1..hs.len() {
                    let [p, q] = [hs[i - 1], hs[i]];
                    let [u, v] = [reach(p), reach(q)];
                    b.quad(Mat::BASE, point(-u, p, 0.12), point(u, p, 0.12), point(v, q, 0.12), point(-v, q, 0.12), color, 1.);
                    for k in [-1., 1.] {
                        b.rod(Mat::PAINT, point(k * u, p, 0.2), point(k * v, q, 0.2), 0.16, 0xd9d6d0, 0.);
                    }
                    if i < 5 {
                        self.block(Mat::STEEL, 0., p, 0.17, u * 2., 0.09, 0.1, frame);
                    }
                }
                for k in [-0.5, 0., 0.5] {
                    let side = k != 0.;
                    let head = point(k * r * if side { 1.1 } else { 1. }, spring + if side { r * 0.7 } else { r * 0.95 }, 0.17);
                    b.rod(Mat::STEEL, point(k * r * 0.9, low, 0.17), head, 0.045, frame, 0.);
                }
                // White wall behind the round head, above the parapet.
                for i in 4..hs.len() {
                    let foot = js::max(hs[i - 1], top - 1.3);
                    if foot >= hs[i] {
                        continue;
                    }
                    let u = reach(foot) + 0.8;
                    let v = reach(hs[i]) + 0.8 * if i == hs.len() - 1 { 0. } else { 1. };
                    b.quad(
                        Mat::PAINT,
                        point(-u, foot, 0.06),
                        point(u, foot, 0.06),
                        point(v, hs[i] + 0.3, 0.06),
                        point(-v, hs[i] + 0.3, 0.06),
                        0xdedad4,
                        1.,
                    );
                }
            }
            Kind::Drum => {
                let r = w / 2.;
                let n = 9.;
                let p = |i: f64, h: f64, k: f64| {
                    let turn = i * PI / n;
                    point(-js::cos(turn) * r * k, h, js::sin(turn) * r * k * 0.86)
                };
                for i in js::range(0., n) {
                    let j = i + 1.;
                    let eave = top - 1.7;
                    b.quad(Mat::BASE, p(i, low, 1.), p(j, low, 1.), p(j, eave, 1.), p(i, eave, 1.), color, 1.);
                    b.quad(Mat::PAINT, p(i, eave, 1.05), p(j, eave, 1.05), p(j, top, 1.05), p(i, top, 1.05), 0xe6e6e1, 1.);
                    b.quad(Mat::CEMENT, p(i, top, 1.05), p(j, top, 1.05), point(0., top, 0.), point(0., top, 0.), 0xa9aaa6, 1.);
                    if i > 0. {
                        b.rod(Mat::STEEL, p(i, low, 1.01), p(i, eave, 1.01), 0.05, frame, 0.);
                    }
                    for h in [low + 2.2, low + 4.4, low + 6.6] {
                        if h < top - 2. {
                            b.rod(Mat::STEEL, p(i, h, 1.01), p(j, h, 1.01), 0.045, frame, 0.);
                        }
                    }
                }
            }
            Kind::Arch => {
                // Ring of white panels in front of a pale recess.
                let r = w / 2.;
                let inner = r * 0.7;
                let spring = top - r;
                let n = 14.;
                let deep = 2.4;
                let ring = |k: f64, q: f64, o: f64| {
                    let turn = k * PI / n;
                    point(-js::cos(turn) * q, spring + js::sin(turn) * q, o)
                };
                for i in js::range(0., n) {
                    let j = i + 1.;
                    let panel = Wall::Panel.material();
                    b.quad(panel, ring(i, inner, deep), ring(j, inner, deep), ring(j, r, deep), ring(i, r, deep), color, 1.2);
                    b.quad(Mat::PAINT, ring(i, r, deep), ring(j, r, deep), ring(j, r, -1.), ring(i, r, -1.), 0xd2d2cc, 1.);
                    b.quad(Mat::PAINT, ring(i, inner, 0.), ring(j, inner, 0.), ring(j, inner, deep), ring(i, inner, deep), 0xc6c6c0, 1.);
                    // Recessed wall inside the arch.
                    let foot = |k: f64| point(-js::cos(k * PI / n) * inner, 3.2, 0.3);
                    b.quad(Wall::Square.material(), ring(i, inner, 0.3), ring(j, inner, 0.3), foot(j), foot(i), 0xd9dad4, 0.8);
                    b.rod(Mat::STEEL, ring(i, inner, deep + 0.02), ring(i, r, deep + 0.02), 0.03, 0x8f9490, 0.);
                }
                for k in [-1., 1.] {
                    let t = k * (r + inner) / 2.;
                    self.block(Wall::Panel.material(), t, (3.4 + spring) / 2., deep / 2., r - inner, spring - 3.4, deep, color);
                    self.block(Mat::BASE, t, 2.95, deep / 2., (r - inner) * 0.86, 0.9, deep * 0.9, 0x262b2c);
                    for q in [-1., 1.] {
                        self.block(Mat::GRANITE, t + q * (r - inner) * 0.36, 1.25, deep - 0.5, 0.5, 2.5, 0.5, 0xb9b7b0);
                    }
                }
                // Glass walls on both sides behind a square grid.
                for k in [-1., 1.] {
                    let from = k * r;
                    let to = k * (r + 15.5);
                    let [p, q] = [js::min(from, to), js::max(from, to)];
                    self.strip(Mat::GLASS, p, q, 2., 11.6, 0.05, 0x5b6768, 2.);
                    for h in js::through(2., 11.7, 1.6) {
                        self.strip(Mat::STEEL, p, q, h - 0.05, h + 0.05, 0.1, 0xa9acab, 2.);
                    }
                    for t in js::through(p, q, 1.55) {
                        self.block(Mat::STEEL, t, 6.8, 0.08, 0.08, 9.6, 0.09, 0xa9acab);
                    }
                }
            }
        }
    }
}

/// Paving, steps, halls and furniture in front of the wall.
fn front_yard(yard: &Yard, square: &Square, halls: &[[f64; 4]], recess: f64, street: f64, deep: f64, wanted: f64) {
    let (a, z) = square.span;
    yard.pave(a, z, recess, square.out, square.paving);
    for &[t, w, low, head] in halls {
        let floor = street + low;
        yard.hall(t, w, recess, floor, head - low, deep, square.leaves);
        let edge = if square.landing > 0. {
            let to = if square.landing > 0.2 { 1.1 } else { 1.5 };
            yard.steps(t, w + 2.4, recess, to, floor);
            if square.ramp > 0. {
                yard.ramp(t - wanted * (w / 2. + 1.2), -wanted * square.ramp, recess + 0.3, 1.5, floor);
            }
            to + 1.4
        } else {
            0.6
        };
        yard.guide((t, edge + 8.), (t, edge));
    }
    let level = |t: f64| yard.ground(t, recess);
    for &(t, w, color) in square.shops {
        yard.shop(t, w, recess, level(t), 3., color);
    }
    for &t in square.vending {
        yard.vending(t, recess - 1.1, level(t));
    }
    for (i, &(from, to, near, far)) in square.beds.iter().enumerate() {
        yard.bed(from, to, near, far, 4490. + i as f64 * 7. + wanted);
    }
    for &(t, o) in square.lamps {
        yard.lamp(t, o);
    }
    if let Some((t, w, reach)) = square.glass {
        yard.glass_roof(t, w, recess + 0.2, recess + reach, 4.9);
    }
    if square.bollards {
        yard.bollards(-7., 7., 2., square.out);
    }
}

impl Front {
    fn middle(&self, st: &Platform, dir: f64, wanted: f64) -> f64 {
        st.d + (self.at + if wanted < 0. { self.slip } else { 0. }) * dir
    }
}
/// The yard before the front of a station with two platforms outside its
/// roads, for a place on the side `s`: from and to along the line, then across
/// it. A road can end it sooner.
pub fn front_paving(c: &Course, st: &Platform, s: f64) -> Option<[f64; 4]> {
    let f = station_front_of(c, st)?;
    let square = f.square.as_ref()?;
    let wanted = s * c.dir * c.layout_sign(st.d);
    let mid = f.middle(st, c.dir, *f.sides.iter().find(|side| **side == wanted)?);
    let reach = st.edge + st.width.unwrap_or(5.8) + f.gap.unwrap_or(0.12) + f.depth;
    let x = if s < 0. { -reach } else { gap_at(c, st.d) + reach };
    let [a, z] = [square.span.0, square.span.1].map(|t| mid + t * c.dir);
    Some([a, z, x, x + s * square.out])
}

/// Street front beside the outer edges `lo` and `hi` of the station.
pub fn station_front(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let c = &*b.course;
    for f in station_front_of(c, st).into_iter().chain(back_front_of(c, st)).chain(kiosks(c, st)) {
        front(b, st, &f, lo, hi);
    }
}
fn front(b: &Batch, st: &Platform, f: &Front, lo: f64, hi: f64) {
    let c = &*b.course;
    let dir = c.dir;
    let street = st.ground.unwrap_or(0.) - c.frame(st.d).y;
    for wanted in f.sides {
        // Sides and offsets are written for the outbound course.
        let s = wanted * dir * c.layout_sign(st.d);
        let edge = if s < 0. { lo } else { hi };
        let inner = edge + s * f.gap.unwrap_or(0.12);
        let out = inner + s * f.depth;
        let yaw = s * PI / 2.;
        let face = Face { b, mid: f.middle(st, dir, *wanted), dir, street, out, s };
        let y = |h: f64| face.y(h);
        let half = f.length / 2.;
        // A house under the deck gives way to a road that runs below.
        if f.exit.is_some() {
            let land = verge_land(c);
            let free = |t: f64, o: f64| {
                let p = face.point(t, 0., o);
                land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|clear| clear(p.x, p.z, 0.4))
            };
            if ![-half, 0., half].iter().all(|&t| free(t, 0.) && free(t, -f.depth)) {
                continue;
            }
        }
        let foot = f.foot.unwrap_or(0.);
        let exit_at = |t: f64| f.exit.or_else(|| exit_number(station_key(&c.line.code, &st.stop.code), *wanted, t));
        // The ground floor of an elevated front stands back below the upper one.
        let recess = if foot > 0. && f.base.is_some() { 0.25 - f.depth } else { 0. };
        let yard = Yard { b, d: face.mid, dir, x: out, s };
        // Ways in to a lit hall: place, width, floor and head above the street.
        let halls: Vec<[f64; 4]> = f.square.iter().flat_map(|square| {
            let floor = |t: f64, w: f64| {
                let ground = [-0.5, 0., 0.5].map(|k| yard.ground(t + k * w, recess));
                js::max_of(ground.into_iter()) - street + square.landing + 0.02
            };
            let ways = f.doors.iter().filter(|door| exit_at(door.0).is_some());
            ways.map(move |&(t, w)| {
                let low = floor(t, w);
                [t, w, low, if foot > 0. { js::min(foot - 0.1, low + 3.) } else { js::max(3., low + 2.6) }]
            })
        }).collect();
        // Parts of the wall between two heights that leave the ways in open.
        let pierced = |h0: f64, h1: f64, draw: &dyn Fn(f64, f64, f64, f64)| {
            let mut from = -half;
            let mut open: Vec<_> = halls.iter().filter(|hall| hall[2] < h1 && hall[3] > h0).collect();
            open.sort_by(|p, q| p[0].total_cmp(&q[0]));
            for &&[t, w, low, head] in &open {
                draw(from, t - w / 2., h0, h1);
                draw(t - w / 2., t + w / 2., h0, low);
                if head < h1 {
                    draw(t - w / 2., t + w / 2., head, h1);
                }
                from = t + w / 2.;
            }
            draw(from, half, h0, h1);
        };
        let finish = f.finish.material();
        let pitch = f.finish.pitch();
        if f.length == 0. {
            // Only the edge beam and the board of an open station.
            for &(h, tall, color) in f.stripes {
                face.strip(Mat::PAINT, -st.half, st.half, h, h + tall, 0.05, color, 2.);
            }
            if let Some(Posts { every, height, shaft, foot }) = f.posts {
                let land = verge_land(c);
                let clear = |p: Vector3| land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|free| free(p.x, p.z, 1.6));
                for t in js::upto(-js::floor(st.half / every) * every, st.half, every) {
                    if !clear(face.point(t, 0., -0.7)) {
                        continue;
                    }
                    b.pole(Mat::CEMENT, face.at(t), out - s * 0.7, y(height / 2. - 0.4), 0.42, height + 0.8, shaft);
                    b.pole(Mat::PAINT, face.at(t), out - s * 0.7, y(0.3), 0.47, 1.8, foot);
                }
            }
        } else {
            let [a, z] = face.span(-half, half);
            let low = if foot > 0. { foot } else { -1.2 };
            // The shell: street face, roof and both ends.
            pierced(low, f.top, &|t0, t1, h0, h1| face.strip(finish, t0, t1, h0, h1, 0., f.wall, pitch));
            b.sweep(Mat::CEMENT, a, z, &[P(out, y(f.top)), P(inner, y(f.top))], 0x9a9b97, 2., 6.);
            if f.gap.is_some() {
                b.sweep(finish, a, z, &[P(inner, y(f.top)), P(inner, y(low))], f.wall, pitch, 6.);
                // 신길온천의 역사는 승강장 쪽이 작은 창만 난 타일 벽이다(6698, 46525).
                let peeps = !WEB_LOOK && station_key(&c.line.code, &st.stop.code) == ("K4", "454");
                if peeps {
                    let floor = c.line.train.floor - 0.026;
                    for [t, h] in peep_holes(f.length, y(f.top) - floor) {
                        let (d, [w, tall]) = (face.at(t), PEEP);
                        b.box_(Mat::STEEL, d, inner - s * 0.02, floor + h, 0.04, tall + 0.1, w + 0.1, 0x767c7d);
                        b.box_(Mat::BASE, d, inner - s * 0.03, floor + h, 0.04, tall, w, 0x2b3437);
                    }
                }
                // Elsewhere the same windows face the platform.
                for &(sill, head, color) in f.ribbons.iter().filter(|_| !peeps) {
                    let x = inner - s * 0.03;
                    b.sweep(Mat::BASE, a + 0.6, z - 0.6, &[P(x, y(head)), P(x, y(sill))], color, 2., 6.);
                    for h in [sill, head, (sill + head) / 2.] {
                        let x = inner - s * 0.07;
                        b.sweep(Mat::STEEL, a + 0.6, z - 0.6, &[P(x, y(h + 0.04)), P(x, y(h - 0.04))], 0x767c7d, 1., 6.);
                    }
                    for q in js::upto(a + 0.6, z - 0.5, 2.4) {
                        b.box_(Mat::STEEL, q, inner - s * 0.05, y((sill + head) / 2.), 0.05, head - sill, 0.08, 0x767c7d);
                    }
                }
            }
            if foot > 0. {
                b.sweep(Mat::CEMENT, a, z, &[P(inner, y(foot)), P(out, y(foot))], 0x6d6e6b, 2., 6.);
            }
            for t in [-half, half] {
                if let Some(portal) = f.portal.filter(|_| t > 0. && !plain_halls()) {
                    let (l, r) = (portal.o - portal.width / 2., portal.o + portal.width / 2.);
                    for (from, to, h0) in [(-f.depth, l, low), (r, 0., low), (l, r, PORTAL_HEAD)] {
                        face.block(finish, t, (h0 + f.top) / 2., (from + to) / 2., 0.16, f.top - h0, to - from, f.wall);
                    }
                    face.portal(&portal, half, f.wall, porch_sign(b, st, "2"));
                    continue;
                }
                b.box_(finish, face.at(t), (inner + out) / 2., y((low + f.top) / 2.), f.depth, f.top - low, 0.16, f.wall);
            }
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(out + s * 0.16, y(f.top - 0.12)), P(out + s * 0.16, y(f.top + 0.14)), P(out - s * 0.2, y(f.top + 0.14))],
                0x8f9594,
                1.,
                6.,
            );
            // The shell hides the sky behind the platform windows. A lit sheet
            // stands in for the daylight that comes round it.
            if let Some(shed) = line_shed(c, st).filter(|_| f.exit.is_none()) {
                let x = edge + s * 0.09;
                for [sill, head] in shed.wall.iter().map(|w| [w.sill, w.head]).chain(shed.upper) {
                    b.sweep(SKYLIGHT, a, z, &[P(x, sill), P(x, head)], tint(0xe9f1f4, 2.1), 1., 6.);
                }
            }
            if let Some((h, color, base)) = f.base {
                if foot > 0. {
                    // Set back below the overhanging upper floor, with dark bays between.
                    pierced(-1.2, h, &|t0, t1, h0, h1| face.strip(base.material(), t0, t1, h0, h1, recess, color, base.pitch()));
                } else {
                    pierced(-1.2, h, &|t0, t1, h0, h1| face.strip(base.material(), t0, t1, h0, h1, 0.05, color, base.pitch()));
                }
            }
            for &(t, w, h, tall, color) in f.fields {
                face.strip(finish, t - w / 2., t + w / 2., h, h + tall, 0.02, color, pitch);
            }
            for &(h, tall, color) in f.stripes {
                face.strip(Mat::PAINT, -half, half, h, h + tall, 0.03, color, 2.);
                if tall > 0.5 && f.foot.is_some() {
                    for k in [1., 2.] {
                        let h = h + tall * k / 3.;
                        face.strip(Mat::STEEL, -half, half, h - 0.02, h + 0.02, 0.045, 0xb7aca4, 2.);
                    }
                }
            }
            for &(sill, head, color) in f.ribbons {
                let [l, r] = [-half + 0.6, half - 0.6];
                face.strip(Mat::GLASS, l, r, sill, head, 0.04, color, 2.);
                face.strip(Mat::BASE, l, r, sill, head, 0.03, color, 2.);
                for h in [sill, head] {
                    face.strip(Mat::STEEL, l, r, h - 0.045, h + 0.045, 0.09, 0x767c7d, 2.);
                }
                let n = js::round((f.length - 1.2) / 2.4);
                for i in js::range_to(0., n) {
                    let t = -half + 0.6 + i * (f.length - 1.2) / n;
                    face.block(Mat::STEEL, t, (sill + head) / 2., 0.06, 0.07, head - sill, 0.09, 0x767c7d);
                }
            }
            if foot == 0. {
                for t in js::upto(-half + 7.2, half - 3., 7.2) {
                    // Above a way in the joint starts at its head.
                    let from = halls.iter().find(|hall| js::abs(t - hall[0]) < hall[1] / 2.).map_or(0., |hall| hall[3]);
                    face.block(Mat::STEEL, t, (from + f.top) / 2., 0.03, 0.07, f.top - from, 0.07, 0x8d8985);
                }
            }
        }
        let open = if foot > 0. && f.base.is_some() { inner + s * 0.25 - out } else { 0. };
        for &(t, w, sill, tall) in f.windows {
            let o = if open != 0. && sill < foot { s * open } else { 0. };
            face.block(Mat::BASE, t, sill + tall / 2., o + 0.05, w, tall, 0.05, 0x45565b);
            face.block(Mat::GLASS, t, sill + tall / 2., o + 0.09, w, tall, 0.03, 0x9fb4b6);
            let n = js::round(w / 1.5);
            for i in js::range_to(0., n) {
                face.block(Mat::STEEL, t + (i / n - 0.5) * w, sill + tall / 2., o + 0.1, 0.07, tall, 0.08, 0x8b9191);
            }
            for h in [sill, sill + tall * 0.4, sill + tall] {
                face.block(Mat::STEEL, t, h, o + 0.1, w, 0.07, 0.09, 0x8b9191);
            }
        }
        for &(t, w) in f.doors {
            let o = if open != 0. { s * open } else { 0. };
            let exit = exit_at(t);
            if !halls.iter().any(|hall| hall[0] == t) {
                face.block(Mat::BASE, t, 1.5, o + 0.06, w, 3., 0.05, 0x1f2a2e);
                face.block(Mat::GLASS, t, 1.35, o + 0.1, w - 0.2, 2.6, 0.03, 0x8fb0b4);
                for i in js::range_to(0., 4.) {
                    face.block(Mat::STEEL, t + (i / 4. - 0.5) * w, 1.5, o + 0.12, 0.08, 3., 0.08, 0x9ba2a2);
                }
                face.block(Mat::STEEL, t, 2.66, o + 0.12, w, 0.07, 0.08, 0x9ba2a2);
                face.block(Mat::TILE, t, 0.06, o + 1.5, w + 1.2, 0.16, 2.8, 0xb9b2a8);
            }
            if let Some(canopy) = &f.canopy {
                face.block(
                    Mat::PAINT,
                    t,
                    canopy.height + canopy.tall / 2.,
                    canopy.out / 2.,
                    w + 1.4,
                    canopy.tall,
                    canopy.out,
                    canopy.color,
                );
                if exit != Some("") {
                    let sign = porch_sign(b, st, exit.unwrap_or(""));
                    b.face(sign, face.at(t), out + s * (canopy.out + 0.03), y(canopy.height + canopy.tall / 2.), 5.6, 0.7, yaw, WHITE, 0.);
                }
                if let Some(color) = canopy.piers {
                    for k in [-1., 1.] {
                        let brick = Wall::Brick.material();
                        face.block(brick, t + k * w / 2., canopy.height / 2., canopy.out - 0.5, 0.75, canopy.height, 0.75, color);
                    }
                }
            } else if exit != Some("") {
                let h = if foot > 0. { foot + 0.4 } else { 3.5 };
                b.face(porch_sign(b, st, exit.unwrap_or("")), face.at(t), out + s * 0.08, y(h), 5.6, 0.7, yaw, WHITE, 0.);
            }
        }
        if let Some(square) = &f.square {
            // Behind the wall lies the hall under the tracks. Where its floor cuts the
            // height of a way in, the lit room ends inside the front.
            let ticket = c.line.train.floor - 0.026 - UNDERPASS_DROP - street;
            let meets = below_concourse(st) && halls.iter().any(|hall| ticket < hall[3] + 0.1 && ticket + 3.2 > hall[2]);
            let deep = match f.gap {
                Some(_) => f.depth - 0.3,
                None if meets => js::min(7., js::max(0.8, f.depth - 0.1)),
                None => 7.,
            };
            front_yard(&yard, square, &halls, recess, street, deep, *wanted);
            if let Some(Arcade { at, .. }) = f.arcade {
                yard.guide((at, 12.), (at, 1.3));
            }
        }
        super::k4_ansan::yard(&yard, (&*c.line.code, &*st.stop.code), *wanted, recess);
        if let Some(g) = &f.feature {
            face.feature(g);
        }
        if let Some(g) = &f.pavilion {
            face.pavilion(g, f.top, f.depth);
        }
        if let Some(g) = &f.bridge {
            face.footbridge(g);
        }
        if let Some(g) = &f.arcade {
            face.arcade(g, f.top, f.depth, f.wall);
        }
        for g in f.tubes {
            let exit = exit_number(station_key(&c.line.code, &st.stop.code), *wanted, g.from.0);
            face.tube(g, porch_sign(b, st, exit.unwrap_or("")));
        }
        if let Some(g) = &f.vault {
            face.vault(g, half, f.top, f.depth);
        }
        for &(t, w, top, o) in f.blocks {
            face.block(finish, t, top / 2. - 0.6, o / 2., w, top + 1.2, o, f.wall);
            face.block(Mat::STEEL, t, top + 0.04, o / 2., w + 0.16, 0.14, o + 0.16, 0x9da2a1);
            // Small green windows on two floors.
            for h in [5.3, top - 2.] {
                for k in [-0.25, 0.25] {
                    face.block(Mat::BASE, t + k * w, h, o + 0.03, w * 0.3, 1.3, 0.06, 0x3f7f78);
                }
            }
        }
        if let Some((t, h, r)) = f.disc {
            let n = 20.;
            let rim = |i: f64, q: f64, o: f64| face.point(t + js::cos(i * PI * 2. / n) * q, h + js::sin(i * PI * 2. / n) * q, o);
            let hub = face.point(t, h, 0.13);
            for i in js::range(0., n) {
                // The window strip ends short of a pale ring.
                b.quad(finish, rim(i, r, 0.11), rim(i + 1., r, 0.11), rim(i + 1., r + 0.7, 0.11), rim(i, r + 0.7, 0.11), f.wall, 1.);
                b.quad(Mat::BASE, rim(i, r, 0.13), rim(i + 1., r, 0.13), hub, hub, 0x2f5a55, 1.);
                b.rod(Mat::STEEL, rim(i, r, 0.18), rim(i + 1., r, 0.18), 0.09, 0x4a5552, 0.);
            }
            for k in [-0.5, 0., 0.5] {
                let half = r * js::sqrt(1. - k * k);
                face.block(Mat::STEEL, t + k * r, h, 0.16, 0.07, half * 2., 0.07, 0x4a5552);
                face.block(Mat::STEEL, t, h + k * r, 0.16, half * 2., 0.07, 0.07, 0x4a5552);
            }
        }
        if let Some(Lift { at: t, width: w, top, color }) = f.lift {
            let glass = color != SHAFT;
            for (dt, o, along, deep) in [(0., w * 0.8, w, 0.06), (-w / 2., w * 0.4, 0.06, w * 0.8), (w / 2., w * 0.4, 0.06, w * 0.8)] {
                face.block(if glass { Mat::GLASS } else { Wall::Panel.material() }, t + dt, top / 2., o, along, top, deep, color);
            }
            // The car and its guides stay visible through the glass.
            if glass {
                face.block(Mat::STEEL, t, top / 2., w * 0.4, w * 0.16, top, w * 0.16, 0x59625f);
                face.block(Mat::PAINT, t, top * 0.62, w * 0.42, w * 0.62, 2.5, w * 0.5, 0x8f9a98);
            }
            face.block(Mat::BASE, t, top + 0.08, w * 0.4, w + 0.2, 0.2, w * 0.8 + 0.3, 0xb9bcb9);
            if glass {
                for k in [-1., 0., 1.] {
                    face.block(Mat::STEEL, t + k * w / 2., top / 2., w * 0.8 + 0.04, 0.12, top, 0.12, 0xb5b9b8);
                }
                for h in js::upto(1.9, top, 1.9) {
                    face.block(Mat::STEEL, t, h, w * 0.8 + 0.04, w, 0.09, 0.1, 0xb5b9b8);
                }
            }
        }
        if let Some(porch) = &f.stair {
            face.porch(porch, f.depth, f.wall);
            // The sign on the head of the porch.
            let exit = exit_number(station_key(&c.line.code, &st.stop.code), *wanted, porch.at);
            b.face(porch_sign(b, st, exit.unwrap_or("")), face.at(porch.at), out + s * (PORCH_OUT + 0.17), y(PORCH_HEAD + 0.45), porch.width * 0.72, porch.width * 0.09, yaw, WHITE, 0.);
        }
        let n = &f.name;
        if n.width == 0. {
            continue;
        }
        let w = n.width;
        let h = w * 0.375;
        let t = n.at;
        let base = n.y.unwrap_or(f.top + 0.35 + f.vault.as_ref().map_or(0., |v| v.rise * 0.6));
        let key = name_sign(b, st, n);
        let o = if n.style == Style::Dome {
            // In front of the ring of white panels.
            2.7
        } else if n.y.is_some_and(|y| y < f.top) && f.length > 0. {
            0.12
        } else if n.y.is_some() && f.length > 0. {
            0.6
        } else {
            -0.2
        };
        b.face(key, face.at(t), out + s * (o + 0.06), y(base + h / 2.), w, h, yaw, WHITE, 0.);
        if matches!(n.style, Style::Board | Style::Slats) {
            face.block(Mat::STEEL, t, base + h / 2., o - 0.06, w + 0.16, h + 0.16, 0.16, 0x9ba1a1);
        }
        if f.length == 0. || base > f.top {
            for k in [-0.42, 0., 0.42] {
                let from = face.point(t + k * w, js::min(f.top, base) - 0.1, o - 0.1);
                b.rod(Mat::STEEL, from, face.point(t + k * w, base + h * 0.9, o - 0.1), 0.045, 0x8a9294, 0.);
            }
            if n.style == Style::Letters {
                for k in [0.12, 0.62] {
                    face.block(Mat::STEEL, t, base + h * k, o - 0.08, w * 0.94, 0.05, 0.05, 0x8a9294);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_windows_stay_inside_the_wall() {
        let holes = peep_holes(36., 4.4);
        assert_eq!(holes.len(), 26);
        for [t, h] in holes {
            assert!(js::abs(t) + PEEP[0] / 2. < 18. - 0.3 && h - PEEP[1] / 2. > 1.2 && h + PEEP[1] / 2. < 4.4);
        }
        // 낮은 벽에는 윗줄이 없다.
        assert_eq!(peep_holes(36., 3.).len(), 13);
        assert!(peep_holes(36., 1.5).is_empty());
    }
}
