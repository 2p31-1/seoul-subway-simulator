//! src/scene/stations/line2-finish.ts
//!
//! Line 2 opened its elevated stations between 1980 and 1984 to one plan:
//! a tiled dado, a band of bronze windows, louvres or cream cladding, and
//! a single gable over both tracks. Finishes were read from photographs.
//! Links, and what was estimated, are in docs/seoul-elevated-platforms.md.
use crate::canvas::{Gradient, Ink, Pen, canvas_map, css, hex};
use crate::course::{Course, Platform};
use crate::geom::Color;
use crate::js;
use crate::material::{Mat, Material, Surfaces, WEB_LOOK, mat};
use crate::scene::geometry::{Batch, P, random};
use serde::Deserialize;
use std::sync::{Arc, OnceLock};

/// Where the roof lets daylight in.
#[derive(Clone, Copy, PartialEq)]
pub enum Skylight {
    Ridge,
    Aisle,
    Patch,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Seat {
    Shells,
    Plank,
    Tiled,
    Metal,
}
/// Bottom and top above the platform, and colour.
#[derive(Clone, Copy)]
pub struct Louvre {
    pub from: f64,
    pub to: f64,
    pub color: u32,
}
/// Floor and doors, shared with stations that have shells of their own.
#[derive(Clone, Copy)]
pub struct Look {
    pub floor: Tile,
    pub paving: u32,
    pub border: Option<u32>,
    /// Platform gates of half height.
    pub gates: bool,
    /// Door heads of bare metal.
    pub bare: bool,
}
pub struct Elevated {
    /// Glazed dado tile.
    pub brick: u32,
    pub tile: Tile,
    /// Large stone slabs in place of tile.
    pub stone: bool,
    /// Coloured figure in the tiles.
    pub accent: Option<u32>,
    /// Window band above the platform floor.
    pub sill: f64,
    pub head: f64,
    /// Height of a low row of sliding sashes.
    pub pane: Option<f64>,
    pub sash: u32,
    pub cladding: u32,
    pub louvre: Option<Louvre>,
    pub post: u32,
    pub round: bool,
    pub beam: u32,
    pub deck: u32,
    pub light: Skylight,
    pub slit: f64,
    pub look: Look,
    pub seat: Seat,
    /// Bay with a drinks machine.
    pub vendor: Option<f64>,
}
const fn look(floor: Tile, paving: u32) -> Look {
    Look { floor, paving, border: None, gates: false, bare: false }
}
/// Daerim, and what the others have in common with it.
static DAERIM: Elevated = Elevated { vendor: Some(14.), ..PLAIN };
const PLAIN: Elevated = Elevated {
    brick: 0xf0ebdc,
    tile: Tile::Brick,
    stone: false,
    accent: Some(0xc4642f),
    sill: 1.12,
    head: 2.5,
    pane: None,
    sash: 0x352f2c,
    cladding: 0x9a978d,
    louvre: Some(Louvre { from: 2.6, to: 3.86, color: 0x918d82 }),
    post: 0xe3e4d8,
    round: false,
    beam: 0xc2c0b3,
    deck: 0x3e4141,
    light: Skylight::Aisle,
    slit: 0.1,
    look: look(Tile::Lattice, 0xdedad4),
    seat: Seat::Tiled,
    vendor: None,
};
static TTUKSEOM: Elevated = Elevated {
    brick: 0xccd8b6,
    accent: None,
    sill: 1.17,
    head: 2.6,
    sash: 0x3b3129,
    cladding: 0x8d8f83,
    louvre: Some(Louvre { from: 2.68, to: 4.02, color: 0x5a4d41 }),
    post: 0xd3d3c2,
    beam: 0xc9c4b2,
    deck: 0x5a6b64,
    light: Skylight::Ridge,
    slit: 1.24,
    look: Look { border: Some(0x8d9095), ..look(Tile::Herringbone, 0xa0938b) },
    seat: Seat::Plank,
    vendor: Some(26.),
    ..PLAIN
};
static GUUI: Elevated = Elevated {
    brick: 0xc6d7bd,
    accent: None,
    sill: 1.17,
    head: 2.58,
    sash: 0x3b3230,
    cladding: 0xe4e3d8,
    louvre: Some(Louvre { from: 3.3, to: 4.1, color: 0x55504a }),
    post: 0xd7e2d4,
    beam: 0xc1cbb8,
    deck: 0x4c5856,
    light: Skylight::Ridge,
    slit: 0.36,
    look: look(Tile::Terrazzo, 0xa39d92),
    seat: Seat::Shells,
    vendor: Some(8.),
    ..PLAIN
};
static GANGBYEON: Elevated = Elevated {
    brick: 0xf0e6cb,
    accent: None,
    sill: 1.17,
    head: 2.62,
    sash: 0x352d2a,
    cladding: 0xe9e6da,
    louvre: None,
    post: 0xc6d2d0,
    beam: 0xc3c5b8,
    deck: 0x49565c,
    light: Skylight::Ridge,
    slit: 0.36,
    look: Look { gates: true, ..look(Tile::Terrazzo, 0xa8a49c) },
    seat: Seat::Shells,
    vendor: Some(20.),
    ..PLAIN
};
static JAMSILLARU: Elevated = Elevated {
    brick: 0xe5cb98,
    accent: None,
    sill: 1.17,
    head: 2.6,
    sash: 0x3e3431,
    cladding: 0xe8e5d9,
    louvre: None,
    post: 0xcfd9d0,
    beam: 0xbfc6b8,
    deck: 0x4b5658,
    light: Skylight::Ridge,
    slit: 0.42,
    look: look(Tile::Terrazzo, 0x9d988f),
    seat: Seat::Shells,
    vendor: Some(26.),
    ..PLAIN
};
static SINDAEBANG: Elevated = Elevated {
    brick: 0xa6938c,
    stone: true,
    accent: None,
    sill: 1.04,
    head: 3.45,
    pane: Some(0.66),
    sash: 0xb3b8b4,
    cladding: 0xb9aba5,
    louvre: None,
    post: 0xada09a,
    round: true,
    beam: 0xb4b9b7,
    deck: 0x7f8584,
    light: Skylight::Patch,
    look: look(Tile::Slabs, 0x868c8a),
    seat: Seat::Metal,
    ..PLAIN
};
static GURO_DIGITAL: Elevated = Elevated {
    brick: 0xa3c3ce,
    tile: Tile::Upright,
    accent: Some(0x7396c4),
    head: 2.52,
    sash: 0x44342b,
    cladding: 0x837f77,
    louvre: Some(Louvre { from: 2.62, to: 3.86, color: 0x7b776f }),
    post: 0x2b8263,
    beam: 0x2f7d5d,
    deck: 0x3f4343,
    look: look(Tile::Terrazzo, 0x8f8a83),
    seat: Seat::Plank,
    ..PLAIN
};
pub fn elevated(c: &Course, st: &Platform) -> Option<&'static Elevated> {
    if c.line.code != "K2" {
        return None;
    }
    Some(match &*st.stop.code {
        "210" => &TTUKSEOM,
        "213" => &GUUI,
        "214" => &GANGBYEON,
        "215" => &JAMSILLARU,
        "231" => &SINDAEBANG,
        "232" => &GURO_DIGITAL,
        "233" => &DAERIM,
        _ => return None,
    })
}
/// Hanyang University, Seongsu, Konkuk University, Yongdap and Sindap have
/// shells of their own but share the floor and signs. Seongsu's door heads are bare metal.
pub fn line_two_look(c: &Course, st: &Platform) -> Option<Look> {
    if let Some(shed) = elevated(c, st) {
        return Some(shed.look);
    }
    match &*st.stop.code {
        _ if !["K2", "K2S"].contains(&&*c.line.code) => None,
        "209" => Some(look(Tile::Campus, 0xbda98c)),
        "211" => Some(Look { bare: true, ..look(Tile::Campus, 0xb4a48c) }),
        "212" => Some(look(Tile::Terrazzo, 0x8b8983)),
        "211-1" => Some(look(Tile::Terrazzo, 0xafb1b1)),
        "211-2" => Some(look(Tile::Terrazzo, 0x9d9a95)),
        _ => None,
    }
}

