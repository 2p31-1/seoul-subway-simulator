//! src/scene/stations/line-sheds.ts
//!
//! Train sheds of Lines 3 and 4 that cover the tracks as well as the
//! platforms. docs/seoul-line34-platforms.md links the photographs. Shapes and
//! finishes are read from those pictures. Heights, bay lengths and purlin
//! spacings are estimates in metres above the rail head.
use crate::scene::open_concrete;
use super::ansan_line::station_key;
use super::hall_stands::plain_halls;
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_finish::{ROOF_DECK, Wall as Finish};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Skin {
    Deck,
    /// White roof light.
    Glass,
    /// Gap between the roofs.
    Open,
    /// Aged translucent sheet between ordinary decking.
    Amber,
    /// Translucent haunch.
    Milk,
}
/// Rows of columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Posts {
    Middle,
    Edge,
    Wall,
    None,
    /// Only on the platform of this direction, clad in drums.
    Towards(f64),
}
/// Outer wall where station-glazing.json has no entry.
#[derive(Clone, Copy)]
pub struct Wall {
    pub panel: u32,
    pub frame: u32,
    pub sill: f64,
    pub head: f64,
    pub every: f64,
    /// Colour and masonry below the windows, studs per bay above them.
    pub low: Option<u32>,
    pub masonry: Option<Finish>,
    pub studs: f64,
    /// The masonry also covers the bays without windows.
    pub full: bool,
    /// Other tiles in the masonry.
    pub marks: Marks,
}
#[derive(Clone, Copy)]
pub enum Marks {
    None,
    /// Upright lines one tile wide, this far apart, and their colour.
    Lines(f64, u32),
    /// Single bricks strewn over the wall, this many to a metre.
    Strewn(f64, u32),
}
pub struct Shed {
    pub ridge: f64,
    /// One roof slope from the ridge outwards. The first number is measured
    /// from the centre line of the tracks when positive and from the outer
    /// wall when negative.
    pub slopes: &'static [(f64, f64, Skin)],
    pub bay: f64,
    pub steel: u32,
    pub deck: u32,
    /// Decking seen from the street, where it differs from plain grey sheet.
    pub outside: u32,
    /// Longitudinal purlins on every slope.
    pub purlin: f64,
    /// Height of lamps and hanging signs.
    pub hang: f64,
    pub posts: Posts,
    /// Broad legs beside the wall that bow outwards and carry the arch, with
    /// coloured stripes as (height above the platform, size, colour).
    pub legs: Option<&'static [(f64, f64, u32)]>,
    /// Radius of round clad columns.
    pub column: Option<f64>,
    /// Diagonal bars between the ribs of the glazed vault.
    pub lattice: bool,
    /// Roof light of clear wired glass. Others are milky sheet.
    pub clear: bool,
    /// Joints of a boarded ceiling.
    pub boards: Option<f64>,
    /// Lower chord and web members below each rafter.
    pub truss: Option<f64>,
    /// Chevron ties where the roof is open above the tracks.
    pub ties: bool,
    /// Dropped grid of beams above the platform.
    pub grid: Option<u32>,
    /// Pilasters against the outer wall: width along the track and colour.
    pub pier: Option<(f64, u32)>,
    /// How far they stand into the station from the outer wall.
    pub pier_deep: f64,
    /// One to this many bays.
    pub pier_every: f64,
    /// Masonry on the broad face of the pilasters.
    pub pier_skin: Option<Finish>,
    /// A thin pipe before the wall half way between two pilasters.
    pub pipes: bool,
    /// Share of a bay that a light on the ridge takes up. Otherwise they are continuous.
    pub cells: Option<f64>,
    /// Colour of the rafters round the way out, and how far along the line on both sides.
    pub accent: Option<(u32, f64)>,
    /// Coved lining between the wall and the roof.
    pub cove: Option<u32>,
    /// Name band along the top of the windows.
    pub band: Option<u32>,
    /// Sill and head of a second row of windows above that band.
    pub upper: Option<[f64; 2]>,
    pub wall: Option<Wall>,
    /// The wall above and between the windows is of folded sheet on rails.
    pub folded: bool,
    /// Glass waiting room against the wall: frame and name panel.
    pub booth: Option<(u32, u32)>,
    /// End walls beside the track mouth.
    pub end: Option<u32>,
}
const PLAIN: Shed = Shed {
    ridge: 0.,
    slopes: &[],
    bay: 1.,
    steel: 0,
    deck: 0,
    outside: 0x7b8280,
    purlin: 0.,
    hang: 0.,
    posts: Posts::None,
    legs: None,
    column: None,
    lattice: false,
    clear: false,
    boards: None,
    truss: None,
    ties: false,
    grid: None,
    pier: None,
    pier_deep: 0.24,
    pier_every: 1.,
    pier_skin: None,
    pipes: false,
    cells: None,
    accent: None,
    cove: None,
    band: None,
    upper: None,
    wall: None,
    folded: false,
    booth: None,
    end: None,
};

