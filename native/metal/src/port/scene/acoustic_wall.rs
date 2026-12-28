//! Noise barriers of the Korean railway, built bay by bay: H posts on base
//! plates, framed absorbing sheets, clear panes with a slim bar in the middle,
//! a head that bends in over the track, and the concrete below them with its
//! formwork joints and rain marks.
//!
//! Heights are above the rail. They are read from the vanishing point of each
//! photograph with the eye taken 1.6 m above the platform, so they are good to
//! some 0.3 m. Bay lengths are read the same way.
use super::geometry::{Batch, P3, ProfilePoint, Random, Sweep, random, tint};
use super::open_concrete::cement;
use super::props::placing::two_forms;
use super::verge::acoustic_panel;
use super::wall_wear::{Bays, PLINTH};
use crate::canvas::{canvas_map, hex};
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::seoul::noise::{ACRYLIC, Face, SECTIONS, Section};
use crate::texture::Texture;
use std::borrow::Cow;
use std::sync::{Arc, LazyLock};

const SLOTS: Mat = mat("acoustic-slots");
const FOLDS: Mat = mat("acoustic-folds");
const ASHLAR: Mat = mat("acoustic-ashlar");
const DUSTY: Mat = mat("acoustic-dusty");

/// Bound for the additional change in linear brightness on opaque sheets.
/// The cast relief, slots and folds have their own keys. The absorber also
/// carries the mural, and paint and plain concrete serve many other surfaces.
#[cfg(test)]
pub(crate) fn wear_amount(key: Mat) -> f64 {
    match key {
        ASHLAR | SLOTS | FOLDS => 0.04,
        _ => 0.,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Perforated aluminium in level folds.
    Louver,
    /// Pressed sheet with a row of upright slots.
    Slots,
    /// Sheet with narrow upright folds.
    Upright,
    /// Clear panes in a slim frame.
    Clear,
    /// Milky panes, not seen through.
    Milky,
    /// Concrete cast against boards.
    Cast,
    /// Concrete with the print of upright cut stones.
    Ashlar,
}
use Kind::*;
/// Top, colour and kind.
pub type Band = (f64, u32, Kind);
#[derive(Clone, Debug)]
pub struct Look {
    /// Foot of the lowest band.
    pub foot: f64,
    pub bands: Cow<'static, [Band]>,
    pub post: u32,
    pub bay: f64,
    /// Height where the head starts to bend in, and how far it reaches.
    pub lean: Option<(f64, f64)>,
    /// Colour that every few of the slotted sheets have instead.
    pub accent: Option<u32>,
    /// Panes grey with brake dust, as in the cab films, instead of clear ones.
    pub dusty: bool,
}
/// Where a wall runs. An end is stepped down unless another wall, a platform
/// or a tunnel takes over from it.
#[derive(Clone, Copy, Debug)]
pub struct Reach {
    pub first: f64,
    pub last: f64,
    pub step: [bool; 2],
}

/// Unjeong, towards Yadang: milky panes over two rows of slotted sheet on a
/// retaining wall printed with cut stone (3040, 34088).
pub static UNJEONG: Look = Look {
    foot: -0.9,
    bands: Cow::Borrowed(&[
        (2.1, 0xd9d7cc, Ashlar),
        (2.68, 0xc6cbcd, Slots),
        (3.26, 0xc6cbcd, Slots),
        (3.7, 0xd3dcdb, Clear),
        (4.6, 0xd3dcdb, Clear),
        (5.1, 0xc2c8ca, Slots),
    ]),
    post: 0x9db7d3,
    bay: 4.,
    lean: Some((4.6, 0.32)),
    accent: None,
    dusty: false,
};
/// Sangbong, outside the Gyeongchun tracks: blue and green under clear panes
/// with a green head, on plain concrete (28877, 41778). The paint has faded:
/// the hues are measured in 28877.
pub static SANGBONG: Look = Look {
    foot: -1.4,
    bands: Cow::Borrowed(&[(2.2, 0xe2e3da, Cast), (2.95, 0x4c95ae, Louver), (3.75, 0x739561, Louver), (4.55, 0xc7d2d4, Clear), (5.05, 0xa0bb8b, Louver)]),
    post: 0x9da7a6,
    bay: 3.,
    lean: Some((4.55, 0.42)),
    accent: None,
    dusty: false,
};
/// East of Singil, outside the main line: low, with a clear strip between two
/// greens (41125).
pub static SINGIL: Look = Look {
    foot: -1.2,
    bands: Cow::Borrowed(&[(0.32, 0xe2e1d8, Cast), (1., 0x38b487, Louver), (1.52, 0xb9c6c4, Clear), (1.82, 0x80c278, Louver)]),
    post: 0xc3c9c7,
    bay: 2.,
    lean: None,
    accent: None,
    dusty: false,
};
/// North of Sungkyunkwan University, outside the road to Seoul: four rows of sheets
/// with grey ones among them (2535). The lamps of the station colour the photograph,
/// so the paint is an estimate.
static SUNGKYUNKWAN: Look = Look {
    // The slope of the bank lies 2.3 m below the rail there.
    foot: -3.,
    bands: Cow::Borrowed(&[
        (0., 0xb9b6ac, Cast),
        (1.1, 0xd8d2c0, Slots),
        (2.2, 0xd8d2c0, Slots),
        (3.3, 0xd8d2c0, Slots),
        (4.4, 0xd8d2c0, Slots),
    ]),
    post: 0xa9a59a,
    bay: 4.,
    lean: None,
    accent: Some(0x9aa3ae),
    dusty: false,
};
/// Namyeong, beyond the four tracks that pass it: pale blue folds under a dark cap, on
/// concrete (19243).
static NAMYEONG: Look = Look {
    foot: -0.2,
    bands: Cow::Borrowed(&[(1.35, 0xb9b8bd, Cast), (4.55, 0xb4c4d2, Louver), (4.9, 0x77757d, Louver)]),
    post: 0x8794a0,
    bay: 2.5,
    lean: None,
    accent: None,
    dusty: false,
};
/// East of Singil, outside the main line: dark ribs under a pale coping, and the grey
/// screen that stands over the first of them (47535).
static SINGIL_TIERS: Look = Look {
    foot: -0.4,
    bands: Cow::Borrowed(&[(2.05, 0x4d4a48, Upright), (2.2, 0xb3b1aa, Louver), (4.35, 0xa4a8ab, Upright)]),
    post: 0x5f666c,
    bay: 2.,
    lean: None,
    accent: None,
    dusty: false,
};
static SINGIL_RIBS: Look = Look {
    foot: -0.4,
    bands: Cow::Borrowed(&[(2.05, 0x4d4a48, Upright), (2.2, 0xb3b1aa, Louver)]),
    post: 0x4a4a4b,
    bay: 2.,
    lean: None,
    accent: None,
    dusty: false,
};
/// Onyangoncheon, at both ends: blue folds below and above a clear band, between dark
/// posts on a low kerb (26868, 26869). The heights are those that the tables have there.
static ONYANG: Look = Look {
    foot: -1.2,
    bands: Cow::Borrowed(&[(0.28, 0xb5b1a6, Cast), (1.44, 0x7f9fc0, Louver), (2.49, 0xbec4c4, Clear), (3.19, 0x5f86b0, Louver)]),
    post: 0x5c636b,
    bay: 3.,
    lean: None,
    accent: None,
    dusty: false,
};
/// Beside the station house of Wollong (25042).
static WOLLONG: Look = Look {
    foot: 0.15,
    bands: Cow::Borrowed(&[(1.2, 0x9fd0b8, Slots), (1.95, 0xb9c3c4, Clear)]),
    post: 0x8a8f8e,
    bay: 4.,
    lean: None,
    accent: Some(0xb9d397),
    dusty: false,
};
/// West of Onsu: slotted sheets on rough stones (25650). The print has cut stones instead.
static ONSU: Look = Look {
    foot: 0.,
    bands: Cow::Borrowed(&[
        (1.5, 0x9a958b, Ashlar),
        (2.05, 0xc3bcb1, Slots),
        (2.6, 0xc3bcb1, Slots),
        (3.2, 0xc3bcb1, Slots),
        (3.55, 0xc3bcb1, Slots),
    ]),
    post: 0x9aa0a3,
    bay: 3.,
    lean: Some((3.2, 0.2)),
    accent: None,
    dusty: false,
};
/// Between Jungnang and Sangbong, beyond the tracks: a picture of hills in louvred sheets of one
/// colour each (xd6NO3G6Lh8 2982-2997 s). `mural` has their paint. Heights and bays are estimates.
static MURAL: Look = Look {
    foot: 0.28,
    bands: Cow::Borrowed(&[
        (1.04, MINT, Louver),
        (1.8, MINT, Louver),
        (2.56, MINT, Louver),
        (3.32, MINT, Louver),
        (4.08, MINT, Louver),
        (4.84, MINT, Louver),
        (5.6, MINT, Louver),
    ]),
    post: 0x8d9a9c,
    bay: 2.,
    lean: None,
    accent: None,
    dusty: false,
};
const MINT: u32 = 0xa9cdc6;
/// Paint of the sheet in bay `n` and row `k` of that picture: green hills with a sandy ridge and a
/// few red sheets under a pale sky, and a dark blue field now and then. The film shows the colours
/// and that they come in blocks. Which sheet has which is made up.
fn mural(n: f64, k: usize) -> u32 {
    const GREENS: [u32; 3] = [0x8fae6c, 0xa9bd7c, 0x7fa58a];
    let ridge = 3. + 1.9 * js::sin(n * 0.21) + 0.9 * js::sin(n * 0.57 + 1.);
    let (row, place) = (k as f64, n as usize + 2 * k);
    match row {
        _ if n % 26. >= 22. => 0x4a6a8f,
        row if row < ridge - 1.4 => GREENS[place % 3],
        row if row < ridge => if place % 7 == 0 { 0xc56a52 } else { 0xcfc39a },
        _ => if place % 2 == 0 { 0x9cc3cf } else { MINT },
    }
}
/// The barrier of a style of the run tables, where it has been surveyed.
pub fn look_of(style: &str) -> Option<&'static Look> {
    match style {
        "rainbow" => Some(&SANGBONG),
        "greenPane" => Some(&SINGIL),
        "patchTall" => Some(&SUNGKYUNKWAN),
        "louvreCap" => Some(&NAMYEONG),
        "blueFold" => Some(&ONYANG),
        "twoTier" => Some(&SINGIL_TIERS),
        "darkRib" => Some(&SINGIL_RIBS),
        _ => None,
    }
}
/// The other barriers of the tables that are made of sheets and panes, with
/// the heights, paint and bays noted there. Fences, creepers, cast walls and
/// the parapets of the EverLine keep their own drawing.
pub fn sheets_of(style: &str) -> Option<&'static Look> {
    if style == "mintSlots" {
        return Some(&WOLLONG);
    }
    if style == "stoneSlots" {
        return Some(&ONSU);
    }
    if style == "mosaic" && !WEB_LOOK {
        return Some(&MURAL);
    }
    static LOOKS: LazyLock<Vec<(&'static str, Look)>> =
        LazyLock::new(|| SECTIONS.iter().filter_map(|(name, section)| Some((*name, sheets(name, section)?))).collect());
    LOOKS.iter().find(|p| p.0 == style).map(|p| &p.1)
}
/// The paint of the tables was set against a darker sheet. In the daylight of
/// the cab films the walls are chalky, and their posts hardly stand out.
fn faded(color: u32, by: f64, towards: f64) -> u32 {
    let [r, g, b] = [16, 8, 0].map(|n| f64::from(color >> n & 255));
    let grey = (0.3 * r + 0.59 * g + 0.11 * b) * 0.6 + towards * 0.4;
    [r, g, b].into_iter().fold(0, |v, c| v << 8 | js::round(c + (grey - c) * by) as u32)
}
/// The posts are zinc grey and lighter than the sheets (xd6NO3G6Lh8 at 44:33
/// and 51:21); only a trace of the noted paint is left.
fn galvanized(color: u32) -> u32 {
    let zinc = 0xc9cdc8u32;
    [16, 8, 0].into_iter().fold(0, |v, n| {
        let [a, b] = [zinc, color].map(|c| f64::from(c >> n & 255));
        v | (js::round(a + (b - a) * 0.18) as u32) << n
    })
}
fn sheets(name: &str, s: &Section) -> Option<Look> {
    // These carry cables, hoops or rails of their own.
    if s.parapet.is_some() || s.top - s.foot < 1.1 || matches!(name, "bronze" | "bronzeGlass" | "cutting" | "hanyang" | "lattice" | "greenShed" | "stoneRib") {
        return None;
    }
    let mut bands = vec![];
    let mut low = s.foot;
    for (i, &(top, color, face)) in s.panels.iter().enumerate() {
        let kind = match face {
            Face::Flat => Louver,
            Face::Vertical => Upright,
            Face::Glass => Clear,
            Face::Pane => Milky,
            Face::Slab if i == 0 => Cast,
            _ => return None,
        };
        if top - low < 0.2 {
            return None;
        }
        bands.push((top, if matches!(kind, Louver | Upright) { faded(color, 0.38, 178.) } else { color }, kind));
        low = top;
    }
    if bands.iter().all(|p| p.2 == Cast) {
        return None;
    }
    Some(Look { foot: s.foot, bands: bands.into(), post: galvanized(s.post), bay: s.pitch, lean: (s.bend > 0.).then_some((s.knee, s.bend)), accent: None, dusty: true })
}