/// Burgundy enamel closes the gap between the door heads and the ceiling at
/// Seoul Station and City Hall (4126, 5240, 28633, 27983) of Line 1, Jamsil, Hongik University and Seoul National
/// University of Education (Line 3). It leans over the
/// platform towards the row of lamps (photographs of 2023 to 2025).
pub fn door_lining(b: &Batch, line: &str, stop: &str, [a, z]: [f64; 2], x: f64, s: f64, base: f64, ceiling: f64) {
    if WEB_LOOK || !matches!((line, stop), ("K1" | "K1S" | "K1D", "132" | "133") | ("K2", "216" | "239") | ("K3", "340")) || ceiling - base < 0.08 {
        return;
    }
    let at = |out: f64, up: f64| P(x + s * out, base + (ceiling - base) * up);
    b.sweep(Mat::DOOR_HEAD, a, z, &[at(-0.11, 0.), at(-0.11, 1.), at(0.27, 1.), at(0.21, 0.72), at(0.16, 0.4), at(0.12, 0.)], 0x76535d, 1., 3.2);
}

/// Half length of the ticket hall below the platforms.
pub const LINE_TWO_HALL: f64 = 49.;
/// The stairs hug the outer wall. Offsets run inwards from the wall face.
pub const STAIR_OFFSET: f64 = 1.36;
pub const STAIR_HALF: f64 = 1.08;
pub fn stair_axis(left: f64, right: f64, fence: f64) -> f64 {
    if fence < 0. { left + STAIR_OFFSET } else { right - STAIR_OFFSET }
}