impl Shed {
    /// The middle of the bay between two legs that is nearest to a place, or the place itself
    /// where there are none. Counted from the middle of the roof, so that it is the same from
    /// either end.
    pub fn between_legs(&self, [a, z]: [f64; 2], d: f64) -> f64 {
        if self.legs.is_none() {
            return d;
        }
        let n = js::ceil((z - a) / self.bay);
        let (pitch, middle) = ((z - a) / n, (a + z) / 2.);
        let off = js::abs(d - middle) / pitch;
        // A leg stands in the middle if the number of bays is even.
        let bays = if n % 2. == 0. { js::floor(off) + 0.5 } else { js::round(off) };
        middle + js::sign(d - middle) * bays * pitch
    }
}
pub fn line_shed(c: &Course, st: &Platform) -> Option<&'static Shed> {
    Some(match station_key(&c.line.code, &st.stop.code) {
        // Daegok. Green decking over the tracks. A grid of grey beams hangs
        // over the platform behind an orange edge beam, on white round columns.
        ("K3", "314") => {
            const {
                &Shed {
                    ridge: 8.35,
                    slopes: &[(1.5, 7.86, Skin::Deck), (2.7, 7.47, Skin::Glass), (-1.5, 5.71, Skin::Deck), (-0., 5.2, Skin::Deck)],
                    bay: 5.4,
                    steel: 0x8b7d76,
                    deck: 0x6e8b67,
                    purlin: 2.,
                    hang: 4.78,
                    posts: Posts::Edge,
                    grid: Some(0xa7a6a8),
                    band: Some(0xd8703a),
                    ..PLAIN
                }
            }
        }
        // Wondang. Plain gable on grey-green rafters. Yellowed sheets alternate
        // with decking around the ridge. The end walls frame the track mouth.
        ("K3", "316") => {
            const {
                &Shed {
                    ridge: 8.5,
                    slopes: &[(3.1, 7.3, Skin::Amber), (-0., 5.06, Skin::Deck)],
                    bay: 5.8,
                    steel: 0x66756c,
                    deck: 0xa39c90,
                    purlin: 4.,
                    hang: 4.86,
                    posts: Posts::None,
                    band: Some(0xd0683a),
                    end: Some(0xd4d1c5),
                    pier: Some((0.38, 0x6f7f76)),
                    wall: Some(Wall {
                        panel: 0xd8d7d0,
                        frame: 0x8f9694,
                        sill: 2.3,
                        head: 3.5,
                        every: 1.,
                        low: Some(0xdcdad2),
                        masonry: Some(Finish::Square),
                        studs: 0.,
                        full: false,
                        marks: Marks::None,
                    }),
                    ..PLAIN
                }
            }
        }
        // Sanggye. Arched rafters with bent haunches. A white ridge light and
        // short amber lights in the decking above both platforms.
        ("K4", "410") => {
            const {
                &Shed {
                    ridge: 8.75,
                    slopes: &[
                        (1.55, 8.62, Skin::Glass),
                        (4.1, 7.92, Skin::Deck),
                        (-1.7, 6.62, Skin::Amber),
                        (-0.46, 5.72, Skin::Deck),
                        (-0., 4.98, Skin::Deck),
                    ],
                    bay: 5.1,
                    steel: 0xb9beac,
                    deck: 0x85827c,
                    purlin: 3.,
                    hang: 4.86,
                    posts: Posts::None,
                    // One light to a bay, with sheets between them (20057, 24617, 4839).
                    cells: Some(0.7),
                    pier: Some((0.36, 0xc6c9ba)),
                    // 30969
                    booth: Some((0x35302f, 0x2a5fc0)),
                    wall: Some(Wall {
                        panel: 0xc9cdc0,
                        frame: 0x363c3c,
                        sill: 2.06,
                        head: 3.42,
                        every: 1.,
                        low: Some(0xe4dccf),
                        masonry: Some(Finish::Stave),
                        studs: 0.,
                        full: false,
                        marks: Marks::Lines(1.2, 0xb9825c),
                    }),
                    ..PLAIN
                }
            }
        }
        // Nowon. Blue lattice trusses below dark decking, a wide ridge light and
        // a cream cove above the tiled walls.
        ("K4", "411") => {
            const {
                &Shed {
                    ridge: 8.7,
                    slopes: &[(2.35, 7.93, Skin::Glass), (-1.35, 5.75, Skin::Deck), (-0., 5.3, Skin::Deck)],
                    bay: 5.4,
                    steel: 0x2e5a7c,
                    deck: 0x373e42,
                    purlin: 3.,
                    hang: 4.72,
                    posts: Posts::None,
                    truss: Some(0.74),
                    cove: Some(0xd9d3c2),
                    band: Some(0x2f5f9a),
                    pier: Some((0.62, 0xcbb49c)),
                    // They stand well out from the tiles (18619).
                    pier_deep: 0.5,
                    pier_skin: Some(Finish::Square),
                    booth: Some((0x4c4a4b, 0x2a2f83)),
                    wall: Some(Wall {
                        panel: 0xded0c0,
                        frame: 0x8d9392,
                        sill: 2.24,
                        head: 3.86,
                        every: 2.,
                        low: Some(0xded0c0),
                        masonry: Some(Finish::Course),
                        studs: 0.,
                        full: true,
                        marks: Marks::None,
                    }),
                    ..PLAIN
                }
            }
        }
        // Dongjak. Brown-grey rafters and a narrow bright slot above the
        // tracks. White panels fill the walls apart from single windows.
        ("K4", "431") => {
            const {
                &Shed {
                    ridge: 8.05,
                    slopes: &[(1.42, 7.82, Skin::Glass), (-0., 5.36, Skin::Deck)],
                    bay: 5.6,
                    steel: 0x94897f,
                    deck: 0x77736e,
                    purlin: 5.,
                    hang: 4.8,
                    posts: Posts::Towards(-1.),
                    pier: Some((0.42, 0xa39a90)),
                    wall: Some(Wall {
                        panel: 0xdfe2e2,
                        frame: 0x3f474d,
                        sill: 2.08,
                        head: 3.94,
                        every: 3.,
                        low: None,
                        masonry: None,
                        studs: 0.,
                        full: false,
                        marks: Marks::None,
                    }),
                    ..PLAIN
                }
            }
        }
        // Sanbon. A single gable over both islands and the outer roads. Dark
        // green decking on pale blue rafters with a glazed ridge.
        ("K4", "444") => {
            const {
                &Shed {
                    ridge: 10.6,
                    slopes: &[(2.3, 9.86, Skin::Glass), (-0., 5.9, Skin::Deck)],
                    bay: 6.4,
                    steel: 0x7d9ba4,
                    deck: 0x33493d,
                    purlin: 7.,
                    hang: 4.9,
                    posts: Posts::Middle,
                    wall: Some(Wall {
                        panel: 0xd3cbb6,
                        frame: 0x5c6f78,
                        sill: 1.72,
                        head: 2.72,
                        every: 1.,
                        low: None,
                        masonry: None,
                        studs: 0.,
                        full: false,
                        marks: Marks::None,
                    }),
                    ..PLAIN
                }
            }
        }
        // Surisan. The two roofs stop short of each other. Mint chevrons tie
        // their upper edges together above the tracks.
        ("K4", "445") => {
            const {
                &Shed {
                    ridge: 8.25,
                    slopes: &[(1.6, 7.55, Skin::Open), (-0., 5.35, Skin::Deck)],
                    bay: 6.1,
                    steel: 0x3c9484,
                    deck: 0x8f8577,
                    purlin: 4.,
                    hang: 4.82,
                    posts: Posts::Middle,
                    ties: true,
                    // Deep boxes, with a thin pipe between two of them (6577, 6583).
                    pier: Some((0.4, 0x46a08f)),
                    pier_deep: 0.5,
                    pipes: true,
                    wall: Some(Wall {
                        panel: 0xd9dcda,
                        frame: 0x33393c,
                        sill: 2.04,
                        head: 4.1,
                        every: 1.,
                        low: None,
                        masonry: None,
                        studs: 0.,
                        full: false,
                        marks: Marks::None,
                    }),
                    ..PLAIN
                }
            }
        }
        // Buramsan. A blue lattice vault spans the tracks. Boarded flat ceilings
        // with round clad columns cover the platforms, over brick and windows.
        ("K4", "409") => {
            const {
                &Shed {
                    ridge: 8.7,
                    slopes: &[
                        (1.5, 8.42, Skin::Glass),
                        (2.7, 7.7, Skin::Glass),
                        (3.5, 6.5, Skin::Glass),
                        (3.62, 4.98, Skin::Deck),
                        (-0., 4.93, Skin::Deck),
                    ],
                    bay: 3.1,
                    steel: 0x4f86b0,
                    deck: 0xe2d9c6,
                    purlin: 0.,
                    hang: 4.9,
                    posts: Posts::Edge,
                    clear: true,
                    column: Some(0.43),
                    lattice: true,
                    boards: Some(0.24),
                    // Brick piers beside every other window (2983, 27849).
                    pier: Some((0.6, 0xb59a86)),
                    pier_deep: 0.45,
                    pier_every: 2.,
                    pier_skin: Some(Finish::Brick),
                    // 30974
                    booth: Some((0x222428, 0x2b5cb0)),
                    wall: Some(Wall {
                        panel: 0xcfc5ae,
                        frame: 0x1f8f66,
                        sill: 2.12,
                        head: 3.52,
                        every: 1.,
                        low: Some(0xb59a86),
                        masonry: Some(Finish::Brick),
                        studs: 0.,
                        full: false,
                        marks: Marks::None,
                    }),
                    ..PLAIN
                }
            }
        }
        // Chang-dong. Blue rafters under pale decking. The ridge light spans
        // both tracks and the windows sit above brown and white tiles.
        // A third of the bricks are brown, and a blue beam parts the low
        // windows from a second row under the roof (#25388, #34540, #5982).
        ("K4", "412") if !plain_halls() => {
            const {
                &Shed {
                    // A glazed barrel stands on the ridge of a blue roof (25563, 20598).
                    ridge: 9.4,
                    slopes: &[(0.8, 9.25, Skin::Glass), (1.5, 8.8, Skin::Glass), (2.1, 7.87, Skin::Glass), (-0., 5.36, Skin::Deck)],
                    outside: 0x3b7fb4,
                    bay: 5.2,
                    steel: 0x24647c,
                    deck: 0x857e73,
                    purlin: 3.,
                    hang: 4.84,
                    posts: Posts::None,
                    clear: true,
                    pier: Some((0.42, 0x1f6a8c)),
                    band: Some(0x2a5c94),
                    upper: Some([4.3, 4.95]),
                    wall: Some(Wall {
                        panel: 0xcdc6b8,
                        frame: 0x4b565d,
                        sill: 2.25,
                        head: 3.15,
                        every: 1.,
                        low: Some(0xe2e1da),
                        masonry: Some(Finish::Brick),
                        studs: 0.,
                        full: false,
                        marks: Marks::Strewn(17., 0xb58d6a),
                    }),
                    ..PLAIN
                }
            }
        }
        ("K4", "412") => {
            const {
                &Shed {
                    ridge: 8.8,
                    slopes: &[(2.5, 7.75, Skin::Glass), (-0., 5.36, Skin::Deck)],
                    bay: 5.2,
                    steel: 0x24647c,
                    deck: 0x857e73,
                    purlin: 3.,
                    hang: 4.84,
                    posts: Posts::None,
                    clear: true,
                    pier: Some((0.42, 0x1f6a8c)),
                    wall: Some(Wall {
                        panel: 0xcdc6b8,
                        frame: 0x4b565d,
                        sill: 2.12,
                        head: 3.46,
                        every: 1.,
                        low: Some(0xe2e1da),
                        masonry: Some(Finish::Brick),
                        studs: 0.,
                        full: false,
                        marks: Marks::Strewn(5., 0xb58d6a),
                    }),
                    ..PLAIN
                }
            }
        }
        // Sangnoksu. Arched pale blue ribs over two islands and four tracks.
        // Cream panels between studs fill the walls above a low window strip.
        ("K4", "448") => {
            const {
                &Shed {
                    ridge: 9.35,
                    slopes: &[(1.7, 9.05, Skin::Glass), (5.2, 8.35, Skin::Deck), (-3.6, 7.15, Skin::Deck), (-0., 5.3, Skin::Deck)],
                    bay: 5.4,
                    steel: 0x6d9db4,
                    deck: 0x6f6b66,
                    purlin: 5.,
                    hang: 4.9,
                    posts: Posts::Middle,
                    wall: Some(Wall {
                        panel: 0xd6ccb0,
                        frame: 0x5f8ea3,
                        sill: 2.02,
                        head: 2.98,
                        every: 1.,
                        low: None,
                        masonry: None,
                        studs: 2.,
                        full: false,
                        marks: Marks::None,
                    }),
                    ..PLAIN
                }
            }
        }
        // Gojan. Curved mint legs carry one arch from wall to wall. The decking
        // gives way to translucent sheet where the arch comes down beside the wall.
        ("K4", "451") => {
            const {
                &Shed {
                    ridge: 9.,
                    slopes: &[
                        (1.15, 8.82, Skin::Glass),
                        (4.1, 7.9, Skin::Deck),
                        (-2.5, 6.75, Skin::Deck),
                        (-1.15, 5.5, Skin::Deck),
                        (-0.42, 4.1, Skin::Milk),
                        (-0., 2.3, Skin::Milk),
                    ],
                    bay: 4.4,
                    steel: 0x7fb8aa,
                    deck: 0x6f6a62,
                    outside: 0x6fb0d6,
                    purlin: 4.,
                    hang: 4.9,
                    posts: Posts::None,
                    legs: Some(&[(1.95, 0.2, 0xa8362f), (1.77, 0.16, 0xe4e6e2), (1.6, 0.18, 0x3a7fb0)]),
                    ..PLAIN
                }
            }
        }
        // Jungang. A gable drops to the column rows. Beyond them the roof rises
        // again and curves down to the walls in translucent sheet.
        ("K4", "450") => {
            const {
                &Shed {
                    ridge: 8.85,
                    slopes: &[
                        (1.5, 8.35, Skin::Glass),
                        (-3.05, 6.3, Skin::Deck),
                        (-1.95, 6.74, Skin::Deck),
                        (-0.95, 6.66, Skin::Milk),
                        (-0.36, 6.1, Skin::Milk),
                        (-0.1, 5.1, Skin::Milk),
                        (-0., 3.9, Skin::Milk),
                    ],
                    bay: 4.6,
                    steel: 0x86ab92,
                    deck: 0x5d605d,
                    purlin: 4.,
                    hang: 4.9,
                    posts: Posts::Middle,
                    wall: Some(Wall {
                        panel: 0xc9b98d,
                        frame: 0x6f9c80,
                        sill: 2.02,
                        head: 2.96,
                        every: 1.,
                        low: None,
                        masonry: None,
                        studs: 3.,
                        full: false,
                        marks: Marks::None,
                    }),
                    ..PLAIN
                }
            }
        }
        // Choji. Mint rafters and dark decking on a banded column row near the
        // wall. Beige sheeting surrounds the windows above cream tiles.
        ("K4", "452") => {
            const {
                &Shed {
                    ridge: 8.65,
                    slopes: &[(1.45, 8.12, Skin::Glass), (-0., 5.24, Skin::Deck)],
                    bay: 5.6,
                    steel: 0x3f9484,
                    deck: 0x5c5a58,
                    purlin: 4.,
                    hang: 4.86,
                    posts: Posts::Wall,
                    wall: Some(Wall {
                        panel: 0xb8a793,
                        frame: 0x3f9484,
                        sill: 2.16,
                        head: 3.72,
                        every: 2.,
                        low: Some(0xd8d0c0),
                        masonry: Some(Finish::Square),
                        studs: 2.,
                        full: false,
                        marks: Marks::None,
                    }),
                    folded: true,
                    ..PLAIN
                }
            }
        }
        // Jeongwang. Close red ribs carry a glazed barrel over the tracks. Red
        // decking falls from it to the outer walls.
        ("K4", "455") => {
            const {
                &Shed {
                    ridge: 8.95,
                    slopes: &[(1.6, 8.65, Skin::Glass), (2.9, 7.75, Skin::Glass), (3.75, 6.35, Skin::Glass), (-0., 5.1, Skin::Deck)],
                    bay: 2.6,
                    steel: 0xb04c50,
                    // Yellow round the way down (18775). How far it goes is an estimate.
                    accent: Some((0xd9a63c, 12.)),
                    deck: 0x9c4a48,
                    outside: 0x8d7168,
                    purlin: 4.,
                    hang: 4.86,
                    posts: Posts::Middle,
                    clear: true,
                    ..PLAIN
                }
            }
        }
        _ => return None,
    })
}

