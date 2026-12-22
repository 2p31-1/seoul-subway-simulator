//! src/scene/platform-finish.ts
use super::geometry::{Batch, HALF, P, random};
use super::korean_signs::station_font;
use super::stations::line2_finish::Tile;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::geom::{color, v2};
use crate::js;
use crate::material::{Mat, Material, Surfaces, mat};
use crate::texture::Texture;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Wall {
    Square,
    Brick,
    Upright,
    Panel,
}
impl Wall {
    pub fn material(self) -> Mat {
        match self {
            Wall::Square => mat("wall-square"),
            Wall::Brick => mat("wall-brick"),
            Wall::Upright => mat("wall-upright"),
            Wall::Panel => mat("wall-panel"),
        }
    }
    /// Length of one texture repeat in metres.
    pub fn pitch(self) -> f64 {
        match self {
            Wall::Square => 0.8,
            Wall::Brick => 0.4,
            Wall::Upright => 0.4,
            Wall::Panel => 1.2,
        }
    }
}
pub const PAVING: Mat = mat("paving");
/// The same stone on open platforms, walked on in the rain.
pub const OPEN_PAVING: Mat = mat("paving-open");
pub const ROOF_DECK: Mat = mat("roof-deck");
pub const PAVING_PITCH: f64 = 1.6;
pub const CEILING: Mat = mat("ceiling-panel");
pub const CEILING_PITCH: f64 = 1.2;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Posts {
    All,
    Stairs,
    None,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Clad {
    Tile,
    Brick,
    Panel,
    Steel,
}
/// Marking at the doors: red studs in the strip, or yellow pads without one.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Doors {
    Studs,
    Pads,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation<'a> {
    route: &'a str,
    #[serde(borrow)]
    ids: Vec<&'a str>,
    wall: Option<Wall>,
    posts: Option<Posts>,
    clad: Option<Clad>,
    radius: Option<f64>,
    guide: Option<bool>,
    doors: Option<Doors>,
    floor: Option<Tile>,
    inlay: Option<&'a str>,
    seats: Option<Vec<&'a str>>,
    #[serde(rename = "seatsBack")]
    seats_back: Option<Vec<&'a str>>,
    ledge: Option<&'a str>,
}
#[derive(Clone, Copy, Default)]
struct Known {
    wall: Option<Wall>,
    posts: Option<Posts>,
    clad: Option<Clad>,
    radius: Option<f64>,
    guide: Option<bool>,
    doors: Option<Doors>,
    floor: Option<Tile>,
    inlay: Option<u32>,
    seats: Option<&'static [u32]>,
    seats_back: Option<&'static [u32]>,
    ledge: Option<u32>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Finish {
    pub wall: Wall,
    pub posts: Posts,
    pub clad: Clad,
    pub radius: f64,
    pub round: Option<bool>,
    pub guide: bool,
    pub doors: Option<Doors>,
    pub wood: bool,
    pub cabinet: bool,
    /// Brightness of the ceiling panels.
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
}

// Several rows may describe one station. Later ones add to it.
static KNOWN: LazyLock<HashMap<(&str, &str), Known>> = LazyLock::new(|| {
    let rows: Vec<Observation<'static>> =
        serde_json::from_str(include_str!("../../../../../src/seoul/platform-finish.json")).unwrap();
    let mut known = HashMap::<_, Known>::new();
    let hex = |c: &str| u32::from_str_radix(&c[1..], 16).unwrap();
    // The table lives as long as the program, and so do its lists.
    let list = |colors: Vec<&str>| -> &'static [u32] { colors.into_iter().map(hex).collect::<Vec<_>>().leak() };
    for row in rows {
        let (seats, back) = (row.seats.map(list), row.seats_back.map(list));
        for id in row.ids {
            let k = known.entry((trunk(row.route), id)).or_default();
            k.wall = row.wall.or(k.wall);
            k.posts = row.posts.or(k.posts);
            k.clad = row.clad.or(k.clad);
            k.radius = row.radius.or(k.radius);
            k.guide = row.guide.or(k.guide);
            k.doors = row.doors.or(k.doors);
            k.floor = row.floor.or(k.floor);
            k.inlay = row.inlay.map(hex).or(k.inlay);
            k.seats = seats.or(k.seats);
            k.seats_back = back.or(k.seats_back);
            k.ledge = row.ledge.map(hex).or(k.ledge);
        }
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
/// Backless timber slab on two steel blocks, with a pair of low arm rests.
pub fn slab_bench(b: &Batch, d: f64, x: f64, f: f64, wood: u32) {
    b.box_(Mat::PAINT, d, x, f + 0.415, 0.46, 0.07, 1.8, wood);
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, d + o * 0.58, x, f + 0.19, 0.34, 0.38, 0.1, 0xa3a7a8);
        for q in [-0.13, 0.13] {
            b.box_(Mat::STEEL, d + o * 0.3, x + q, f + 0.49, 0.024, 0.09, 0.024, 0xb9bdbe);
        }
        b.box_(Mat::STEEL, d + o * 0.3, x, f + 0.54, 0.284, 0.024, 0.03, 0xb9bdbe);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.3, 3., 0., 0xffffff, -HALF);
}
/// None for the Tokyo lines, which keep their own finishes.
pub fn platform_finish(route: &str, id: &str, side: f64) -> Option<Finish> {
    if !route.starts_with('K') {
        return None;
    }
    let second = second_phase(route, id);
    let number = line(route).unwrap_or(0);
    let metro = (1..=4).contains(&number);
    let known = KNOWN.get(&(trunk(route), id)).copied().unwrap_or_default();
    Some(Finish {
        wall: known.wall.unwrap_or(if number == 2 {
            Wall::Brick
        } else if second || metro || route == "Ka" {
            Wall::Square
        } else {
            Wall::Panel
        }),
        // Side platforms only widen around columns where the stairs come down.
        posts: known.posts.unwrap_or(if side < 0. { Posts::Stairs } else { Posts::All }),
        clad: known.clad.unwrap_or(if second || matches!(number, 3 | 4) { Clad::Tile } else { Clad::Panel }),
        radius: known.radius.unwrap_or(if second { 0.53 } else if metro { 0.48 } else { 0.44 }),
        round: (second || route == "K3").then_some(true),
        guide: known.guide.unwrap_or(!second && !metro && !["Ki", "Kl", "Kn"].contains(&route)),
        doors: known.doors.or(if second {
            Some(Doors::Studs)
        } else {
            ["Ki", "Kl", "Km", "Kn"].contains(&route).then_some(Doors::Pads)
        }),
        wood: second,
        cabinet: second || metro,
        // Survey colours of lines 3 and 4 were read from lit ceilings. The lamps
        // of the scene shine down, so the panel would show about half of that.
        ceiling: if matches!(number, 3 | 4) { 1.8 } else { 1. },
        floor: known.floor,
        inlay: known.inlay,
        seats: known.seats,
        seats_back: known.seats_back,
        ledge: known.ledge,
    })
}

const TONE: [&str; 4] = ["#eeeeec", "#e6e6e4", "#ebebe9", "#e3e3e1"];
// 16 stones on 512 px. Polished granite and terrazzo keep a fine speckle.
fn paving(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#8f8d89"));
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
    for n in 0..5200 {
        c.set_fill_style(speckle[n % 3]);
        let (x, y) = (rng.next() * w, rng.next() * h);
        let (w, h) = (1.5 + rng.next() * 1.5, 1.5 + rng.next() * 1.5);
        c.fill_rect(x, y, w, h);
    }
}
/// U runs up the wall and V along the track.
fn tiles(rows: usize, columns: usize, joint: f64, color: &str, bond: bool) -> Texture {
    canvas_map(256., 256., |c, w, h| {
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
                c.fill_rect(i as f64 * u + joint / 2., j * v + shift + joint / 2., u - joint, v - joint);
            }
        }
    })
    .repeating()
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

struct Installed;
/// Install the maps on first use. Tokyo never draws them.
pub fn finish_materials(kit: &Surfaces) {
    // Another thread may be building the next station.
    kit.memo.peek(|| {
        let set = |name: &str, map: Texture, roughness: f64, metalness: f64| {
            kit.set(name, Material { map: Some(Arc::new(map)), roughness, metalness, ..Material::standard() });
        };
        // Trapezoidal ribs of a steel roof deck, 0.2 m apart. V runs along the track.
        let deck = canvas_map(64., 256., |c, w, _| {
            let ribs = [(0., 26., "#f3f3f1"), (26., 9., "#a9aaa9"), (35., 20., "#cfd0ce"), (55., 9., "#dfe0de")];
            for i in 0..4 {
                for (y, height, color) in ribs {
                    c.set_fill_style(css(color));
                    c.fill_rect(0., i as f64 * 64. + y, w, height);
                }
            }
        });
        set("roof-deck", deck.repeating(), 0.6, 0.1);
        let stone = Some(Arc::new(canvas_map(512., 512., paving).repeating()));
        kit.set("paving", Material { map: stone.clone(), roughness: 0.33, ..Material::standard() });
        // Open platforms are walked on in the rain. The same stone has lost its polish.
        kit.set("paving-open", Material { map: stone, color: color(0xd2d2d0), roughness: 0.74, ..Material::standard() });
        let joined = |name: &str, map: Texture| set(name, map, 0.31, 0.02);
        joined("wall-square", tiles(4, 4, 2.6, "#55534e", false));
        joined("wall-brick", tiles(4, 2, 3., "#5c5a55", true));
        joined("wall-upright", tiles(2, 4, 2.6, "#55534e", false));
        joined("wall-panel", tiles(2, 1, 1.6, "#6c6b69", false));
        set("ceiling-panel", tiles(2, 1, 1.4, "#8c8a86", false), 0.82, 0.02);
        // A unit cylinder carries U around and V up. 0.1 × 0.2 m tiles on a
        // post about 1.06 m across and 2.9 m high.
        let mut post = tiles(4, 4, 5., "#4d4b47", false);
        post.repeat = v2(8.25, 3.5);
        let mut face = post.copy();
        face.repeat = v2(2., 3.5);
        joined("post-tile", post);
        joined("post-tile-flat", face);
        // Bricks of 0.2 × 0.07 m in running bond around the City Hall columns.
        let mut brick = canvas_map(256., 256., |c, w, h| {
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
        brick.repeat = v2(8., 5.);
        set("post-brick", brick, 0.5, 0.02);
        kit.sign("locker", &Arc::new(canvas_map(128., 416., locker)), 0.74);
        let studs = Some(Arc::new(canvas_map(256., 256., studs).repeating()));
        kit.set("door-studs", Material { map: studs.clone(), bump_map: studs, bump_scale: 0.04, roughness: 0.55, ..Material::standard() });
        Installed
    });
}

/// Moulded plastic seats fixed to a ledge along the wall. Photographs of
/// Muakjae, Apgujeong, Sinsa, Yangjae and Ichon with the screen doors in place.
/// The wall is on the `s` side of `x`.
pub fn bucket_seats(b: &Batch, d: f64, x: f64, s: f64, f: f64, seats: &[u32], ledge: Option<u32>) {
    let pitch = 0.56;
    let count = seats.len() as f64;
    let length = count * pitch;
    let wall = x + s * 0.5;
    b.box_(Mat::BASE, d, wall - s * 0.25, f + 0.17, 0.5, 0.34, length + 0.16, ledge.unwrap_or(0xcfccc2));
    b.box_(Mat::RUBBER, d, wall - s * 0.25, f + 0.05, 0.51, 0.1, length + 0.17, 0x25282b);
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorFinish {
    pub head: u32,
    pub frame: u32,
    pub glass: u32,
}
const PALE: DoorFinish = DoorFinish { head: 0xf1f2f1, frame: 0xc6cac8, glass: 0x7da7a5 };
const DARK: DoorFinish = DoorFinish { head: 0xf1f2f1, frame: 0x4b4d50, glass: 0x8b9698 };
const GREY: DoorFinish = DoorFinish { head: 0x8d9397, frame: 0x9fb0ae, glass: 0x7da7a5 };
/// Full-height screens differ by installer. Lines 3 and 4 have black
/// frames, 5 and 7 pale ones, 6 and 8 a grey head with the names in white.
pub fn door_finish(route: &str, id: &str) -> Option<DoorFinish> {
    match line(route)? {
        3 | 4 => Some(DARK),
        5 | 7 => Some(PALE),
        6 | 8 => Some(if id.parse::<u32>().is_ok_and(|n| n < 810) { PALE } else { GREY }),
        2 => Some(DoorFinish { frame: 0x8e9295, glass: 0x8b9da0, ..PALE }),
        _ => None,
    }
}

/// Second-phase platforms lay red studs across each doorway. Dark arrows at
/// both ends point to the train and one in the middle points out of it.
/// Information screens hang over the doors, turned along the platform.
/// Lines opened since 2016 lay yellow studs in front of the doors only.
/// Sources in docs/seoul-underground-platforms.md. Sizes are read off the
/// doors.
#[allow(clippy::too_many_arguments)]
pub fn doorway_marks(b: &Batch, positions: &[f64], edge: f64, s: f64, f: f64, width: f64, y: f64, doors: Doors, screens: bool) {
    let pads = doors == Doors::Pads;
    let near = edge + s * if pads { 0.45 } else { 0.488 };
    let far = edge + s * if pads { 1.05 } else { 0.792 };
    let h = f + 0.018;
    let half = width / 2. + if pads { 0.2 } else { 0. };
    let (key, color, tile) = if pads { (Mat::BUMPS, 0xffffff, 0.3) } else { (mat("door-studs"), 0xb9626b, 0.304) };
    // Broad end on one edge of the studs, point towards the other.
    let arrow = |at: f64, base: f64, tip: f64| {
        let span = 0.13;
        let p = |v: f64, x: f64| b.coord(at + v, x, h + 0.003);
        b.quad(Mat::BASE, p(-span, base), p(-0.004, tip), p(0.004, tip), p(span, base), 0x3a383b, 1.);
    };
    for (i, &d) in positions.iter().enumerate() {
        b.sweep(key, d - half, d + half, &[P(near, h), P(far, h)], color, tile, 2.);
        for o in [-1., 1.] {
            arrow(d + o * (half - 0.14), far, far - s * 0.21);
        }
        arrow(d, near, near + s * 0.21);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::BoxGeometry;
    use crate::model::{Draw, Model};
    use crate::oracle::{Value, check, model};

    #[test]
    fn same_as_web() {
        let number = |v: u32| Value::from(v as f64);
        let colors = |list: Option<&[u32]>| {
            list.map_or(Value::Null, |l| Value::List(l.iter().map(|c| format!("#{c:06x}").as_str().into()).collect()))
        };
        let finish = |p: Option<Finish>| {
            p.map_or(Value::Null, |p| {
                Value::List(vec![
                    format!("{:?}", p.wall).to_lowercase().as_str().into(),
                    format!("{:?}", p.posts).to_lowercase().as_str().into(),
                    format!("{:?}", p.clad).to_lowercase().as_str().into(),
                    p.radius.into(),
                    p.round.map_or(Value::Null, Value::from),
                    p.guide.into(),
                    p.wood.into(),
                    p.cabinet.into(),
                    p.ceiling.into(),
                    p.floor.map_or(Value::Null, |f| format!("{f:?}").to_lowercase().as_str().into()),
                    p.inlay.map_or(Value::Null, |c| format!("#{c:06x}").as_str().into()),
                    colors(p.seats),
                    colors(p.seats_back),
                    p.ledge.map_or(Value::Null, |c| format!("#{c:06x}").as_str().into()),
                    p.doors.map_or(Value::Null, |d| format!("{d:?}").to_lowercase().as_str().into()),
                ])
            })
        };
        check("scene/platform-finish", |case, input| {
            if case == "materials" {
                let kit = Surfaces::open();
                finish_materials(&kit);
                let shape = Arc::new(BoxGeometry(&[]));
                let mut all = Model::default();
                for name in input.list() {
                    all.draws.push(Draw::new(shape.clone(), mat(name.text())));
                }
                let pitch = [PAVING_PITCH, Wall::Square.pitch(), Wall::Brick.pitch(), Wall::Upright.pitch(), Wall::Panel.pitch(), CEILING_PITCH];
                return Value::List(vec![model(&all, &kit), Value::List(pitch.map(Value::from).to_vec())]);
            }
            let row = |key: &Value| {
                let (route, id) = (key.list()[0].text(), key.list()[1].text());
                Value::List(vec![
                    second_phase(route, id).into(),
                    finish(platform_finish(route, id, -1.)),
                    finish(platform_finish(route, id, 1.)),
                    door_finish(route, id).map_or(Value::Null, |d| Value::List([d.head, d.frame, d.glass].map(number).to_vec())),
                ])
            };
            Value::List(input.list().iter().map(row).collect())
        });
    }
}