/// Upright slots, one row to the tile. The tile runs up the wall along x.
fn slots(b: &Batch) -> Mat {
    if !b.kit.has(SLOTS) {
        let map = canvas_map(256., 256., |c, w, h| {
            c.set_fill_style(hex(0xffffff));
            c.fill_rect(0., 0., w, h);
            for i in js::range(0., 4.) {
                let y = (i + 0.24) * h / 4.;
                c.set_fill_style(hex(0x969b9d));
                c.fill_rect(w * 0.09, y, w * 0.82, h * 0.125);
                // The far lip of the pressed slot catches the light.
                c.set_fill_style(hex(0xc0c3c4));
                c.fill_rect(w * 0.09, y + h * 0.1, w * 0.82, h * 0.03);
            }
            // Frame of the sheet at its head and foot.
            c.set_fill_style(hex(0xb4b8b9));
            c.fill_rect(0., 0., w * 0.025, h);
            c.fill_rect(w * 0.975, 0., w * 0.025, h);
        });
        let map = Texture { anisotropy: 8., ..map.repeating() };
        b.kit.set("acoustic-slots", Material { map: Some(Arc::new(map)), roughness: 0.6, metalness: 0.2, ..Material::standard() });
    }
    SLOTS
}
/// Upright folds 0.2 m apart, eight to the tile, which runs up the wall along x.
fn folds(b: &Batch) -> Mat {
    if !b.kit.has(FOLDS) {
        let map = canvas_map(128., 512., |c, w, h| {
            for y in js::range(0., h) {
                let t = (y * 8. / h) % 1.;
                // Broad face, the fold turned from the light and its bright lip.
                let grey = match t {
                    t if t < 0.66 => 238. + 10. * js::sin(t * js::PI / 0.66),
                    t if t < 0.76 => 216.,
                    t if t < 0.9 => 200.,
                    _ => 252.,
                } as u32;
                c.set_fill_style(hex(grey << 16 | grey << 8 | grey));
                c.fill_rect(0., y, w, 1.);
            }
        });
        let map = Texture { anisotropy: 8., ..map.repeating() };
        b.kit.set("acoustic-folds", Material { map: Some(Arc::new(map)), roughness: 0.68, metalness: 0.12, ..Material::standard() });
    }
    FOLDS
}
/// Upright stones of uneven height in staggered columns, sooty in the joints.
fn ashlar(b: &Batch) -> Mat {
    if !b.kit.has(ASHLAR) {
        let map = canvas_map(512., 512., |c, w, h| {
            c.set_fill_style(hex(0x6b6a65));
            c.fill_rect(0., 0., w, h);
            let rng = random(3040.);
            let columns = 14.;
            let wide = h / columns;
            for i in js::range(0., columns) {
                // Columns close on themselves, so that the print tiles.
                let start = rng.next() * w;
                let mut x = 0.;
                while x < w - 1. {
                    let mut long = 34. + js::floor(rng.next() * 3.) * 17.;
                    if w - x - long < 34. {
                        long = w - x;
                    }
                    let grey = 194. + rng.next() * 56.;
                    let tone = (grey as u32) << 16 | (grey as u32) << 8 | (grey - 8.) as u32;
                    c.set_fill_style(hex(tone));
                    for u in [start + x, start + x - w] {
                        c.fill_rect(u + 1.5, i * wide + 1.5, long - 3., wide - 3.);
                    }
                    // Broken face: a few darker chips.
                    c.set_fill_style(hex(0xa3a19a));
                    for _ in 0..3 {
                        let (p, q) = (rng.next() * (long - 10.), rng.next() * (wide - 9.));
                        for u in [start + x, start + x - w] {
                            c.fill_rect(u + 3. + p, i * wide + 3. + q, 4. + rng.next() * 3., 2.);
                        }
                    }
                    x += long;
                }
            }
        });
        let map = Texture { anisotropy: 8., ..map.repeating() };
        b.kit.set("acoustic-ashlar", Material { map: Some(Arc::new(map)), roughness: 0.96, ..Material::standard() });
    }
    ASHLAR
}

