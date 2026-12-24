//! src/scene/stations/station-front.ts
//!
//! Street fronts of the elevated stations of Lines 3 and 4. Without them a
//! station seen from the road is only a long shed on piers. The links to the
//! photographs are in docs/seoul-line34-platforms.md. Which part is glass or
//! panel, the colours and the shape of the name board come from the pictures.
//! All sizes are estimates in metres. Heights are measured from the street.
use super::ansan_line::station_key;
use super::line_sheds::line_shed;
use crate::canvas::{Align, Baseline, Font, canvas_map, css, hex};
use crate::course::{Course, Platform};
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{ROOF_DECK, Wall};
use crate::scene::verge::verge_land;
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
/// Glazed gallery on slanted struts. Its foot rises along the front.
#[derive(Clone, Copy)]
struct Gallery {
    at: f64,
    width: f64,
    out: f64,
    low: f64,
    high: f64,
    top: f64,
    glass: u32,
    strut: u32,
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
struct Front {
    /// Side of the track in the direction of rising station codes.
    sides: &'static [f64],
    /// Centre along the track in the same direction.
    at: f64,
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
    pavilion: Option<Pavilion>,
    gallery: Option<Gallery>,
    bridge: Option<Bridge>,
    posts: Option<Posts>,
    vault: Option<Vault>,
    /// Blocks that step forward and up: centre, width, top and depth.
    blocks: &'static [(f64, f64, f64, f64)],
    name: Name,
}
const FRONT: Front = Front {
    sides: &[1., -1.],
    at: 0.,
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
    pavilion: None,
    gallery: None,
    bridge: None,
    posts: None,
    vault: None,
    blocks: &[],
    name: NAME,
};
/// Pale lift shaft of Daegok, the only one that is not glazed.
const SHAFT: u32 = 0xc9c6ba;
/// Springing of the round roof over the stairs of Singiloncheon.
const PORCH_HEAD: f64 = 4.5;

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
            length: 90.,
            depth: 1.6,
            top: 12.9,
            foot: Some(5.2),
            wall: 0xdcdfde,
            ribbons: &[(10.4, 11.9, 0x2e3b42), (6.2, 7.5, 0x2e3b42)],
            stripes: &[(12.1, 0.6, 0xc9694a), (8.3, 0.42, 0xc9694a)],
            name: Name { style: Style::Board, color: 0x2f7fa6, width: 7., ..NAME },
            ..FRONT
        },
        // Surisan. Pale panels and a glazed gallery on slanted green struts (#44225),
        // and a green footbridge over the road (#44233, #44230, #44235).
        ("K4", "445") => Front {
            sides: &[-1.],
            length: 56.,
            depth: 3.4,
            top: 12.8,
            wall: 0xd6d3ca,
            ribbons: &[(8.2, 11., 0x3f5a62)],
            doors: &[(-12., 7.)],
            canopy: Some(Canopy { color: 0xcfccc4, out: 1.5, height: 3.4, ..CANOPY }),
            feature: Some(Feature { kind: Kind::Grid, width: 24., y: 4.4, top: 8.6, color: 0x3b5358 }),
            gallery: Some(Gallery { at: 0., width: 26., out: 2.6, low: 6.3, high: 8.9, top: 11.4, glass: 0x4f7078, strut: 0x4f9a84 }),
            bridge: Some(Bridge { at: -22., reach: 22.6, deck: 5.9, pier: 12.6, color: 0x4f9d6e, turn: -1. }),
            name: Name { color: 0x3f74c0, width: 9., at: 20., ..NAME },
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
            at: 64.,
            length: 56.,
            depth: 16.,
            gap: Some(14.),
            top: 4.1,
            wall: 0x9a6a5c,
            finish: Wall::Brick,
            stripes: &[(3.4, 0.72, 0xb7c0cc)],
            doors: &[(-13., 6.4), (4., 3.4)],
            windows: &[(-4.5, 3.6, 1., 1.5), (12., 4.6, 1., 1.5), (21., 4.6, 1., 1.5)],
            pavilion: Some(Pavilion { at: -14., length: 25., fascia: 0xc2cad4, tiles: 0x7d5b4c, lantern: 0x9cc4ba }),
            canopy: Some(Canopy { color: 0xb7c0cc, out: 2.1, height: 3.05, ..CANOPY }),
            name: Name { style: Style::Slats, color: 0xe4e6e3, text: Some(0x2f55a8), width: 8., at: 5., ..NAME },
            ..FRONT
        },
        // Sangnoksu. Cream panels, one window strip between fine pink lines and
        // large blue letters on the wall itself.
        ("K4", "448") => Front {
            length: 84.,
            depth: 1.5,
            top: 13.,
            foot: Some(3.6),
            wall: 0xe3ded0,
            ribbons: &[(7., 8.7, 0x2c363d)],
            stripes: &[(8.75, 0.62, 0xcdb3a4), (6.35, 0.6, 0xcdb3a4)],
            base: Some((3.6, 0x7b5a54, Base::Wall(Wall::Brick))),
            doors: &[(0., 10.)],
            name: Name { color: 0x3b62a6, width: 15., y: Some(9.7), ..NAME },
            ..FRONT
        },
        // Jungang. A long cream wall over red brick.
        ("K4", "450") => Front {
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
                (14., 8., 1.7, 1.5),
                (27., 8., 1.7, 1.5),
                (40., 8., 1.7, 1.5),
                (50., 5., 1.7, 1.5),
            ],
            doors: &[(0., 9.), (-34., 5.)],
            name: Name { color: 0x35404f, width: 6.4, y: Some(5.5), at: -14., ..NAME },
            ..FRONT
        },
        // Gojan. Pale stone panels under a strip of green glass, a black porch,
        // a green glass lift tower and the pale blue vault of the shed (#26208).
        ("K4", "451") => Front {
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
            name: Name { color: 0x5a9fd0, width: 9., ..NAME },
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
        // Singiloncheon. White panels with brown joints, green glass strips and a
        // tapering window that ends in a half circle.
        ("K4", "454") => Front {
            sides: &[1.],
            length: 46.,
            depth: 5.,
            gap: Some(1.2),
            top: 12.,
            wall: 0xe3dfda,
            ribbons: &[(8., 10.4, 0x3f8f86), (3.4, 5.8, 0x274a50)],
            feature: Some(Feature { kind: Kind::Keystone, width: 8.6, y: 0.9, top: 13.2, color: 0x4aa294 }),
            doors: &[(12., 6.)],
            canopy: Some(Canopy { color: 0x3f9a5e, out: 2.2, height: 3.6, ..CANOPY }),
            stair: Some(Porch { at: 26.6, width: 5., color: 0x2f9c76 }),
            name: Name { color: 0xe9ecee, width: 10., y: Some(14.1), ..NAME },
            ..FRONT
        },
        // Jeongwang. A great white arch between dark gridded glass.
        ("K4", "455") => Front {
            length: 52.,
            depth: 2.,
            top: 12.,
            wall: 0x4a4d4c,
            feature: Some(Feature { kind: Kind::Arch, width: 19., y: 0., top: 16.4, color: 0xe6e5e0 }),
            doors: &[(0., 8.)],
            vault: Some(Vault { rise: 2.7, color: 0x8d8074 }),
            name: Name { style: Style::Dome, color: 0xe8ebe4, width: 6.4, y: Some(15.4), ..NAME },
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
            canopy: Some(Canopy { color: 0x8b8d8c, out: 3.6, height: 3.6, ..CANOPY }),
            name: Name { color: 0x3b6fc4, width: 9., y: Some(15.6), ..NAME },
            ..FRONT
        },
        _ => return None,
    })
}
/// Footprint on the map that the front at Banwol replaces.
pub fn front_site(line: &str, x: f64, z: f64) -> bool {
    line == "K4" && x == -6568. && z == 28211.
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
fn porch_sign(b: &Batch, st: &Platform) -> Mat {
    let id = format!("Seoul station porch {}{}", b.course.line.code, st.stop.code);
    let key = mat(&id);
    if !b.kit.has(key) {
        let map = canvas_map(768., 96., |g, w, h| {
            g.set_fill_style(css("#2467b5"));
            g.fill_rect(0., 0., w, h);
            g.set_fill_style(css("#f4f6f6"));
            g.set_text_baseline(Baseline::Middle);
            g.begin_path();
            g.arc(58., h / 2., 31., 0., 7.);
            g.fill();
            g.set_text_align(Align::Center);
            g.set_fill_style(css("#2467b5"));
            g.set_font(font(26.));
            g.fill_text(&st.stop.code, 58., h / 2. + 1., 56.);
            g.set_fill_style(css("#f4f6f6"));
            g.set_text_align(Align::Left);
            g.set_font(font(56.));
            g.fill_text(&st.stop.name, 112., h / 2. + 2., 290.);
            g.set_font(font(27.));
            g.fill_text(&st.stop.en, 424., h / 2. + 1., 190.);
            g.set_text_align(Align::Right);
            g.set_font(font(28.));
            g.fill_text("출입구", w - 26., h / 2. + 1., None);
        });
        b.kit.sign(&id, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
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
    /// Broad steps between two walls. The round glass roof runs over them.
    fn porch(&self, &Porch { at, width: w, color }: &Porch, depth: f64, wall: u32) {
        const FRAME: u32 = 0x3d5f58;
        let head = PORCH_HEAD;
        let r = w / 2.;
        let (n, steps) = (10., 8.);
        for k in [-1., 1.] {
            self.block(Wall::Panel.material(), at + k * (r + 0.4), head / 2. - 0.3, -depth / 2., 0.8, head + 0.6, depth, wall);
            self.block(Mat::STEEL, at + k * (r - 0.12), 2.5, -depth * 0.5, 0.06, 0.06, depth * 0.9, 0xb5b9b8);
        }
        for i in js::range(0., steps) {
            self.block(
                Mat::GRANITE,
                at,
                (i + 1.) * 0.16 - 0.3,
                -(i + 0.5) * depth / steps,
                w,
                (i + 1.) * 0.32 + 0.6,
                depth / steps,
                0xa9a59c,
            );
        }
        self.block(Mat::BASE, at, 3.6, -depth + 0.06, w, head - 2., 0.06, 0x5d6b6c);
        self.block(Mat::PAINT, at, head - 0.1, 0.14, w + 0.2, 0.62, 0.18, 0x2467b5);
        let ring = |i: f64, o: f64| self.point(at - js::cos(i * PI / n) * r, head + 0.2 + js::sin(i * PI / n) * r, o);
        let bays = js::max(2., js::round(depth / 1.25));
        for i in js::range(0., n) {
            self.b.quad(SKYLIGHT, ring(i, 0.2), ring(i + 1., 0.2), ring(i + 1., -depth), ring(i, -depth), color, 1.);
            for j in js::range_to(0., bays) {
                let o = 0.2 - (depth + 0.2) * j / bays;
                self.b.rod(Mat::STEEL, ring(i, o), ring(i + 1., o), 0.05, FRAME, 0.);
            }
            let hub = self.point(at, head + 0.2, 0.16);
            self.b.quad(Mat::GLASS, ring(i, 0.16), ring(i + 1., 0.16), hub, hub, color, 1.);
        }
        for i in [2.5, 5., 7.5] {
            self.b.rod(Mat::STEEL, self.point(at, head + 0.2, 0.2), ring(i, 0.2), 0.04, FRAME, 0.);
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
    fn gallery(&self, g: &Gallery) {
        let b = self.b;
        let &Gallery { at, width: w, out, low, high, top, glass, strut } = g;
        let n = js::round(w / 1.6);
        let half = w / 2.;
        let foot = |t: f64| low + (high - low) * (t / w + 0.5);
        let p = |t: f64, h: f64, o: f64| self.point(at + t, h, o);
        // Glass in front and at both ends, over a pale sloping edge.
        b.quad(Mat::BASE, p(-half, foot(-half), out), p(half, foot(half), out), p(half, top, out), p(-half, top, out), glass, 1.);
        b.quad(
            Mat::GLASS,
            p(-half, foot(-half), out + 0.04),
            p(half, foot(half), out + 0.04),
            p(half, top, out + 0.04),
            p(-half, top, out + 0.04),
            0xa9c6ca,
            1.,
        );
        for e in [-half, half] {
            b.quad(Mat::BASE, p(e, foot(e), 0.), p(e, foot(e), out), p(e, top, out), p(e, top, 0.), glass, 1.);
        }
        b.quad(
            Mat::CEMENT,
            p(-half, foot(-half) - 0.3, out),
            p(half, foot(half) - 0.3, out),
            p(half, foot(half) - 0.3, 0.),
            p(-half, foot(-half) - 0.3, 0.),
            0xb9b6ac,
            1.,
        );
        b.rod(Mat::PAINT, p(-half - 0.1, foot(-half) - 0.12, out), p(half + 0.1, foot(half) - 0.12, out), 0.36, 0xd9d6cc, 0.7);
        self.block(Mat::PAINT, at, top + 0.2, out / 2. - 0.1, w + 1., 0.44, out + 0.9, 0xc3bdac);
        for i in js::range_to(0., n) {
            let t = (i / n - 0.5) * w;
            self.block(Mat::STEEL, at + t, (foot(t) + top) / 2., out + 0.06, 0.07, top - foot(t), 0.09, 0x5d6766);
        }
        for k in [0.36, 0.7] {
            let h = |t: f64| foot(t) + (top - foot(t)) * k;
            b.rod(Mat::STEEL, p(-half, h(-half), out + 0.06), p(half, h(half), out + 0.06), 0.06, 0x5d6766, 0.);
        }
        // Pairs of struts lean out from the foot of the glass below.
        for c in [-0.38, -0.08, 0.22, 0.44] {
            for k in [-1., 1.] {
                let t = c * w + k * 1.3;
                b.rod(Mat::PAINT, p(c * w + k * 0.25, 4.5, 0.25), p(t, foot(t) - 0.35, out - 0.35), 0.24, strut, 0.);
            }
        }
    }
    /// Deck on a green girder, posts with open glazing and a flat roof.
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
                    let u = reach(hs[i - 1]) + 0.8;
                    let v = reach(hs[i]) + 0.8 * if i == hs.len() - 1 { 0. } else { 1. };
                    b.quad(
                        Mat::PAINT,
                        point(-u, hs[i - 1], 0.06),
                        point(u, hs[i - 1], 0.06),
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

/// Street front beside the outer edges `lo` and `hi` of the station.
pub fn station_front(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let c = &*b.course;
    let Some(f) = station_front_of(c, st) else { return };
    let dir = c.dir;
    let street = st.ground.unwrap_or(0.) - c.frame(st.d).y;
    for wanted in f.sides {
        // Sides and offsets are written for the outbound course.
        let s = wanted * dir * c.layout_sign(st.d);
        let edge = if s < 0. { lo } else { hi };
        let inner = edge + s * f.gap.unwrap_or(0.12);
        let out = inner + s * f.depth;
        let yaw = s * PI / 2.;
        let face = Face { b, mid: st.d + f.at * dir, dir, street, out, s };
        let y = |h: f64| face.y(h);
        let half = f.length / 2.;
        let foot = f.foot.unwrap_or(0.);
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
            b.sweep(finish, a, z, &[P(out, y(low)), P(out, y(f.top))], f.wall, pitch, 6.);
            b.sweep(Mat::CEMENT, a, z, &[P(out, y(f.top)), P(inner, y(f.top))], 0x9a9b97, 2., 6.);
            if f.gap.is_some() {
                b.sweep(finish, a, z, &[P(inner, y(f.top)), P(inner, y(low))], f.wall, pitch, 6.);
                // The same windows face the platform.
                for &(sill, head, color) in f.ribbons {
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
            if let Some(shed) = line_shed(c, st) {
                let x = edge + s * 0.09;
                for [sill, head] in shed.wall.iter().map(|w| [w.sill, w.head]).chain(shed.upper) {
                    b.sweep(SKYLIGHT, a, z, &[P(x, sill), P(x, head)], tint(0xe9f1f4, 2.1), 1., 6.);
                }
            }
            if let Some((h, color, base)) = f.base {
                if foot > 0. {
                    // Set back below the overhanging upper floor, with dark bays between.
                    let back = inner + s * 0.25;
                    b.sweep(base.material(), a, z, &[P(back, y(-1.2)), P(back, y(h))], color, base.pitch(), 6.);
                } else {
                    face.strip(base.material(), -half, half, -1.2, h, 0.05, color, base.pitch());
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
                    face.block(Mat::STEEL, t, f.top / 2., 0.03, 0.07, f.top, 0.07, 0x8d8985);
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
            face.block(Mat::BASE, t, 1.5, o + 0.06, w, 3., 0.05, 0x1f2a2e);
            face.block(Mat::GLASS, t, 1.35, o + 0.1, w - 0.2, 2.6, 0.03, 0x8fb0b4);
            for i in js::range_to(0., 4.) {
                face.block(Mat::STEEL, t + (i / 4. - 0.5) * w, 1.5, o + 0.12, 0.08, 3., 0.08, 0x9ba2a2);
            }
            face.block(Mat::STEEL, t, 2.66, o + 0.12, w, 0.07, 0.08, 0x9ba2a2);
            face.block(Mat::TILE, t, 0.06, o + 1.5, w + 1.2, 0.16, 2.8, 0xb9b2a8);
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
                let sign = porch_sign(b, st);
                b.face(sign, face.at(t), out + s * (canopy.out + 0.03), y(canopy.height + canopy.tall / 2.), 4.6, 0.575, yaw, WHITE, 0.);
                if let Some(color) = canopy.piers {
                    for k in [-1., 1.] {
                        let brick = Wall::Brick.material();
                        face.block(brick, t + k * w / 2., canopy.height / 2., canopy.out - 0.5, 0.75, canopy.height, 0.75, color);
                    }
                }
            } else {
                let h = if foot > 0. { foot + 0.34 } else { 3.45 };
                b.face(porch_sign(b, st), face.at(t), out + s * 0.08, y(h), 4.6, 0.575, yaw, WHITE, 0.);
            }
        }
        if let Some(g) = &f.feature {
            face.feature(g);
        }
        if let Some(g) = &f.pavilion {
            face.pavilion(g, f.top, f.depth);
        }
        if let Some(g) = &f.gallery {
            face.gallery(g);
        }
        if let Some(g) = &f.bridge {
            face.footbridge(g);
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
            b.face(porch_sign(b, st), face.at(porch.at), out + s * 0.25, y(PORCH_HEAD - 0.1), 4.6, 0.575, yaw, WHITE, 0.);
        }
        let n = &f.name;
        let w = n.width;
        let h = w * 0.375;
        let t = n.at;
        let base = n.y.unwrap_or(f.top + 0.35);
        let key = name_sign(b, st, n);
        let o = if n.style == Style::Dome {
            1.2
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