type Point = (f64, f64, Skin);
fn section(shed: &Shed, r: f64) -> Vec<Point> {
    let slopes = shed.slopes.iter().map(|&(u, y, skin)| (if u > 0. { u } else { r + u }, y, skin));
    std::iter::once((0., shed.ridge, shed.slopes[0].2)).chain(slopes).collect()
}
/// Underside of the decking at a distance u from the centre line.
pub fn shed_height(shed: &Shed, r: f64, u: f64) -> f64 {
    height(&section(shed, r), u)
}
fn height(p: &[Point], u: f64) -> f64 {
    let i = p.iter().position(|q| q.0 >= u - 1e-9).unwrap_or(0).max(1);
    let (a, y, _) = p[i - 1];
    let (z, h, _) = p[i];
    y + (h - y) * js::min(1., js::max(0., (u - a) / (z - a)))
}

/// Horizontal beam of the overhead line, kept inside the roof.
pub fn shed_inset(shed: &Shed, r: f64, y: f64) -> f64 {
    let mut u = r;
    let p = section(shed, r);
    while u > 0.5 && height(&p, u) < y + 0.36 {
        u -= 0.1;
    }
    r - u
}

/// The brown ground light of the open scene reddens everything seen from
/// below. Shift the decking the other way, so greys stay grey.
fn from_below(c: Color) -> Color {
    Color { r: c.r * 0.8, g: c.g * 1.03, b: c.b * 1.26 }
}
// Survey colours are read from the shaded underside in daylight pictures.
// Raise them to a paint colour. The scene shades the underside again.
fn paint(color: u32, k: f64) -> Color {
    let mut c = tint(color, k);
    let peak = js::max_of([c.r, c.g, c.b]);
    if peak > 0.86 { *c.multiply_scalar(0.86 / peak) } else { c }
}
const UNDERSIDE: f64 = 2.6;
const FRAME: f64 = 1.5;
/// Daylight passes through the sheet. A plain white would turn grey on the
/// shaded inner face.
fn sheet(color: u32) -> Color {
    tint(color, 2.1)
}
const SKYLIGHT: Mat = mat("dangsan-skylight");
const COVER: f64 = 0.035;

// Gojan, behind the arched legs near door 5-2 (#18773, #28004). Low dark
// opening lights below the sheet. The extent and tilt are estimates. End
// bays retain the translucent panels (#21026). Stop at existing ribs.
fn gojan_window_bays(line: &str, shed: &Shed, skin: Skin, bottom: f64, bays: f64) -> Option<[f64; 2]> {
    if line != "K4" || shed.legs.is_none() || skin != Skin::Milk || bottom != 2.3 || bays < 10. {
        return None;
    }
    let end = js::floor((bays - 8.) / 2.);
    Some([end, bays - end])
}

#[test]
fn gojan_low_windows_keep_the_ends_and_upper_sheet() {
    if WEB_LOOK {
        return;
    }
    let db = crate::seoul::network::Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let [c, _] = db.trunk("K4");
    for id in ["450", "451", "452"] {
        let st = c.stations.iter().find(|st| st.stop.code == id).unwrap();
        let Some(shed) = line_shed(&c, st) else {
            assert_ne!(id, "451");
            continue;
        };
        let points = section(shed, 12.);
        let chosen: Vec<_> = points.windows(2).filter(|p| gojan_window_bays("K4", shed, p[1].2, p[1].1, 48.).is_some()).collect();
        if id != "451" {
            assert!(chosen.is_empty());
            continue;
        }
        assert_eq!(chosen.len(), 1);
        let (top, sill) = (chosen[0][0], chosen[0][1]);
        assert!((top.1 + (sill.1 - top.1) * GOJAN_HINGE - 2.9).abs() < 1e-8);
        let bays = |line, n| gojan_window_bays(line, shed, sill.2, sill.1, n);
        assert_eq!(bays("K4", 48.), Some([20., 28.]));
        assert_eq!(bays("K4", 49.), Some([20., 29.]));
        assert_eq!(bays("K4", 9.), None);
        assert_eq!(bays("Kd", 48.), None);
    }
}

const GOJAN_HINGE: f64 = 2. / 3.;
const GOJAN_TILT: f64 = 0.045;

