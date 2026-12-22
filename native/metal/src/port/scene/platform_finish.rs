//! src/scene/platform-finish.ts
use super::geometry::random;
use super::korean_signs::station_font;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::geom::v2;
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
    Panel,
    Steel,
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
}
#[derive(Clone, Copy, Default)]
struct Known {
    wall: Option<Wall>,
    posts: Option<Posts>,
    clad: Option<Clad>,
    radius: Option<f64>,
    guide: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Finish {
    pub wall: Wall,
    pub posts: Posts,
    pub clad: Clad,
    pub radius: f64,
    pub round: Option<bool>,
    pub guide: bool,
    pub wood: bool,
    pub cabinet: bool,
}

// Several rows may describe one station. Later ones add to it.
static KNOWN: LazyLock<HashMap<(&str, &str), Known>> = LazyLock::new(|| {
    let rows: Vec<Observation<'static>> =
        serde_json::from_str(include_str!("../../../../../src/seoul/platform-finish.json")).unwrap();
    let mut known = HashMap::<_, Known>::new();
    for row in rows {
        for id in row.ids {
            let k = known.entry((row.route, id)).or_default();
            k.wall = row.wall.or(k.wall);
            k.posts = row.posts.or(k.posts);
            k.clad = row.clad.or(k.clad);
            k.radius = row.radius.or(k.radius);
            k.guide = row.guide.or(k.guide);
        }
    }
    known
});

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
/// None for the Tokyo lines, which keep their own finishes.
pub fn platform_finish(route: &str, id: &str, side: f64) -> Option<Finish> {
    if !route.starts_with('K') {
        return None;
    }
    let second = second_phase(route, id);
    let number = line(route).unwrap_or(0);
    let metro = (1..=4).contains(&number);
    let known = KNOWN.get(&(if route == "K5M" { "K5" } else { route }, id)).copied().unwrap_or_default();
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
        guide: known.guide.unwrap_or(!second && !metro),
        wood: second,
        cabinet: second || metro,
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

struct Installed;
/// Install the maps on first use. Tokyo never draws them.
pub fn finish_materials(kit: &Surfaces) {
    // Another thread may be building the next station.
    kit.memo.peek(|| {
        let set = |name: &str, map: Texture, roughness: f64, metalness: f64| {
            kit.set(name, Material { map: Some(Arc::new(map)), roughness, metalness, ..Material::standard() });
        };
        set("paving", canvas_map(512., 512., paving).repeating(), 0.33, 0.);
        let joined = |name: &str, map: Texture| set(name, map, 0.31, 0.02);
        joined("wall-square", tiles(4, 4, 2.6, "#55534e", false));
        joined("wall-brick", tiles(4, 2, 3., "#5c5a55", true));
        joined("wall-upright", tiles(2, 4, 2.6, "#55534e", false));
        joined("wall-panel", tiles(2, 1, 1.6, "#6c6b69", false));
        joined("ceiling-panel", tiles(2, 1, 1.4, "#8c8a86", false));
        // A unit cylinder carries U around and V up. 0.1 × 0.2 m tiles on a
        // post about 1.06 m across and 2.9 m high.
        let mut post = tiles(4, 4, 5., "#4d4b47", false);
        post.repeat = v2(8.25, 3.5);
        let mut face = post.copy();
        face.repeat = v2(2., 3.5);
        joined("post-tile", post);
        joined("post-tile-flat", face);
        kit.sign("locker", &Arc::new(canvas_map(128., 416., locker)), 0.74);
        Installed
    });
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::BoxGeometry;
    use crate::model::{Draw, Model};
    use crate::oracle::{Value, check, model};

    #[test]
    fn same_as_web() {
        let number = |v: u32| Value::from(v as f64);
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