/// Surfaces drawn on a canvas of their own.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Tile {
    Brick,
    Upright,
    Terrazzo,
    /// Unglazed squares of 0.15 m with open joints.
    Small,
    /// The same squares at 0.3 m, on Line 5.
    Square,
    Quarry,
    Pavers,
    Octagon,
    Steps,
    Herringbone,
    Lattice,
    Slabs,
    Panels,
    Hazard,
    Sheeting,
    Glazed,
    /// Polished beige stone of the Hanyang and Seongsu platforms.
    Campus,
}
impl Tile {
    /// Metres covered by one repeat of the canvas.
    pub const fn repeat(self) -> f64 {
        match self {
            Self::Brick => 0.96,
            Self::Upright => 0.88,
            Self::Terrazzo | Self::Steps => 1.6,
            Self::Campus => 3.2,
            Self::Small => 1.2,
            Self::Square => 2.4,
            Self::Quarry => 0.96,
            Self::Pavers => 0.6,
            Self::Octagon => 0.8,
            Self::Herringbone => 0.9,
            Self::Lattice => 1.2,
            Self::Slabs | Self::Panels => 2.4,
            Self::Sheeting => 1.7,
            Self::Hazard => 1.,
            Self::Glazed => 1.92,
        }
    }
    const fn pixels(self) -> f64 {
        if matches!(self, Self::Glazed | Self::Campus | Self::Lattice) { 1024. } else { 256. }
    }
    fn paint(self) -> (&'static str, fn(&Pen, f64, f64)) {
        match self {
            Self::Brick => ("line2-brick", brick),
            Self::Upright => ("line2-upright", upright),
            Self::Terrazzo => ("line2-terrazzo", terrazzo),
            Self::Small => ("line2-small", small),
            Self::Square => ("line2-square", small),
            Self::Quarry => ("line2-quarry", quarry),
            Self::Pavers => ("line2-pavers", pavers),
            Self::Octagon => ("line2-octagon", octagon),
            Self::Steps => ("line2-steps", steps),
            Self::Herringbone => ("line2-herringbone", herringbone),
            Self::Lattice => ("line2-lattice", lattice),
            Self::Slabs => ("line2-slabs", slabs),
            Self::Panels => ("line2-panels", panels),
            Self::Hazard => ("line2-hazard", hazard),
            Self::Sheeting => ("line2-sheeting", sheeting),
            Self::Glazed => ("line2-glazed", glazed),
            Self::Campus => ("line2-campus", campus),
        }
    }
}