#[allow(clippy::too_many_arguments)]
pub fn build_line_shed(b: &Batch, shed: &Shed, aprons: &[Apron], lo: f64, hi: f64, a: f64, z: f64, f: f64, ceilings: [Option<u32>; 2], access: f64) {
    let c = (lo + hi) / 2.;
    let r = (hi - lo) / 2.;
    let points = section(shed, r);
    let roof = |u: f64| height(&points, u);
    let n = js::ceil((z - a) / shed.bay);
    let pitch = (z - a) / n;
    let steel = paint(shed.steel, FRAME);
    for k in [-1., 1.] {
        let x = |u: f64| c + k * u;
        let deck = from_below(paint(ceilings[if k < 0. { 0 } else { 1 }].unwrap_or(shed.deck), UNDERSIDE));
        for pair in points.windows(2) {
            let [(u, y, _), (v, h, skin)] = [pair[0], pair[1]];
            let length = js::hypot(&[v - u, h - y]);
            let at = |t: f64| u + (v - u) * t;
            let up = |t: f64| y + (h - y) * t;
            if skin == Skin::Open {
                // Upstand on the free edge of the roof.
                b.sweep(Mat::BASE, a, z, &[P(x(v), h - 0.17), P(x(v), h + 0.36), P(x(v + 0.09), h + 0.36)], 0xdadeda, 1., 3.2);
            } else if let (Skin::Glass, Some(share)) = (skin, shed.cells) {
                let line = [P(x(u), y), P(x(v), h)];
                for i in js::range(0., n) {
                    let mid = a + (i + 0.5) * pitch;
                    let (from, to) = (mid - pitch * share / 2., mid + pitch * share / 2.);
                    b.sweep(SKYLIGHT, from, to, &line, sheet(0xf2f5f3), 1., 3.2);
                    for [p, q] in [[mid - pitch / 2., from], [to, mid + pitch / 2.]] {
                        b.sweep(open_concrete::sheet(b, &line), p, q, &line, shed.outside, 1., 3.2);
                        b.sweep(Mat::BASE, p, q, &[P(x(u), y - COVER), P(x(v), h - COVER)], deck, 1., 3.2);
                    }
                }
            } else if skin == Skin::Glass || skin == Skin::Milk {
                let clear = skin == Skin::Glass && shed.clear;
                let windows = if WEB_LOOK { None } else { gojan_window_bays(&b.course.line.code, shed, skin, h, n) }
                    .map(|[first, last]| [a + first * pitch, a + last * pitch]);
                let panels = |from: f64, to: f64, bottom: (f64, f64)| {
                    b.sweep(
                        if clear { Mat::GLASS } else { SKYLIGHT },
                        from,
                        to,
                        &[P(x(u), y), P(x(bottom.0), bottom.1)],
                        if clear { Color::of(0xeef4f3) } else { sheet(if skin == Skin::Milk && shed.legs.is_some() { 0xdcefe6 } else if skin == Skin::Milk { 0xf2f3e6 } else { 0xf2f5f3 }) },
                        1.,
                        3.2,
                    );
                };
                if let Some([from, to]) = windows {
                    panels(a, from, (v, h));
                    panels(from, to, (at(GOJAN_HINGE), up(GOJAN_HINGE)));
                    panels(to, z, (v, h));
                    let sash = [P(x(at(GOJAN_HINGE)), up(GOJAN_HINGE)), P(x(v - GOJAN_TILT), h)];
                    b.sweep(Mat::GLASS, from, to, &sash, 0x879895, 1., 3.2);
                } else {
                    panels(a, z, (v, h));
                }
                b.sweep(
                    Mat::IRON,
                    a,
                    z,
                    &[P(x(v - 0.05), h + 0.05), P(x(v - 0.05), h - 0.15), P(x(v + 0.05), h - 0.15), P(x(v + 0.05), h + 0.05)],
                    steel,
                    1.,
                    3.2,
                );
                if shed.legs.is_some() && skin == Skin::Milk {
                    // Glazing bars on the curved sides.
                    let rows = js::round(length / 0.55);
                    for i in js::range(1., rows) {
                        let q = x(at(i / rows) - 0.03);
                        let w = up(i / rows);
                        b.sweep(Mat::IRON, a, z, &[P(q, w + 0.025), P(q, w - 0.025)], steel, 1., 3.2);
                    }
                    // Uprights between the legs (#28004).
                    for d in js::range(0., n * 4.).map(|i| a + (i + 0.5) * pitch / 4.) {
                        if windows.is_some_and(|[from, to]| d > from && d < to) {
                            let hinge = || b.coord(d, x(at(GOJAN_HINGE)), up(GOJAN_HINGE));
                            b.rod(Mat::IRON, b.coord(d, x(u), y), hinge(), 0.022, steel, 0.022);
                            b.rod(Mat::IRON, hinge(), b.coord(d, x(v - GOJAN_TILT), h), 0.042, 0x394846, 0.042);
                        } else {
                            b.rod(Mat::IRON, b.coord(d, x(u), y), b.coord(d, x(v), h), 0.022, steel, 0.022);
                        }
                    }
                }
            } else {
                let lay = |from: f64, to: f64| {
                    let top = [P(x(u), y), P(x(v), h)];
                    b.sweep(open_concrete::sheet(b, &top), from, to, &top, shed.outside, 1., 3.2);
                    // Folded sheet, its ribs running down the slope across the purlins (26236,
                    // 24868, 3444, 20118). Buramsan alone has boards.
                    let under = [P(x(u), y - COVER), P(x(v), h - COVER)];
                    if WEB_LOOK || shed.boards.is_some() {
                        b.sweep(Mat::BASE, from, to, &under, deck, 1., 3.2);
                    } else {
                        b.sweep(ROOF_DECK, from, to, &under, deck, 0.8, 3.2);
                    }
                };
                if skin == Skin::Amber {
                    for i in js::range(0., n) {
                        // Two aged sheets to a bay, with decking between them.
                        let d = a + i * pitch;
                        for [from, to] in [[0., 0.14], [0.44, 0.56], [0.86, 1.]] {
                            lay(d + from * pitch, d + to * pitch);
                        }
                        for [from, to] in [[0.14, 0.44], [0.56, 0.86]] {
                            b.sweep(SKYLIGHT, d + from * pitch, d + to * pitch, &[P(x(u), y), P(x(v), h)], sheet(0xe2ae74), 1., 3.2);
                        }
                    }
                } else {
                    lay(a, z);
                }
                let rows = if shed.purlin == 0. { 0. } else { js::max(1., js::round(shed.purlin * length / r)) };
                for i in js::range_to(1., rows) {
                    let t = (i - 0.5) / rows;
                    let q = x(at(t));
                    let w = up(t) - COVER;
                    b.sweep(
                        Mat::IRON,
                        a,
                        z,
                        &[P(q - 0.034, w), P(q - 0.034, w - 0.09), P(q + 0.034, w - 0.09), P(q + 0.034, w)],
                        steel,
                        1.,
                        3.2,
                    );
                }
            }
            if skin == Skin::Open || shed.lattice && skin == Skin::Deck {
                continue;
            }
            let solid = skin == Skin::Deck || skin == Skin::Amber;
            for i in js::range_to(0., n) {
                let d = a + i * pitch;
                let tone = shed.accent.filter(|(_, reach)| js::abs(d - access) < *reach).map_or(steel, |(color, _)| paint(color, FRAME));
                b.rod(
                    Mat::IRON,
                    b.coord(d, x(u), y - 0.16),
                    b.coord(d, x(v), h - 0.16),
                    if solid { 0.13 } else { 0.09 },
                    tone,
                    if solid { 0.2 } else { 0.1 },
                );
            }
        }
        if let Some(stripes) = shed.legs {
            // The foot stands on the platform, the knee nearly touches the wall.
            let leg = [[1.25, f], [0.95, f + 0.9], [0.8, f + 1.8], [0.95, f + 2.8], [1.5, f + 3.75], [2.5, roof(r - 2.5) - 0.2]];
            // One slab between two points of the leg, square to the track.
            let slab = |d: f64, [p, u]: [f64; 2], [q, v]: [f64; 2], deep: f64, wide: f64, color: Color| {
                let (tall, turn) = (js::hypot(&[p - q, v - u]) + 0.05, js::atan2(k * (q - p), v - u));
                b.box_r(Mat::IRON, d, x(r - (p + q) / 2.), (u + v) / 2., deep, tall, wide, color, 0., 0., turn);
            };
            let on = |h: f64| {
                let i = leg.iter().position(|p| p[1] >= h).unwrap();
                let ([p, u], [q, v]) = (leg[i - 1], leg[i]);
                [p + (q - p) * (h - u) / (v - u), h]
            };
            for i in js::range(1., n) {
                let d = a + i * pitch;
                for (j, pair) in leg.windows(2).enumerate() {
                    slab(d, pair[0], pair[1], 0.26, if j == 0 { 0.42 } else { 0.3 + 0.06 * (j + 1) as f64 }, steel);
                }
                for &(h, size, tone) in stripes {
                    slab(d, on(f + h - size / 2.), on(f + h + size / 2.), 0.29, 0.51, Color::of(tone));
                }
                b.box_(Mat::STEEL, d, x(r - 1.24), f + 0.03, 0.4, 0.06, 0.46, 0x8c9391);
                b.upright(d, x(r - 1.05), 0.24, f);
            }
        }
        if shed.lattice {
            for pair in points.windows(2).take_while(|pair| pair[1].2 == Skin::Glass) {
                let [(u, y, _), (v, h, _)] = [pair[0], pair[1]];
                for i in js::range(0., n) {
                    let d = a + i * pitch;
                    for [p, q] in [[d, d + pitch], [d + pitch, d]] {
                        b.rod(Mat::IRON, b.coord(p, x(u), y - 0.09), b.coord(q, x(v), h - 0.09), 0.04, steel, 0.04);
                    }
                }
            }
        }
        if let Some(boards) = shed.boards {
            let (u, y, _) = points[points.len() - 2];
            for q in js::upto(u + boards, r - 0.1, boards) {
                b.sweep(Mat::BASE, a, z, &[P(x(q), y - COVER - 0.012), P(x(q + 0.022), y - COVER - 0.012)], 0x6e6a61, 1., 3.2);
            }
            // Square lamps let into the boards behind the columns (#2983, #27849).
            if shed.lattice {
                for i in js::upto(2., n - 1., 3.) {
                    let (d, q) = (a + i * pitch, x((u + r) / 2. + 0.35));
                    b.box_(Mat::STEEL, d, q, y - COVER - 0.018, 0.98, 0.02, 0.5, 0x9b9a94);
                    b.box_(Mat::LAMP, d, q, y - COVER - 0.026, 0.88, 0.02, 0.4, 0xdfe6e4);
                }
            }
        }
        let eave = points[points.len() - 1].1;
        b.sweep(
            Mat::IRON,
            a,
            z,
            &[P(x(r), eave - 0.18), P(x(r), eave + 0.14), P(x(r + 0.2), eave + 0.14), P(x(r + 0.2), eave - 0.02)],
            0x8d9494,
            1.,
            3.2,
        );
        if shed.ties {
            let (u, y, _) = points[1];
            for i in js::range_to(0., n) {
                let d = a + i * pitch;
                b.rod(Mat::IRON, b.coord(d, x(0.), shed.ridge), b.coord(d, x(u), y - 0.05), 0.12, steel, 0.19);
            }
        }
        if let Some(depth) = shed.truss {
            // Lattice from the wall to the ridge light, then a level lower chord.
            let start = points[1].0;
            let end = points[points.len() - 2].0;
            let m = 5.;
            let under = |u: f64| roof(u) - 0.2;
            let at = |j: f64| start + (end - start) * j / m;
            for i in js::range_to(0., n) {
                let d = a + i * pitch;
                for j in js::range(0., m) {
                    let u = at(j);
                    let v = at(j + 1.);
                    b.rod(
                        Mat::IRON,
                        b.coord(d, x(u), under(u) - depth),
                        b.coord(d, x(v), under(v) - (if j == m - 1. { 0. } else { depth })),
                        0.066,
                        steel,
                        0.066,
                    );
                    b.rod(
                        Mat::IRON,
                        b.coord(d, x(u), under(u) - (if j % 2. != 0. { 0. } else { depth })),
                        b.coord(d, x(v), under(v) - (if j % 2. != 0. { depth } else { 0. })),
                        0.044,
                        steel,
                        0.044,
                    );
                }
                let y = under(start) - depth;
                b.rod(Mat::IRON, b.coord(d, x(0.), y), b.coord(d, x(start), y), 0.066, steel, 0.066);
                b.rod(Mat::IRON, b.coord(d, x(0.), shed.ridge - 0.2), b.coord(d, x(start), y), 0.044, steel, 0.044);
            }
        }
        if let Some((w, color)) = shed.pier {
            let deep = shed.pier_deep;
            let stands = |i: &f64| i % shed.pier_every == 0.;
            for i in js::range_to(0., n).filter(stands) {
                b.box_(Mat::IRON, a + i * pitch, x(r - deep / 2.), (f + eave - 0.2) / 2., deep, eave - 0.2 - f, w, color);
            }
            if shed.pipes {
                for i in js::range(0., n) {
                    let q = r - 0.32;
                    b.pole(Mat::IRON, a + (i + 0.5) * pitch, x(q), (f + roof(q) - 0.05) / 2., 0.075, roof(q) - 0.05 - f, color);
                }
            }
            if let Some(skin) = shed.pier_skin {
                // The masonry only shows on the broad face towards the platform.
                let tile = skin.pitch();
                let uv_origin = js::round((a + z) / 2. / tile) * tile;
                for i in js::range_to(0., n).filter(stands) {
                    let (d, q) = (a + i * pitch, x(r - deep - 0.004));
                    let face = [P(q, f), P(q, eave - 0.2)];
                    b.sweep_with(skin.material(), d - w / 2., d + w / 2., &face, color, tile, 3.2, Sweep { uv_origin, ..Sweep::default() });
                }
            }
        }
        if let Some(cove) = shed.cove {
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(x(r - 0.1), 4.12), P(x(r - 0.22), 4.62), P(x(r - 0.62), 5.02), P(x(r - 1.3), 5.22)],
                cove,
                1.,
                3.2,
            );
        }
        if let Some(band) = shed.band {
            b.sweep(Mat::IRON, a, z, &[P(x(r - 0.14), 3.93), P(x(r - 0.14), 4.22)], band, 1., 3.2);
        }
        if let Some(w) = &shed.wall {
            wall(b, w, shed.upper, shed.folded, x, r, a, z, f, eave, n);
        }
        if let Some(end) = shed.end {
            let inner = r - (aprons.first().map_or(5.3, |p| js::abs(p.right - p.left)));
            for d in [a, z] {
                let p = |u: f64, y: f64| b.coord(d, x(u), y);
                b.quad(Mat::BASE, p(inner, f), p(r, f), p(r, eave), p(inner, roof(inner) - 0.04), end, 1.);
                for u in js::upto(inner + 0.6, r, 0.6) {
                    b.box_(Mat::STEEL, d, x(u), (f + roof(u)) / 2., 0.022, roof(u) - f - 0.1, 0.05, 0x9a9c95);
                }
            }
        }
    }
    if shed.slopes[0].2 == Skin::Glass && shed.cells.is_none() {
        b.sweep(
            Mat::IRON,
            a,
            z,
            &[P(c - 0.07, shed.ridge + 0.03), P(c - 0.07, shed.ridge - 0.2), P(c + 0.07, shed.ridge - 0.2), P(c + 0.07, shed.ridge + 0.03)],
            steel,
            1.,
            3.2,
        );
    }
    for &Apron { left, right, .. } in aprons {
        let width = right - left;
        let mid = (left + right) / 2.;
        let side = if mid < c { -1. } else { 1. };
        // Rods from the roof to the two lamp channels.
        for i in js::range(0., n) {
            for k in [-1., 1.] {
                let q = mid + k * (width / 2. - 1.08);
                let top = roof(js::abs(q - c));
                if shed.grid.is_none() {
                    b.box_(Mat::STEEL, a + (i + 0.5) * pitch, q, (top + shed.hang) / 2., 0.028, top - shed.hang, 0.028, 0x6c7173);
                }
            }
        }
        let Some(grid) = shed.grid else { continue };
        let inner = if side < 0. { right - 0.62 } else { left + 0.62 };
        let outer = if side < 0. { left } else { right };
        let w = js::abs(outer - inner);
        let q = (inner + outer) / 2.;
        let m = js::ceil((z - a) / 1.15);
        for i in js::range_to(0., m) {
            b.box_(Mat::IRON, a + (z - a) * i / m, q, shed.hang + 0.13, w, 0.2, 0.075, grid);
        }
        for t in [0.25, 0.75] {
            b.sweep(
                Mat::IRON,
                a,
                z,
                &[
                    P(outer + (inner - outer) * t - 0.05, shed.hang + 0.25),
                    P(outer + (inner - outer) * t - 0.05, shed.hang + 0.33),
                    P(outer + (inner - outer) * t + 0.05, shed.hang + 0.33),
                ],
                grid,
                1.,
                3.2,
            );
        }
        b.sweep(
            Mat::IRON,
            a,
            z,
            &[P(inner, shed.hang), P(inner, shed.hang + 0.34), P(inner + side * 0.1, shed.hang + 0.34), P(inner + side * 0.1, shed.hang)],
            shed.band.unwrap_or(shed.steel),
            1.,
            3.2,
        );
        for i in js::range_to(0., n) {
            let top = roof(js::abs(inner - c)) - 0.1;
            b.box_(Mat::IRON, a + i * pitch, inner, (top + shed.hang + 0.3) / 2., 0.12, top - shed.hang - 0.3, 0.12, steel);
        }
    }
}