/// The same numbers for a bay from either direction and for every service.
fn bay_random(b: &Batch, d: f64, x: f64) -> Random {
    let p = b.coord(d, x, 0.);
    random(js::imul(js::round(p.x) as i32, 7919) as f64 + js::imul(js::round(p.z) as i32, 6101) as f64)
}
fn mix(color: u32, k: f64) -> u32 {
    [16, 8, 0].into_iter().fold(0, |v, n| v | (js::min(255., js::round(f64::from(color >> n & 255) * k)) as u32) << n)
}

/// Height of bay `i` of `n`: the last two of a free end come down to three and two quarters.
fn stepped(i: f64, n: f64, step: [bool; 2], [sill, top]: [f64; 2]) -> f64 {
    if n < 7. || i < 0. || i >= n {
        return if i < 0. || i >= n { sill } else { top };
    }
    let near = js::min(if step[0] { i } else { n }, if step[1] { n - 1. - i } else { n });
    if near < 2. { sill + (top - sill) * (near + 2.) / 4. } else { top }
}
/// The number of bays of a reach and the length of one.
fn bays_in(look: &Look, reach: &Reach) -> (f64, f64) {
    let n = js::max(1., js::round((reach.last - reach.first) / look.bay));
    (n, (reach.last - reach.first) / n)
}
/// The rows of whole bays that start within `[a, z)` and have no opening in them, and where a
/// row stops at one. A bay is drawn in one piece, also past `z`.
pub(super) fn whole_bays(look: &Look, reach: &Reach, [a, z]: [f64; 2], open: &dyn Fn(f64) -> bool) -> Vec<([f64; 2], Option<f64>)> {
    let (n, bay) = bays_in(look, reach);
    let first = |i: f64| reach.first + i * bay;
    let steps = js::ceil(bay);
    let opens = |i: f64| i < n && js::through(0., steps, 1.).any(|k| open(first(i) + bay * k / steps));
    let own = |i: f64| first(i) >= a && first(i) < z;
    let near = js::range(js::max(0., js::floor((a - reach.first) / bay) - 1.), js::min(n, js::ceil((z - reach.first) / bay) + 1.));
    let shut: Vec<f64> = near.filter(|i| own(*i) && opens(*i)).collect();
    let last = js::floor((z - reach.first) / bay) + 1.;
    if shut.is_empty() && ![last - 1., last].into_iter().any(opens) {
        return vec![([a, z], None)];
    }
    let mut out: Vec<([f64; 2], Option<f64>)> = vec![];
    for i in js::range(js::max(0., js::floor((a - reach.first) / bay) - 1.), js::min(n, last + 1.)) {
        if !own(i) || shut.contains(&i) {
            continue;
        }
        let stop = opens(i + 1.).then(|| first(i) + bay);
        match out.last_mut() {
            Some((row, None)) => *row = [row[0], first(i) + bay / 2.],
            _ => out.push(([first(i), first(i) + bay / 2.], None)),
        }
        if let Some(row) = out.last_mut() {
            row.1 = stop;
        }
    }
    out
}
/// The post at the far end of the last bay before an opening.
pub(super) fn end_post(b: &Batch, look: &Look, reach: &Reach, d: f64, s: f64, axis: &dyn Fn(f64) -> f64, lift: &dyn Fn(f64) -> f64) {
    let (n, bay) = bays_in(look, reach);
    let top = look.bands[look.bands.len() - 1].0;
    let sill = look.bands.iter().take_while(|p| matches!(p.2, Cast | Ashlar)).last().map_or(look.foot, |p| p.0);
    let cap = stepped(js::round((d - reach.first) / bay) - 1., n, reach.step, [sill, top]);
    two_forms(b, [d - 0.1, d], |b, plain| post(b, look, d, s, axis(d), lift(d), sill, cap, plain));
}