#[derive(Default)]
struct Made([OnceLock<Mat>; 17]);
/// The material of a surface, drawn when a station first asks for it.
pub fn finish(kit: &Surfaces, kind: Tile) -> Mat {
    *kit.memo.peek(Made::default).0[kind as usize].get_or_init(|| {
        let (name, paint) = kind.paint();
        if kit.has(mat(name)) {
            return mat(name);
        }
        let map = Some(Arc::new(canvas_map(kind.pixels(), kind.pixels(), paint).repeating()));
        let plain = Material::standard();
        kit.set(
            name,
            match kind {
                Tile::Sheeting => Material { map, roughness: 0.5, transparent: true, opacity: 0.78, depth_write: false, ..plain },
                // Stands in for the light that the pale floor throws back up.
                Tile::Panels => Material {
                    map: map.clone(),
                    emissive: Color::of(0xffffff),
                    emissive_map: map,
                    emissive_intensity: if WEB_LOOK { 0.22 } else { 0.42 },
                    roughness: 0.7,
                    ..plain
                },
                Tile::Glazed => Material { map: map.clone(), bump_map: map, bump_scale: 0.008, roughness: 0.2, ..plain },
                Tile::Campus => Material { map: map.clone(), bump_map: map, bump_scale: 0.0015, roughness: 0.3, ..plain },
                Tile::Brick | Tile::Upright => Material { map: map.clone(), bump_map: map, bump_scale: 0.012, roughness: 0.3, ..plain },
                _ => Material { map: map.clone(), bump_map: map, bump_scale: 0.004, roughness: 0.42, ..plain },
            },
        )
    })
}