/// Platforms where the building over the tracks interrupts the roof: only the
/// outer walls go on, up to its floor, and rods to the lamp channels.
#[allow(clippy::too_many_arguments)]
pub fn shed_under_deck(b: &Batch, shed: &Shed, aprons: &[Apron], lo: f64, hi: f64, a: f64, z: f64, f: f64, soffit: f64) {
    let c = (lo + hi) / 2.;
    let r = (hi - lo) / 2.;
    let n = js::ceil((z - a) / shed.bay);
    let pitch = (z - a) / n;
    if let Some(w) = &shed.wall {
        for k in [-1., 1.] {
            wall(b, w, None, shed.folded, |u| c + k * u, r, a, z, f, soffit, n);
        }
    }
    for p in aprons {
        for i in js::range(0., n) {
            for k in [-1., 1.] {
                let x = (p.left + p.right) / 2. + k * ((p.right - p.left) / 2. - 1.08);
                b.box_(Mat::STEEL, a + (i + 0.5) * pitch, x, (soffit + shed.hang) / 2., 0.028, soffit - shed.hang, 0.028, 0x6c7173);
            }
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn wall(b: &Batch, w: &Wall, upper: Option<[f64; 2]>, folded: bool, x: impl Fn(f64) -> f64, r: f64, a: f64, z: f64, f: f64, eave: f64, n: f64) {
    // The skin stands proud of the platform slab behind it.
    let face = x(r - 0.12);
    let out = x(r + 0.045);
    b.sweep(
        w.masonry.map_or(Mat::BASE, Finish::material),
        a,
        z,
        &[P(out, -1.42), P(out, w.sill), P(face, w.sill), P(face, f)],
        w.low.unwrap_or(w.panel),
        w.masonry.map_or(1., Finish::pitch),
        3.2,
    );
    if let Some(tiles) = w.masonry.filter(|_| !matches!(w.marks, Marks::None)) {
        // The courses are counted from the foot of the outer skin.
        let near = face + (face - out) * 0.03;
        let tile = tiles.pitch();
        let lines = matches!(w.marks, Marks::Lines(..));
        let (rise, run) = if lines { (0.2, 0.4 / 6.) } else { (0.1, 0.2) };
        let foot = w.sill + 1.42 + js::abs(face - out);
        let first = foot % rise;
        let top = w.sill + first - rise;
        let (every, color) = match w.marks {
            Marks::Lines(every, color) => (every, color),
            Marks::Strewn(count, color) => (1. / count, color),
            Marks::None => unreachable!(),
        };
        let rows = js::floor((top - f) / rise);
        let lay = |at: f64, wide: f64, high: f64, low: f64| {
            let finish = Sweep { uv_origin: at, ..Sweep::default() };
            b.sweep_with(tiles.material(), at, at + wide, &[P(near, high), P(near, low)], color, tile, 3.2, finish);
        };
        for (i, d) in js::range(0., f64::INFINITY).map(|i| (i, a + 0.3 + every * i)).take_while(|(_, d)| *d < z - 0.5) {
            if lines {
                lay(js::round(d / run) * run, run, top, f);
                continue;
            }
            // Every other course is laid half a brick further on.
            let k = (i * 7. + js::floor(i / 4.) * 5.) % rows;
            let up = js::round((foot - first) / rise) + 1. + k;
            let at = (js::round(d / run) + if up % 2. != 0. { 0.5 } else { 0. }) * run;
            lay(at, run * if i % 5. != 0. { 1. } else { 2. }, top - k * rise, top - (k + 1.) * rise);
        }
    }
    let panels = |low: f64, high: f64| {
        b.sweep(Mat::BASE, a, z, &[P(face, low), P(out, low), P(out, high), P(face, high), P(face, low)], w.panel, 1., 3.2);
    };
    if let Some([sill, head]) = upper {
        panels(w.head, sill);
        panels(head, eave);
        b.sweep(Mat::GLASS, a, z, &[P(out, sill), P(out, head)], 0xb8d0dc, 1., 3.2);
        let bays = js::round((z - a) / 1.1);
        for i in js::range_to(0., bays) {
            let d = js::min(js::max(a + (z - a) * i / bays, a + 0.03), z - 0.03);
            b.box_(Mat::PAINT, d, (face + out) / 2., (sill + head) / 2., 0.1, head - sill, 0.06, w.frame);
        }
    } else {
        panels(w.head, eave);
        if folded && !WEB_LOOK {
            let q = face + (face - out) * 0.05;
            b.sweep(ROOF_DECK, a, z, &[P(q, eave), P(q, w.head)], w.panel, 0.8, 3.2);
            // Rails about a metre apart (26236, 46503).
            for t in [1. / 3., 2. / 3.] {
                let (y, near) = (w.head + (eave - w.head) * t, face + (face - out) * 0.3);
                b.sweep(Mat::PAINT, a, z, &[P(q, y - 0.04), P(near, y - 0.04), P(near, y + 0.04), P(q, y + 0.04)], w.frame, 1., 3.2);
            }
        }
    }
    b.sweep(Mat::GLASS, a, z, &[P(out, w.sill), P(out, w.head)], 0xb8d0dc, 1., 3.2);
    for y in [w.sill, w.head] {
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(face + (face - out) * 0.08, y - 0.045), P(face + (face - out) * 0.08, y + 0.045), P(out, y + 0.045)],
            w.frame,
            1.,
            3.2,
        );
    }
    let pitch = (z - a) / n;
    for i in js::range(0., n) {
        let d = a + (i + 0.5) * pitch;
        if i % w.every != js::floor(w.every / 2.) {
            if let Some(tiles) = w.masonry.filter(|_| w.full) {
                let blank = [P(face, w.head + 0.02), P(face, w.sill - 0.02)];
                b.sweep(tiles.material(), d - pitch / 2., d + pitch / 2., &blank, w.panel, tiles.pitch(), 3.2);
            } else {
                b.box_(Mat::BASE, d, (face + out) / 2., (w.sill + w.head) / 2., 0.14, w.head - w.sill - 0.09, pitch, w.panel);
                if folded && !WEB_LOOK {
                    let q = (face + out) / 2. + js::sign(face - out) * 0.075;
                    b.sweep(ROOF_DECK, d - pitch / 2., d + pitch / 2., &[P(q, w.head - 0.045), P(q, w.sill + 0.045)], w.panel, 0.8, 3.2);
                }
            }
            continue;
        }
        b.box_(Mat::PAINT, d, (face + out) / 2., w.sill + (w.head - w.sill) * 0.42, 0.1, 0.055, pitch, w.frame);
        for j in (-1..=1).map(f64::from) {
            b.box_(Mat::PAINT, d + j * pitch / 3.4, (face + out) / 2., (w.sill + w.head) / 2., 0.1, w.head - w.sill, 0.06, w.frame);
        }
    }
    if w.studs != 0. {
        for i in js::range_to(0., n * w.studs) {
            let d = a + i * pitch / w.studs;
            b.box_(Mat::PAINT, d, face + (face - out) * 0.2, (w.head + eave) / 2., 0.09, eave - w.head, 0.07, w.frame);
        }
    }
    // Panel joints above and below the windows.
    if folded && !WEB_LOOK {
        return;
    }
    for y in [(w.head + upper.map_or(eave, |u| u[0])) / 2., (f + w.sill) / 2.] {
        b.sweep(Mat::STEEL, a, z, &[P(face + (face - out) * 0.03, y), P(face + (face - out) * 0.03, y + 0.018)], 0x9b9f9d, 1., 3.2);
    }
}

// Jichuk. Two slopes rise outwards from a valley over one row of columns.
// Tapered rafters and exposed purlins follow the platform photographs. Spacings
// are estimated. The strip below the valley is in jichuk_boards.rs.
pub fn butterfly(c: &Course, st: &Platform) -> bool {
    c.line.code == "K3" && st.stop.code == "319"
}
pub const VALLEY: f64 = 5.02;
const RISE: f64 = 0.92;
pub fn butterfly_roof(b: &Batch, a: f64, z: f64, center: f64, span: f64, ceiling: u32, steel: u32) {
    let half = span / 2.;
    let n = js::ceil((z - a) / 5.);
    let pitch = (z - a) / n;
    for k in [-1., 1.] {
        let x = |u: f64| center + k * u;
        let y = |u: f64| VALLEY + RISE * u / half;
        b.sweep(open_concrete::roof(b), a, z, &[P(x(0.), y(0.) + 0.12), P(x(half), y(half) + 0.12)], 0x737c7a, 1., 3.2);
        b.sweep(ROOF_DECK, a, z, &[P(x(0.), y(0.) + 0.08), P(x(half), y(half) + 0.08)], paint(ceiling, UNDERSIDE), 0.8, 3.2);
        b.sweep(
            Mat::IRON,
            a,
            z,
            &[P(x(half), y(half) - 0.17), P(x(half), y(half) + 0.19), P(x(half - 0.08), y(half) + 0.19)],
            0xc9c3b4,
            1.,
            3.2,
        );
        for j in (0..4).map(f64::from) {
            let u = half * (j + 0.75) / 4.1;
            let q = x(u);
            let h = y(u) + 0.08;
            b.sweep(Mat::IRON, a, z, &[P(q - 0.04, h), P(q - 0.04, h - 0.12), P(q + 0.04, h - 0.12), P(q + 0.04, h)], steel, 1., 3.2);
        }
        for i in js::range_to(0., n) {
            let d = a + i * pitch;
            // Deep at the column, shallow at the tip.
            b.rod(Mat::IRON, b.coord(d, x(0.1), y(0.1) - 0.2), b.coord(d, x(half * 0.52), y(half * 0.52) - 0.11), 0.17, steel, 0.17);
            b.rod(
                Mat::IRON,
                b.coord(d, x(half * 0.5), y(half * 0.5) - 0.09),
                b.coord(d, x(half - 0.05), y(half) - 0.05),
                0.1,
                steel,
                0.16,
            );
        }
    }
    b.sweep(
        Mat::IRON,
        a,
        z,
        &[P(center - 0.13, VALLEY + 0.1), P(center - 0.13, VALLEY - 0.3), P(center + 0.13, VALLEY - 0.3), P(center + 0.13, VALLEY + 0.1)],
        steel,
        1.,
        3.2,
    );
}
/// The underside of that roof, `u` from the valley.
pub fn butterfly_under(u: f64, span: f64) -> f64 {
    VALLEY + RISE * js::abs(u) / (span / 2.)
}

// Banwol. A translucent barrel vault runs along the middle of each
// platform between two sheets that rise from the columns to the eaves (30012, 46579).
pub fn vaulted(c: &Course, st: &Platform) -> bool {
    c.line.code == "K4" && st.stop.code == "447"
}
/// How far the sheets rise from the columns to the eaves. An estimate.
const WING: f64 = 0.7;
/// The beams `u` from the row of columns, above their heads.
pub fn vault_wing(u: f64, span: f64) -> f64 {
    WING * js::min(1., js::abs(u) / (span / 2.))
}
pub fn vault_roof(b: &Batch, a: f64, z: f64, center: f64, span: f64, y: f64, steel: u32, fascia: u32) {
    let half = span / 2.;
    let w = half * 0.5;
    let line = |u: f64| y + vault_wing(u, span);
    let spring = line(w);
    let m = 8.;
    let n = js::ceil((z - a) / 3.65);
    let pitch = (z - a) / n;
    let point = |j: f64| {
        let t = PI * j / m;
        P(center - w * js::cos(t), spring + 0.2 + 1.16 * js::sin(t))
    };
    for j in js::range(0., m) {
        let p = point(j);
        let q = point(j + 1.);
        b.sweep(SKYLIGHT, a, z, &[p, q], sheet(0xf0f2dc), 1., 3.2);
        if j != 0. {
            b.sweep(
                Mat::IRON,
                a,
                z,
                &[P(p[0] - 0.024, p[1]), P(p[0] - 0.024, p[1] - 0.07), P(p[0] + 0.024, p[1] - 0.07), P(p[0] + 0.024, p[1])],
                steel,
                1.,
                3.2,
            );
        }
        for i in js::range_to(0., n) {
            let d = a + i * pitch;
            b.rod(Mat::IRON, b.coord(d, p[0], p[1] - 0.05), b.coord(d, q[0], q[1] - 0.05), 0.05, steel, 0.08);
        }
    }
    for k in [-1., 1.] {
        let x = |u: f64| center + k * u;
        b.sweep(open_concrete::roof(b), a, z, &[P(x(w), spring + 0.24), P(x(half), line(half) + 0.24)], 0x5f7f94, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(x(w), spring + 0.2), P(x(half), line(half) + 0.2)], 0x8b9290, 1., 3.2);
        b.sweep(Mat::IRON, a, z, &[P(x(half), line(half) - 0.08), P(x(half), line(half) + 0.34), P(x(half - 0.08), line(half) + 0.34)], fascia, 1., 3.2);
        b.sweep(
            Mat::IRON,
            a,
            z,
            &[P(x(w - 0.07), spring - 0.14), P(x(w - 0.07), spring + 0.26), P(x(w + 0.07), spring + 0.26), P(x(w + 0.07), spring - 0.14)],
            steel,
            1.,
            3.2,
        );
        for i in js::range_to(0., n) {
            let d = a + i * pitch;
            b.rod(Mat::IRON, b.coord(d, x(0.), y - 0.12), b.coord(d, x(half - 0.06), line(half) + 0.04), 0.1, steel, 0.2);
        }
    }
}