/// Draws the bays of a reach that start within `[a, z)`. The track lies
/// on the `-s` side of `axis`; `lift` raises the wall above the rail. From far off it is plain.
pub fn acoustic_wall(b: &Batch, look: &Look, reach: Reach, ends: [f64; 2], s: f64, axis: &dyn Fn(f64) -> f64, lift: &dyn Fn(f64) -> f64) {
    two_forms(b, ends, |b, plain| bays_of(b, look, reach, ends, s, axis, lift, plain));
}
/// The same in full, or `plain` for far off: flat sheets as bright as the folded ones on
/// average, and nothing that is thinner than a hand.
#[allow(clippy::too_many_arguments)]
pub(super) fn bays_of(
    b: &Batch,
    look: &Look,
    Reach { first, last, step }: Reach,
    [a, z]: [f64; 2],
    s: f64,
    axis: &dyn Fn(f64) -> f64,
    lift: &dyn Fn(f64) -> f64,
    plain: bool,
) {
    if last - first < 0.5 {
        return;
    }
    let n = js::max(1., js::round((last - first) / look.bay));
    let bay = (last - first) / n;
    let top = look.bands[look.bands.len() - 1].0;
    // Marks and tones stay in their place whichever way the train runs.
    let bays = Bays::new(&b.course, [first, last], n, s);
    let along = |d: f64| if WEB_LOOK { d - first } else { bays.along(d) };
    let inward = |h: f64| match look.lean {
        Some((from, by)) if h > from => -s * by * (h - from) / (top - from),
        _ => 0.,
    };
    // Posts stand on the concrete.
    let solid = |kind: Kind| matches!(kind, Cast | Ashlar);
    let sill = look.bands.iter().take_while(|p| solid(p.2)).last().map_or(look.foot, |p| p.0);
    let height = |d: f64, _: f64, y: f64| y + lift(d);
    // The last two bays of a free end come down to three and two quarters.
    let limit = |i: f64| stepped(i, n, step, [sill, top]);
    for i in js::range(js::max(0., js::floor((a - first) / bay) - 1.), n) {
        let from = first + i * bay;
        if from < a || from >= z {
            continue;
        }
        let to = from + bay;
        let mid = (from + to) / 2.;
        let rng = if WEB_LOOK { bay_random(b, mid, axis(mid)) } else { bays.random(bays.number(i)) };
        let lay = |key: Mat, line: &[ProfilePoint], color: u32, tile: f64, lum: Option<&dyn Fn(f64, f64, f64) -> f64>| {
            let uv_origin = if b.back() { last } else { first };
            let o = Sweep { shift: Some(axis), height: Some(&height), uv_origin, back: b.back(), lum, ..Sweep::default() };
            let step = match (lum.is_some(), plain) {
                (true, false) => 0.5,
                (true, true) => 1.,
                (false, false) => 2.,
                // One piece. A bay's own length can come out a hair longer than itself.
                (false, true) => bay * 2.,
            };
            b.sweep_with(key, from, to, line, color, tile, step, o);
        };
        // The marks closest together, which steps of a metre would miss.
        let fine = if plain { 0. } else { 1. };
        let mut low = look.foot;
        let cap = limit(i);
        for (k, &(high, color, kind)) in look.bands.iter().enumerate() {
            // A strip too thin to frame is left off the lowered bays.
            if cap - low < 0.12 {
                break;
            }
            let high = js::min(high, cap);
            // The frame of a pane covers the edge of the sheet below it.
            let glazed = high < cap - 0.12 && look.bands.get(k + 1).is_some_and(|p| matches!(p.2, Clear | Milky));
            let (x0, x1) = (inward(low), inward(high));
            let tall = high - low;
            match kind {
                Cast | Ashlar => {
                    // Rain runs down from the coping, damp climbs from the foot.
                    let stain = |d: f64, _: f64, y: f64| {
                        let y = y - lift(d);
                        let u = along(d);
                        let run = js::max(0., js::sin(u * 1.9) * js::sin(u * 0.73 + 1.) + 0.35 * fine * js::sin(u * 5.3));
                        1. - 0.22 * run * js::exp(-(high - y) * 0.8) - 0.1 * js::exp(-(high - y) * 7.) - 0.18 * js::exp(-js::max(0., y + 0.4) * 1.5)
                    };
                    let face: Vec<_> =
                        levels([low, high], 0.4, plain).into_iter().map(|y| P3(-s * 0.15, y, 1.)).chain([P3(s * 0.15, high, 1.05), P3(s * 0.15, low, 0.7)]).collect();
                    let key = if kind == Cast { cement(b) } else { ashlar(b) };
                    let color = if WEB_LOOK { color } else { mix(color, bays.tone(bays.number(i), PLINTH.tone)) };
                    lay(key, &face, color, if kind == Cast { 2.6 } else { 2.5 }, Some(&stain));
                    if kind == Cast && tall > 1. && !plain {
                        // Board joints with the cone holes of the form ties.
                        let line = -s * 0.153;
                        let strip = |d: f64, y: f64, h: f64, l: f64, k: f64| {
                            let p = |o: f64, v: f64| b.coord(d + o * l / 2., axis(d + o * l / 2.) + line, y + v * h / 2. + lift(d));
                            b.quad(key, p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.), mix(color, k), 1.);
                        };
                        strip(if b.back() { to } else { from }, (low + high) / 2., tall, 0.018, 0.62);
                        if high - 1.2 > low + 0.02 {
                            strip(mid, high - 1.2, 0.014, bay, 0.74);
                        }
                        for h in [0.35, 0.95, 1.55] {
                            for t in [0.2, 0.5, 0.8] {
                                if high - h > low + 0.2 {
                                    strip(from + bay * t, high - h, 0.045, 0.045, 0.5);
                                }
                            }
                        }
                    }
                }
                Louver => {
                    // Sheets half a metre high. Dust washes down from each seam and
                    // gathers at the foot.
                    let color = if std::ptr::eq(look, &MURAL) { mural(bays.number(i), k) } else { color };
                    let shade = mix(color, 0.95 + rng.next() * 0.07);
                    let sheets = js::max(1., js::round(tall / 0.45));
                    let wash = |d: f64, _: f64, y: f64| {
                        let y = y - lift(d);
                        let u = along(d);
                        let run = js::max(0., 0.4 + js::sin(u * 2.3 + high) * js::sin(u * 0.9) + 0.4 * fine * js::sin(u * 7.1 + low));
                        let seam = (high - y) * sheets / tall;
                        1. - 0.13 * run * js::exp(-(seam - js::floor(seam)) * 1.6) - 0.16 * js::exp(-(y - low) * 5.)
                    };
                    let rows = js::max(2., js::round(tall / 0.125));
                    let flat = js::range(0., sheets).flat_map(|j| {
                        // A dark seam under every sheet, as broad as its rail and its shade.
                        [(j + 0.04) / sheets, (j + 0.96) / sheets].map(|t| P3(x0 + (x1 - x0) * t, low + tall * t, FLAT))
                    });
                    let folded = js::range(0., rows)
                        .flat_map(|j| {
                            let at = |t: f64| (x0 + (x1 - x0) * t, low + tall * t);
                            let ((u, y), (v, w)) = (at(j / rows), at((j + 0.72) / rows));
                            [P3(u, y, 0.74), P3(v - s * 0.012, w, 1.)]
                        })
                        .chain([P3(x1, high, 0.88)]);
                    let line: Vec<_> = if plain { [P3(x0, low, FLAT)].into_iter().chain(flat).chain([P3(x1, high, FLAT)]).collect() } else { folded.collect() };
                    lay(acoustic_panel(b), &line, shade, 2.3, Some(&wash));
                    for j in js::range(1., if plain { 0. } else { sheets }) {
                        let t = j / sheets;
                        rail(&lay, x0 + (x1 - x0) * t, low + tall * t, 0.007, mix(color, 0.62));
                    }
                    if !glazed {
                        rail(&lay, x1, high, 0.028, mix(color, 0.8));
                    }
                }
                Slots => {
                    let shade = mix(look.accent.filter(|_| rng.next() < 0.35).unwrap_or(color), 0.95 + rng.next() * 0.08);
                    lay(slots(b), &[P3(x0, low, 0.92), P3(x1, high, 1.)], shade, tall / js::max(1., js::round(tall / 0.58)), None);
                    if !glazed {
                        rail(&lay, x1, high, 0.022, mix(color, 0.86));
                    }
                }
                Upright => {
                    let shade = mix(color, 0.96 + rng.next() * 0.06);
                    let wash = |d: f64, _: f64, y: f64| {
                        let u = along(d);
                        let run = js::max(0., js::sin(u * 2.1 + high) * js::sin(u * 0.83) + 0.4 * fine * js::sin(u * 6.3 + low));
                        1. - 0.13 * run * js::exp(-(high - y + lift(d)) * 1.1) - 0.17 * js::exp(-(y - lift(d) - low) * 4.)
                    };
                    let line: Vec<_> = levels([low, high], 0.45, plain).into_iter().map(|y| P3(x0 + (x1 - x0) * (y - low) / tall, y, 1.)).collect();
                    lay(folds(b), &line, shade, 1.6, Some(&wash));
                    if k > 0 && !plain {
                        rail(&lay, x0, low, 0.012, mix(color, 0.7));
                    }
                    if !glazed {
                        rail(&lay, x1, high, 0.03, mix(color, 0.82));
                    }
                }
                Milky => {
                    lay(Mat::PAINT, &[P3(x0, low, 0.9 + rng.next() * 0.05), P3(x1, high, 1.)], color, 2.6, None);
                    rail(&lay, x0, low, 0.034, look.post);
                    if !glazed {
                        rail(&lay, x1, high, 0.03, look.post);
                    }
                }
                Clear => {
                    if !b.kit.has(ACRYLIC) {
                        let clear = Material { opacity: 0.37, transparent: true, roughness: 0.19, metalness: 0.21, depth_write: false, ..Material::standard() };
                        b.kit.set("acrylic", clear);
                    }
                    if look.dusty && !b.kit.has(DUSTY) {
                        let dust = Material { opacity: 0.56, transparent: true, roughness: 0.62, metalness: 0., depth_write: false, ..Material::standard() };
                        b.kit.set("acoustic-dusty", dust);
                    }
                    lay(if look.dusty { DUSTY } else { ACRYLIC }, &[P3(x0, low, 0.86 + rng.next() * 0.08), P3(x1, high, 1.)], color, 2.6, None);
                    rail(&lay, x0, low, 0.034, look.post);
                    if !glazed {
                        rail(&lay, x1, high, 0.03, look.post);
                    }
                    if !plain {
                        let p = |h: f64| b.coord(mid, axis(mid) + inward(h) - s * 0.012, h + lift(mid));
                        b.rod(Mat::STEEL, p(low), p(high), 0.017, look.post, 0.);
                    }
                }
            }
            low = high;
        }
        post(b, look, from, s, axis(from), lift(from), sill, js::max(cap, limit(i - 1.)), plain);
        if i == n - 1. {
            post(b, look, to, s, axis(to), lift(to), sill, cap, plain);
        }
        // Close the hollow of the concrete where it stops.
        if sill > look.foot {
            for (end, at) in [(from, i == 0.), (to, i == n - 1.)] {
                if at {
                    b.box_(Mat::CEMENT, end, axis(end), (look.foot + sill) / 2. + lift(end), 0.31, sill - look.foot, 0.05, look.bands[0].1);
                }
            }
        }
    }
}
/// Brightness of a folded sheet on average, with the rails of its seams.
const FLAT: f64 = 0.867;
/// Levels up a face every `step` metres or less. From far off only those where its shade bends.
fn levels([low, high]: [f64; 2], step: f64, plain: bool) -> Vec<f64> {
    if plain && high - low > 4. * step {
        return vec![low, low + step, (low + high) / 2., high - step, high];
    }
    let rows = js::max(1., js::ceil((high - low) / step));
    js::range_to(0., rows).map(|j| low + (high - low) * j / rows).collect()
}
/// Frame of a sheet along the wall, `t` metres to each side of a level.
fn rail(lay: &dyn Fn(Mat, &[ProfilePoint], u32, f64, Option<&dyn Fn(f64, f64, f64) -> f64>), x: f64, y: f64, t: f64, color: u32) {
    let line = [P3(x - 0.035, y - t, 0.62), P3(x - 0.035, y + t, 1.), P3(x + 0.035, y + t, 1.05), P3(x + 0.035, y - t, 0.62)];
    lay(Mat::STEEL, &line, color, 2., None);
}
/// An H section with its two flanges along the wall. The sheets sit between them.
#[allow(clippy::too_many_arguments)]
fn post(b: &Batch, look: &Look, d: f64, s: f64, x: f64, rise: f64, sill: f64, high: f64, plain: bool) {
    let (deep, wide, thick) = (0.15, 0.15, 0.014);
    let top = look.bands[look.bands.len() - 1].0;
    let straight = look.lean.map_or(high, |p| js::min(p.0, high));
    let (mid, tall) = ((sill + straight) / 2. + rise, straight - sill);
    // Painted, est. Bare steel throws the headlamps back like a mirror at night.
    if plain {
        // The outline of the flanges.
        b.box_(Mat::BASE, d, x, mid, deep, tall, wide, look.post);
    } else {
        b.box_(Mat::BASE, d, x, mid, deep, tall, 0.012, tint(look.post, 0.8));
        for o in [-1., 1.] {
            b.box_(Mat::BASE, d, x + o * (deep - thick) / 2., mid, thick, tall, wide, look.post);
        }
    }
    if let Some((from, by)) = look.lean.filter(|p| high > p.0 + 0.12) {
        let (up, turn) = (high + 0.05 - from, s * js::atan2(by, top - from));
        let long = up / js::cos(turn) + 0.02;
        let (cx, cy) = (x - s * by * up / (top - from) / 2., from + up / 2. + rise);
        if plain {
            return b.box_r(Mat::BASE, d, cx, cy, deep * 0.8, long, wide, look.post, 0., 0., turn);
        }
        b.box_r(Mat::BASE, d, cx, cy, deep * 0.8, long, 0.012, tint(look.post, 0.8), 0., 0., turn);
        for o in [-1., 1.] {
            let off = o * (deep * 0.8 - thick) / 2.;
            b.box_r(Mat::BASE, d, cx + off * js::cos(turn), cy + off * js::sin(turn), thick, long, wide, look.post, 0., 0., turn);
        }
    }
    if plain {
        return;
    }
    // Base plate and its anchor bolts.
    b.box_(Mat::STEEL, d, x, sill + 0.012 + rise, 0.27, 0.024, 0.26, 0x8d9291);
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, d + o * 0.1, x - s * 0.108, sill + 0.045 + rise, 0.026, 0.045, 0.026, 0x6b6f6e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wear_is_limited_to_dedicated_opaque_faces() {
        use crate::scene::open_concrete::OPEN;
        use crate::seoul::noise::{ABSORBER, SMOKE};

        for key in [ASHLAR, SLOTS, FOLDS] {
            assert_eq!(wear_amount(key), 0.04);
        }
        for key in [ACRYLIC, DUSTY, SMOKE, Mat::GLASS, Mat::STEEL, Mat::PAINT, Mat::CEMENT, OPEN, ABSORBER, Mat::CAST_PANEL, Mat::SEOUL_PIER] {
            assert_eq!(wear_amount(key), 0.);
        }
    }

    /// The picture between Jungnang and Sangbong has all of its colours within the length of the
    /// wall, and the greens lie below the sky.
    #[test]
    fn the_mural_has_hills_under_a_sky() {
        if WEB_LOOK {
            return;
        }
        assert!(std::ptr::eq(sheets_of("mosaic").unwrap(), &MURAL));
        let rows = MURAL.bands.len();
        let all: Vec<u32> = js::range(0., 90.).flat_map(|n| (0..rows).map(move |k| mural(n, k))).collect();
        for color in [0x8fae6c, 0xa9bd7c, 0x7fa58a, 0xcfc39a, 0xc56a52, 0x9cc3cf, MINT, 0x4a6a8f] {
            assert!(all.contains(&color), "{color:06x}");
        }
        let green = |k: usize| js::range(0., 90.).filter(|n| [0x8fae6c, 0xa9bd7c, 0x7fa58a].contains(&mural(*n, k))).count();
        assert!(green(0) > green(3) && green(rows - 1) == 0, "{} {} {}", green(0), green(3), green(rows - 1));
    }
}