/// `rgb(r,g,b)` of whole numbers.
fn rgb(r: f64, g: f64, b: f64) -> Ink {
    hex((r as u32) << 16 | (g as u32) << 8 | b as u32)
}
// Canvas u is the profile direction of a sweep and v the chainage.
/// Running bond, eight courses. Tiles 0.24 by 0.115 m, joints left dark.
fn brick(p: &Pen, w: f64, h: f64) {
    let rng = random(210.);
    p.set_fill_style(css("#5d5b55"));
    p.fill_rect(0., 0., w, h);
    let shine = css("#ffffff30");
    for i in 0..8 {
        let (x, shift) = (i as f64 * 32., if i % 2 == 1 { 32. } else { 0. });
        for j in -1..4 {
            let y = j as f64 * 64. + shift;
            let v = js::round(229. + 23. * rng.next());
            p.set_fill_style(rgb(v, v, v - 3.));
            p.fill_rect(x + 2., y + 2., 28., 60.);
            p.set_fill_style(shine);
            p.fill_rect(x + 25., y + 4., 3., 56.);
        }
    }
}
/// Glazed facing brick of the Hanyang platforms, 0.192 by 0.096 m. No two
/// firings match: a few in ten are slightly browner or redder, and the glaze pools
/// darker along the lower edge.
fn glazed(p: &Pen, w: f64, h: f64) {
    let rng = random(209.);
    p.set_fill_style(css("#3d3833"));
    p.fill_rect(0., 0., w, h);
    let (course, tile) = (w / 20., h / 10.);
    let (pool, lip) = (css("#5a3c2030"), css("#ffffff3a"));
    for i in 0..20 {
        let x = i as f64 * course;
        // The brick across the seam is one brick.
        let row: Vec<[f64; 3]> = (0..10)
            .map(|_| {
                let v = 220. + 21. * rng.next();
                match rng.next() {
                    r if r < 0.1 => [v - 2., v - 10., v - 19.],
                    r if r < 0.3 => [v, v - 4., v - 10.],
                    r if r < 0.42 => [v - 10., v - 14., v - 19.],
                    r if r < 0.6 => [241., 240., 236.],
                    _ => [v, v - 1., v - 3.],
                }
            })
            .collect();
        for j in 0..11 {
            let y = (j as f64 - if i % 2 == 1 { 0.5 } else { 0. }) * tile;
            let [r, g, b] = row[j % 10].map(js::round);
            p.set_fill_style(rgb(r, g, b));
            p.fill_rect(x + 3.5, y + 3.5, course - 7., tile - 7.);
            p.set_fill_style(pool);
            p.fill_rect(x + 3.5, y + 3.5, 5., tile - 7.);
            p.set_fill_style(lip);
            p.fill_rect(x + course - 6., y + 5., 2., tile - 10.);
        }
    }
}
/// Beige stone, 0.4 m square and polished. Each slab was cut from another part
/// of the block: some are pinker, some greyer (blog photograph 222833612899-24).
fn campus(p: &Pen, w: f64, h: f64) {
    let rng = random(2090.);
    let n = 8;
    let u = w / n as f64;
    for i in 0..n {
        for j in 0..n {
            let v = 224. + 22. * rng.next();
            let warm = 11. * rng.next();
            p.set_fill_style(rgb(js::round(v), js::round(v - 2. - warm * 0.5), js::round(v - 5. - warm)));
            p.fill_rect(i as f64 * u, j as f64 * u, u, u);
        }
    }
    let [dark, light] = ["#7d705c48", "#fffdf466"].map(css);
    for _ in 0..26000 {
        p.set_fill_style(if rng.next() > 0.5 { dark } else { light });
        speck(p, &rng, w, h, || 1. + rng.next() * 2.2);
    }
    p.set_fill_style(css("#857a69"));
    for i in 0..n {
        p.fill_rect(i as f64 * u, 0., 2., h);
        p.fill_rect(0., i as f64 * u, w, 2.);
    }
}
fn upright(p: &Pen, w: f64, h: f64) {
    let rng = random(232.);
    p.set_fill_style(css("#75807f"));
    p.fill_rect(0., 0., w, h);
    for j in 0..8 {
        let shift = if j % 2 == 1 { 32. } else { 0. };
        for i in -1..4 {
            let v = js::round(222. + 29. * rng.next());
            p.set_fill_style(rgb(v, v, v));
            p.fill_rect(i as f64 * 64. + shift + 2., j as f64 * 32. + 2., 60., 28.);
        }
    }
}
fn terrazzo(p: &Pen, w: f64, h: f64) {
    let rng = random(213.);
    for i in 0..4 {
        for j in 0..4 {
            let v = js::round(226. + 16. * rng.next());
            p.set_fill_style(rgb(v, v - 1., v - 5.));
            p.fill_rect(i as f64 * 64., j as f64 * 64., 64., 64.);
        }
    }
    let [dark, light] = ["#8b857a66", "#ffffff80"].map(css);
    for _ in 0..5200 {
        p.set_fill_style(if rng.next() > 0.44 { dark } else { light });
        speck(p, &rng, w, h, || 1. + rng.next() * 1.4);
    }
    p.set_fill_style(css("#8f8b84"));
    for i in 0..4 {
        p.fill_rect(i as f64 * 64., 0., 1., h);
        p.fill_rect(0., i as f64 * 64., w, 1.);
    }
}
fn speck(p: &Pen, rng: &crate::scene::geometry::Random, w: f64, h: f64, size: impl Fn() -> f64) {
    let (x, y) = (rng.next() * w, rng.next() * h);
    let (w, h) = (size(), size());
    p.fill_rect(x, y, w, h);
}
/// Bricks of 3:1. The bond closes after six units each way.
fn herringbone(p: &Pen, w: f64, h: f64) {
    let rng = random(25115.);
    let n = 12;
    let u = w / n as f64;
    p.set_fill_style(css("#77726c"));
    p.fill_rect(0., 0., w, h);
    for y in -6..n + 3 {
        for k in -2..3 {
            let x = y + 6 * k;
            for (i, j, l, m) in [(x, y, 3., 1.), (x - 1, y, 1., 3.)] {
                let v = js::round(211. + 31. * rng.next());
                p.set_fill_style(rgb(v, v - 3., v - 7.));
                p.fill_rect(i as f64 * u + 1., j as f64 * u + 1., l * u - 2., m * u - 2.);
            }
        }
    }
}
/// Daerim (#777, #25946): printed tiles of 0.15 m. Four of them make a field of
/// greyish brown between cream strips, whose pointed ends meet at each crossing.
fn lattice(p: &Pen, w: f64, h: f64) {
    const N: usize = 4;
    let rng = random(233.);
    let pitch = w / N as f64;
    let strip = pitch * 0.23;
    let half = pitch / 2.;
    // A strip runs along both edges of the canvas, half of it on either side.
    let at = |i: usize| i as f64 * pitch;
    for i in 0..2 * N {
        for j in 0..2 * N {
            let v = js::round(203. + 9. * rng.next());
            p.set_fill_style(rgb(v, v - 5., v - 16.));
            p.fill_rect(i as f64 * half, j as f64 * half, half, half);
            let v = js::round(106. + 13. * rng.next());
            p.set_fill_style(rgb(v + 4., v - 1., v + 1.));
            let from = |k: usize| k as f64 * half + if k % 2 == 0 { strip / 2. } else { 0. };
            p.fill_rect(from(i), from(j), half - strip / 2., half - strip / 2.);
        }
    }
    p.set_stroke_style(css("#7d766d"));
    p.set_line_width(2.5);
    p.begin_path();
    for i in 0..=N {
        for j in 0..=N {
            for (a, b) in [(1., 1.), (1., -1.)] {
                p.move_to(at(i) - a * strip / 2., at(j) - b * strip / 2.);
                p.line_to(at(i) + a * strip / 2., at(j) + b * strip / 2.);
            }
        }
    }
    p.stroke();
    // Joints between the tiles, through the fields and along the strips.
    p.set_fill_style(css("#6a645d"));
    for i in 0..=2 * N {
        let x = i as f64 * half;
        if i % 2 == 1 {
            p.fill_rect(x - 1.5, 0., 3., h);
            p.fill_rect(0., x - 1.5, w, 3.);
            continue;
        }
        // The crossings are cut by the diagonals alone.
        for j in 0..N {
            let (from, long) = (at(j) + strip / 2., pitch - strip);
            p.fill_rect(x - strip / 2. - 1., from, 2., long);
            p.fill_rect(x + strip / 2. - 1., from, 2., long);
            p.fill_rect(from, x - strip / 2. - 1., long, 2.);
            p.fill_rect(from, x + strip / 2. - 1., long, 2.);
        }
    }
}
/// Grey granite with narrow black slabs in a staggered sequence.
fn slabs(p: &Pen, w: f64, h: f64) {
    let rng = random(231.);
    for i in 0..8 {
        let y = i as f64 * 32.;
        for j in 0..4 {
            let x = j as f64 * 64.;
            let v = js::round(205. + 34. * rng.next());
            let shift = if i % 2 == 1 { 32. } else { 0. };
            p.set_fill_style(rgb(v, v + 1., v));
            for wrap in [0., -w] {
                p.fill_rect(x + shift + wrap, y, 64., 32.);
            }
            if i % 2 == 0 && (i / 2 + j) % 2 == 0 {
                p.set_fill_style(css("#4c5054"));
                p.fill_rect(x, y, 64., 16.);
            }
        }
    }
    let [dark, light] = ["#6b6d6d55", "#ffffff48"].map(css);
    for _ in 0..4200 {
        p.set_fill_style(if rng.next() > 0.5 { dark } else { light });
        speck(p, &rng, w, h, || 1.4);
    }
    p.set_fill_style(css("#7d807f"));
    for i in 0..8 {
        let y = i as f64 * 32.;
        p.fill_rect(0., y, w, 1.);
        for j in 0..4 {
            p.fill_rect(j as f64 * 64. + if i % 2 == 1 { 32. } else { 0. }, y, 1., 32.);
        }
    }
}
fn small(p: &Pen, w: f64, h: f64) {
    let rng = random(202.);
    p.set_fill_style(css("#807b74"));
    p.fill_rect(0., 0., w, h);
    for i in 0..8 {
        for j in 0..8 {
            let v = js::round(218. + 28. * rng.next());
            p.set_fill_style(rgb(v, v - 2., v - 5.));
            p.fill_rect(i as f64 * 32. + 1., j as f64 * 32. + 1., 30., 30.);
        }
    }
}
/// Quarry tiles 0.24 m square between wide dark joints.
fn quarry(p: &Pen, w: f64, h: f64) {
    let rng = random(242.);
    p.set_fill_style(css("#5f5a54"));
    p.fill_rect(0., 0., w, h);
    for i in 0..4 {
        for j in 0..4 {
            let v = js::round(214. + 30. * rng.next());
            p.set_fill_style(rgb(v, v - 2., v - 5.));
            p.fill_rect(i as f64 * 64. + 1.5, j as f64 * 64. + 1.5, 61., 61.);
        }
    }
}
/// Clay pavers 0.3 by 0.1 m in running bond, long side along the platform.
fn pavers(p: &Pen, w: f64, h: f64) {
    let rng = random(222.);
    p.set_fill_style(css("#4d4b48"));
    p.fill_rect(0., 0., w, h);
    for i in 0..6 {
        for j in 0..3 {
            let v = js::round(208. + 34. * ((i * 5 + (j + 1) % 2 * 3) % 7) as f64 / 7. + 8. * rng.next());
            p.set_fill_style(rgb(v, v - 1., v - 4.));
            let shift = if i % 2 == 1 { 64. } else { 0. };
            p.fill_rect(i as f64 * w / 6. + 1.5, (j as f64 - 1.) * 128. + shift + 1.5, w / 6. - 3., 125.);
        }
    }
}
/// Octagons of 0.2 m around small set-in squares.
fn octagon(p: &Pen, w: f64, h: f64) {
    let rng = random(243.);
    let n = 4;
    let u = w / n as f64;
    let c = u * 0.29;
    p.set_fill_style(css("#7f7870"));
    p.fill_rect(0., 0., w, h);
    let outline = |points: &[(f64, f64)]| {
        p.begin_path();
        for (i, &(x, y)) in points.iter().enumerate() {
            if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
        }
        p.fill();
    };
    for i in 0..n {
        for j in 0..n {
            let (x, y, q) = (i as f64 * u + 1.5, j as f64 * u + 1.5, u - 3.);
            let v = js::round(214. + 24. * rng.next());
            p.set_fill_style(rgb(v, v - 3., v - 8.));
            outline(&[
                (x + c, y),
                (x + q - c, y),
                (x + q, y + c),
                (x + q, y + q - c),
                (x + q - c, y + q),
                (x + c, y + q),
                (x, y + q - c),
                (x, y + c),
            ]);
        }
    }
    p.set_fill_style(css("#bdb5aa"));
    let r = c - 2.5;
    for i in 0..=n {
        for j in 0..=n {
            let (x, y) = (i as f64 * u, j as f64 * u);
            outline(&[(x - r, y), (x, y - r), (x + r, y), (x, y + r)]);
        }
    }
}
/// Woven bars of brown and buff 0.1 m tiles, six by two.
fn steps(p: &Pen, w: f64, h: f64) {
    let rng = random(236.);
    let n = 16;
    let u = w / n as f64;
    p.set_fill_style(css("#4a423c"));
    p.fill_rect(0., 0., w, h);
    for i in 0..n {
        for j in 0..n {
            let across = (i / 4 + j / 4) % 2 == 0;
            let dark = if across { j / 2 } else { i / 2 } % 2 == 0;
            let v = js::round(if dark { 112. } else { 206. } + 18. * rng.next());
            p.set_fill_style(rgb(v + 5., v - 4., v - 14.));
            p.fill_rect(i as f64 * u + 0.7, j as f64 * u + 0.7, u - 1.4, u - 1.4);
        }
    }
}
/// Metal ceiling panels, 0.6 by 1.2 m.
fn panels(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#f6f5f1"));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(css("#a9a8a3"));
    for i in 0..4 {
        p.fill_rect(i as f64 * w / 4., 0., 2., h);
    }
    for i in 0..2 {
        p.fill_rect(0., i as f64 * h / 2., w, 2.);
    }
}
/// Diagonal bands that close around a pier.
fn hazard(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#d8a92c"));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(css("#23262a"));
    for i in -2..8 {
        let x = i as f64 * w / 4.;
        p.begin_path();
        p.move_to(x, h);
        p.line_to(x + w / 8., h);
        p.line_to(x + w / 8. + w / 4., 0.);
        p.line_to(x + w / 4., 0.);
        p.fill();
    }
}
/// Corrugated translucent sheet of the roof lights.
fn sheeting(p: &Pen, w: f64, h: f64) {
    let rng = random(777.);
    for i in 0..16 {
        let y = i as f64 * 16.;
        let v = js::round(238. + 14. * rng.next());
        let mut ramp = Gradient::linear(0., y, 0., y + 16.);
        ramp.add_color_stop(0., rgb(v, v, v - 9.));
        ramp.add_color_stop(0.62, rgb(v - 14., v - 15., v - 28.));
        ramp.add_color_stop(0.8, rgb(v - 64., v - 68., v - 82.));
        ramp.add_color_stop(1., rgb(v, v, v - 9.));
        p.set_fill_style(ramp);
        p.fill_rect(0., y, w, 16.);
    }
    p.set_fill_style(css("#8f8c80"));
    p.fill_rect(0., 0., 3., h);
}