// Singil Oncheon and Oido. Blue sheets on bent rafters over one column row of
// each platform, lowest in the middle.
pub fn arched(c: &Course, st: &Platform) -> bool {
    matches!(station_key(&c.line.code, &st.stop.code), ("K4", "454" | "456"))
}
/// Rise of its sheets from the girder in the middle to the edge. An estimate from
/// the end of the roof in 7331.
const ARCH_RISE: f64 = 0.6;
/// The sheets `u` from the middle, above the valley.
pub fn arch_under(u: f64, span: f64) -> f64 {
    ARCH_RISE * js::min(1., js::abs(u) / (span / 2.))
}
/// The bent rafters leave the head of the columns below the sheets and meet them
/// about two thirds of the way out.
fn rafter(u: f64, span: f64) -> f64 {
    arch_under(u, span) - 0.12 - 0.46 * (1. - js::sin(PI / 2. * js::min(1., js::abs(u) / (span * 0.34))))
}
// Oido (374, 7335, 7331) and Singil Oncheon (24116, 6693, 6698): two slopes rise
// from a deep girder over the row of columns, on bent rafters.
pub fn arch_roof(b: &Batch, a: f64, z: f64, center: f64, span: f64, y: f64, ceiling: u32, steel: u32, fascia: u32) {
    let half = span / 2.;
    // A rafter stands at each column, and one between them.
    let n = 2. * js::ceil((z - a) / 7.3);
    let pitch = (z - a) / n;
    for k in [-1., 1.] {
        let at = |u: f64, drop: f64| P(center + k * u, y + arch_under(u, span) - drop);
        b.sweep(open_concrete::roof(b), a, z, &[at(0., -0.05), at(half, -0.05)], 0x3f6d9d, 1., 3.2);
        // Ribbed sheets run down the slope (18774, 374).
        b.sweep(ROOF_DECK, a, z, &[at(0., 0.), at(half, 0.)], paint(ceiling, UNDERSIDE), 0.8, 3.2);
        for j in (1..=4).map(f64::from) {
            let [x, h, _] = at(half * j / 4.4, 0.);
            b.sweep(Mat::IRON, a, z, &[P(x - 0.03, h), P(x - 0.03, h - 0.12), P(x + 0.03, h - 0.12), P(x + 0.03, h)], steel, 1., 3.2);
        }
        for i in js::range_to(0., n) {
            for j in js::range(0., 6.) {
                let [p, q] = [j, j + 1.].map(|j| {
                    let u = (half - 0.12) * j / 6.;
                    b.coord(a + i * pitch, center + k * u, y + rafter(u, span))
                });
                b.rod(Mat::IRON, p, q, 0.1, steel, 0.16);
            }
        }
        let (x, y) = (center + k * half, y + ARCH_RISE);
        b.sweep(Mat::IRON, a, z, &[P(x, y - 0.12), P(x, y + 0.2), P(x - k * 0.08, y + 0.2)], fascia, 1., 3.2);
    }
    let girder = [P(center - 0.15, y), P(center - 0.15, y - 0.42), P(center + 0.15, y - 0.42), P(center + 0.15, y)];
    b.sweep(Mat::IRON, a, z, &girder, steel, 1., 3.2);
}

/// Deep brackets from a column along the rafters over it.
pub fn arch_arms(b: &Batch, d: f64, center: f64, span: f64, y: f64, steel: u32) {
    for k in [-1., 1.] {
        for j in js::range(0., 3.) {
            let [p, q] = [j, j + 1.].map(|j| {
                let u = 0.1 + span * 0.07 * j;
                b.coord(d, center + k * u, y + rafter(u, span) - 0.2 + 0.05 * j)
            });
            b.rod(Mat::IRON, p, q, 0.13, steel, 0.24);
        }
    }
}

// Hanyang University at Ansan and Ansan. Lattice frames carry two shallow
// slopes with a strip of yellowed roof light along the column row.
pub fn latticed(c: &Course, st: &Platform) -> bool {
    matches!(station_key(&c.line.code, &st.stop.code), ("K4", "449" | "453"))
}
#[allow(clippy::too_many_arguments)]
pub fn lattice_roof(b: &Batch, a: f64, z: f64, center: f64, span: f64, y: f64, ceiling: u32, steel: u32, fascia: u32, dense: bool) {
    let half = span / 2.;
    let n = js::ceil((z - a) / if dense { 3.2 } else { 6.4 });
    let pitch = (z - a) / n;
    let m = if dense { 6. } else { 5. };
    let rows: &[f64] = if dense { &[0.2, 0.5, 0.8] } else { &[0.5] };
    let light = 0.46;
    let at = |u: f64| y + 0.96 - 0.52 * u / half;
    for k in [-1., 1.] {
        let x = |u: f64| center + k * u;
        b.sweep(open_concrete::roof(b), a, z, &[P(x(light), at(light) + 0.05), P(x(half), at(half) + 0.05)], 0x7b8280, 1., 3.2);
        b.sweep(ROOF_DECK, a, z, &[P(x(light), at(light)), P(x(half), at(half))], paint(ceiling, UNDERSIDE), 0.8, 3.2);
        b.sweep(SKYLIGHT, a, z, &[P(x(0.), at(0.) + 0.12), P(x(light), at(light) + 0.06)], sheet(0xe9d38f), 1., 3.2);
        b.sweep(Mat::IRON, a, z, &[P(x(half), y + 0.12), P(x(half), y + 0.56), P(x(half - 0.09), y + 0.56)], fascia, 1., 3.2);
        for j in (1..=3).map(f64::from) {
            let u = light + (half - light) * (j - 0.4) / 3.;
            let h = at(u);
            b.sweep(
                Mat::IRON,
                a,
                z,
                &[P(x(u - 0.035), h), P(x(u - 0.035), h - 0.09), P(x(u + 0.035), h - 0.09), P(x(u + 0.035), h)],
                steel,
                1.,
                3.2,
            );
        }
        // Longitudinal lattices stand between the column row and the eave.
        for &row in rows {
        let q = x(half * row);
        let top = at(half * row) - 0.1;
        let foot = y + if dense { 0.04 + 0.28 * row } else { 0.1 };
        b.sweep(
            Mat::IRON,
            a,
            z,
            &[P(q - 0.03, foot), P(q - 0.03, foot + 0.06), P(q + 0.03, foot + 0.06), P(q + 0.03, foot)],
            steel,
            1.,
            3.2,
        );
        for i in js::range(0., n) {
            let d = a + i * pitch;
            for j in (0..4).map(f64::from) {
                b.rod(
                    Mat::IRON,
                    b.coord(d + pitch * j / 4., q, if j % 2. != 0. { top } else { foot }),
                    b.coord(d + pitch * (j + 1.) / 4., q, if j % 2. != 0. { foot } else { top }),
                    0.028,
                    steel,
                    0.028,
                );
            }
        }
        }
        // The lower chords of the space frame are braced crosswise too (#350).
        if dense {
            let low = |u: f64| y + 0.04 + 0.28 * u / half;
            for i in js::range(0., n) {
                let d = a + i * pitch;
                for (j, w) in [0., 0.2, 0.5, 0.8, 1.].windows(2).enumerate() {
                    let (u, v) = (half * w[0], half * w[1].min(0.985));
                    let (from, to) = if (i as usize + j) % 2 == 0 { (u, v) } else { (v, u) };
                    b.rod(Mat::IRON, b.coord(d, x(from), low(from)), b.coord(d + pitch, x(to), low(to)), 0.024, steel, 0.024);
                }
            }
        }
        for i in js::range_to(0., n) {
            let d = a + i * pitch;
            b.rod(Mat::IRON, b.coord(d, x(0.), y + 0.04), b.coord(d, x(half - 0.1), y + 0.32), 0.042, steel, 0.055);
            b.rod(Mat::IRON, b.coord(d, x(0.), at(0.) - 0.1), b.coord(d, x(half - 0.1), at(half) - 0.06), 0.042, steel, 0.055);
            for j in js::range(0., m) {
                let u = (half - 0.1) * j / m;
                let v = (half - 0.1) * (j + 1.) / m;
                let low = |q: f64| y + 0.04 + 0.28 * q / (half - 0.1);
                let high = |q: f64| at(q) - 0.08;
                b.rod(
                    Mat::IRON,
                    b.coord(d, x(u), if j % 2. != 0. { low(u) } else { high(u) }),
                    b.coord(d, x(v), if j % 2. != 0. { high(v) } else { low(v) }),
                    0.028,
                    steel,
                    0.028,
                );
            }
        }
    }
}

/// Outer bays of Handaeap: corrugated sheet rising to both eaves from the
/// column row, on purlins and deep tapered girders without a truss (#24738).
#[allow(clippy::too_many_arguments)]
pub fn girder_roof(b: &Batch, a: f64, z: f64, center: f64, span: f64, y: f64, ceiling: u32, steel: u32, fascia: u32) {
    let half = span / 2.;
    let at = |u: f64| girder_line(half, y, u);
    for k in [-1., 1.] {
        let x = |u: f64| center + k * u;
        b.sweep(open_concrete::roof(b), a, z, &[P(x(0.), at(0.) + 0.05), P(x(half), at(half) + 0.05)], 0x7b8280, 1., 3.2);
        b.sweep(ROOF_DECK, a, z, &[P(x(0.), at(0.)), P(x(half), at(half))], paint(ceiling, UNDERSIDE), 0.8, 3.2);
        b.sweep(Mat::IRON, a, z, &[P(x(half), at(half) - 0.3), P(x(half), at(half) + 0.14), P(x(half - 0.09), at(half) + 0.14)], fascia, 1., 3.2);
        for u in [0.22, 0.45, 0.68, 0.92].map(|r| r * half) {
            let h = at(u);
            let purlin = [P(x(u - 0.04), h), P(x(u - 0.04), h - 0.14), P(x(u + 0.04), h - 0.14), P(x(u + 0.04), h)];
            b.sweep(Mat::IRON, a, z, &purlin, steel, 1., 3.2);
        }
    }
}
/// Height of that sheet above the platform, `u` metres from the column row.
fn girder_line(half: f64, y: f64, u: f64) -> f64 {
    y + 0.5 + 0.55 * u / half
}
/// Share of the canopy at each end that stands on girders instead of a truss.
pub const GIRDER_ENDS: f64 = 0.28;
/// Pair of girders over one column, deepest at the column.
pub fn girder_arms(b: &Batch, d: f64, center: f64, span: f64, y: f64, steel: u32) {
    let half = span / 2.;
    let far = half - 0.12;
    let top = |u: f64| girder_line(half, y, u) - 0.14;
    let foot = |u: f64| top(u) - 0.46 + 0.3 * u / half;
    for k in [-1., 1.] {
        let x = |u: f64| center + k * u;
        b.quad(Mat::IRON, b.coord(d, x(0.), foot(0.)), b.coord(d, x(far), foot(far)), b.coord(d, x(far), top(far)), b.coord(d, x(0.), top(0.)), steel, 1.);
        for h in [&foot as &dyn Fn(f64) -> f64, &top] {
            let plate = [P(x(0.), h(0.)), P(x(far), h(far)), P(x(far), h(far) + 0.024), P(x(0.), h(0.) + 0.024)];
            b.sweep(Mat::IRON, d - 0.11, d + 0.11, &plate, steel, 1., 3.2);
        }
    }
}

/// Framed glass room with a bench along the wall and a sliding door.
/// `s` points from the platform to the wall, `x` lies on the wall.
pub fn waiting_booth(b: &Batch, d: f64, x: f64, s: f64, f: f64, (frame, panel): (u32, u32)) {
    let (w, l, h) = (1.9, 5.4, 2.36);
    let front = x - s * w;
    let mid = x - s * w / 2.;
    for u in [-l / 2., -0.62, 0.62, l / 2.] {
        b.box_(Mat::PAINT, d + u, front, f + h / 2., 0.11, h, 0.11, frame);
    }
    for k in [-1., 1.] {
        b.box_(Mat::GLASS, d + k * (l / 4. + 0.31), front, f + h / 2., 0.03, h - 0.1, l / 2. - 0.72, 0xb9ccd2);
        b.box_(Mat::GLASS, d + k * l / 2., mid, f + h / 2., w - 0.1, h - 0.1, 0.03, 0xb9ccd2);
        b.box_(Mat::PAINT, d + k * l / 2., mid, f + 0.05, w, 0.1, 0.1, frame);
        b.box_(Mat::PAINT, d + k * (l / 4. + 0.31), front, f + 0.05, 0.1, 0.1, l / 2. - 0.62, frame);
        b.box_(Mat::PAINT, d + k * l / 2., mid, f + 1.12, w, 0.06, 0.05, frame);
        b.box_(Mat::STEEL, d + k * 0.08, front - s * 0.05, f + 1.1, 0.04, 0.5, 0.035, 0xb8bcbd);
    }
    b.box_(Mat::GLASS, d, front - s * 0.02, f + h / 2., 0.03, h - 0.1, 1.13, 0xc8d6da);
    b.box_(Mat::PAINT, d, mid, f + h + 0.17, w + 0.12, 0.34, l + 0.12, frame);
    b.box_(Mat::PAINT, d, front - s * 0.068, f + h + 0.17, 0.015, 0.25, 2.6, panel);
    b.box_(Mat::LAMP, d, mid, f + h - 0.02, 0.16, 0.03, l - 1.4, 0xe8f0ff);
    b.box_(Mat::BASE, d, x - s * 0.32, f + 0.41, 0.46, 0.07, l - 0.9, 0xe4e2dc);
    b.box_(Mat::BASE, d, x - s * 0.26, f + 0.19, 0.3, 0.38, l - 1.1, 0xcfcac0);
}
/// Jichuk: waiting room of bare steel sheet and glass in the middle of the
/// island. The panes stand on sheet up to the knee and the corners are closed.
pub fn steel_room(b: &Batch, d: f64, x: f64, f: f64) {
    const SHEET: u32 = 0xa9acab;
    let (w, l, h) = (1.5, 3.1, 2.5);
    for s in [-1., 1.] {
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d + k * (l - 0.3), x + s * w, f + h / 2., 0.07, h, 0.6, SHEET);
            b.box_(Mat::STEEL, d + k * l, x + s * (w - 0.35), f + h / 2., 0.7, h, 0.07, SHEET);
            b.box_(Mat::STEEL, d + k * 1.72, x + s * w, f + 0.42, 0.06, 0.84, 1.86, SHEET);
            b.box_(Mat::GLASS, d + k * 1.72, x + s * w, f + 1.64, 0.03, 1.54, 1.86, 0xb9d0d0);
            b.box_(Mat::STEEL, d + k * 0.76, x + s * w, f + h / 2., 0.08, h, 0.07, SHEET);
        }
        b.box_(Mat::GLASS, d, x + s * w, f + 1.2, 0.03, 2.3, 1.46, 0xc4d6d6);
    }
    // The ends are glazed between the closed corners.
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, d + k * l, x, f + 0.42, 1.6, 0.84, 0.06, SHEET);
        b.box_(Mat::GLASS, d + k * l, x, f + 1.64, 1.6, 1.54, 0.03, 0xb9d0d0);
    }
    b.box_(Mat::STEEL, d, x, f + h + 0.08, 2. * w + 0.2, 0.2, 2. * l + 0.2, 0x9b9e9d);
    b.box_(Mat::LAMP, d, x, f + h - 0.03, 0.16, 0.03, l, 0xe8f0ff);
    for s in [-1., 1.] {
        b.box_(Mat::PAINT, d, x + s * 0.3, f + 0.42, 0.42, 0.06, 2.6, 0x3f5f7a);
    }
    b.box_(Mat::STEEL, d, x, f + 0.2, 0.5, 0.38, 2.2, 0x5a5f62);
}
