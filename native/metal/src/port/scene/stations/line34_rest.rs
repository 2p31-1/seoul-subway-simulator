//! Walls of Lines 3 and 4 that the rows of wall-patterns.json cannot give: tiles
//! laid at 45 degrees at Sinsa and the hollow wall across the tracks at
//! Namtaeryeong. Colours follow those rows. Sizes are estimates.
use super::wall_patterns::FOOT;
use crate::canvas::{Pen, canvas_map, css, hex};
use crate::js::{self, PI};
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::geometry::{Batch, P, P3, ProfilePoint, Sweep, WHITE, random};
use crate::scene::platform_finish::Wall;
use std::sync::Arc;

/// One wall of a platform, as station.rs draws it.
pub struct Face<'a> {
    pub a: f64,
    pub z: f64,
    pub x: f64,
    /// Points from the wall into the station.
    pub sign: f64,
    pub floor: f64,
    pub top: f64,
    pub centre: f64,
    /// Whether the platform lies in front of it.
    pub beside: bool,
    pub light: &'a dyn Fn(f64, f64, f64) -> f64,
    /// Falloff of the lamps by height.
    pub shade: &'a [(f64, f64)],
}
/// Draws what belongs on a wall. True where the pattern of the data is not wanted.
pub fn wall(b: &Batch, id: &str, face: &Face) -> bool {
    if WEB_LOOK {
        return false;
    }
    match (&*b.course.line.code, id) {
        ("K3", "337") if face.sign * b.course.dir > 0. => {
            slanting_tiles(b, face);
            true
        }
        ("K4", "434") if !face.beside => {
            hollow_wall(b, face);
            false
        }
        _ => false,
    }
}

/// The picture covers this many metres both ways, a whole number of tiles.
const SPAN: f64 = 4.8;
/// Rows of tiles in it, counted along the wall. A tile is 0.1 m square.
const ROWS: i32 = 34;
/// Sinsa: small tiles on their corners. Broad stripes in taupe, white and black
/// run down across the wall, with single coloured tiles between them (905, 27404,
/// 27845, 26161, 41708). The stripes keep the widths and the order of the data.
/// Where the single tiles lie is our own.
fn slanting_tiles(b: &Batch, &Face { a, z, x, sign, top, centre, light, shade, .. }: &Face) {
    // The picture runs along the line, so each direction needs its own.
    let onward = b.course.dir > 0.;
    let name = if onward { "slant-tile" } else { "slant-tile-back" };
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(1536., 1536., |p, w, _| slants(p, w, if onward { 1. } else { -1. })).repeating();
        b.kit.set(name, Material { map: Some(Arc::new(map)), roughness: 0.31, metalness: 0.02, polish: 0.55, ..Material::standard() });
    }
    // Over the plain wall and under the name band.
    let line: Vec<ProfilePoint> = shade.iter().map(|&(h, k)| P3(x + sign * 0.009, js::min(h, top), k)).collect();
    b.sweep_with(key, a, z, &line, WHITE, SPAN, 1.6, Sweep { lum: Some(light), uv_origin: centre, ..Default::default() });
}
/// U is the height above the foot of the wall. V runs along the line and starts
/// at the lower edge of the picture.
fn slants(p: &Pen, w: f64, dir: f64) {
    let rng = random(337.);
    let odd: Vec<f64> = (0..ROWS * ROWS).map(|_| rng.next()).collect();
    let metre = w / SPAN;
    let half = SPAN / ROWS as f64 / 2.;
    p.set_fill_style(css("#77736a"));
    p.fill_rect(0., 0., w, w);
    for i in -1..=2 * ROWS {
        for j in -ROWS - 1..=ROWS {
            // Along the wall and up it.
            let (u, h) = ((i + j + 1) as f64 * half, (i - j) as f64 * half);
            if u < -half || u > SPAN + half || h < -half || h > SPAN + half {
                continue;
            }
            let (m, n) = (i.rem_euclid(ROWS), j.rem_euclid(ROWS));
            let chance = odd[(m * ROWS + n) as usize];
            let color = tile(m, n, chance);
            let tone = 0.965 + 0.07 * ((chance * 97.) % 1.);
            let part = |shift: u32| js::min(255., js::round((color >> shift & 255) as f64 * tone)) as u32;
            p.set_fill_style(hex(part(16) << 16 | part(8) << 8 | part(0)));
            let (cx, cy) = (h * metre, if dir > 0. { w - u * metre } else { u * metre });
            let r = half * metre - 1.3;
            p.begin_path();
            p.move_to(cx - r, cy);
            p.line_to(cx, cy - r);
            p.line_to(cx + r, cy);
            p.line_to(cx, cy + r);
            p.fill();
        }
    }
}
/// Colour of one tile by its row across the stripes and its row along them.
fn tile(across: i32, along: i32, chance: f64) -> u32 {
    const TAUPE: u32 = 0xa3927c;
    const BLACK: u32 = 0x2e2f35;
    const PALE: u32 = 0xebe7dc;
    match across {
        0..6 => return TAUPE,
        6..12 => return PALE,
        12..16 => return BLACK,
        16..22 => return TAUPE,
        _ => {}
    }
    // A black square with a pale one in it, a red one and a broken red line.
    let near = js::max(f64::from((across - 26).abs()), f64::from((along - 9).abs()));
    if near <= 2. {
        return if near == 0. { PALE } else { BLACK };
    }
    if (30..32).contains(&across) && (25..27).contains(&along) {
        return 0xb8362b;
    }
    if along == 18 && across % 5 != 2 {
        return 0xb8362b;
    }
    match chance {
        c if c < 0.03 => 0x5f86bd,
        c if c < 0.05 => 0xb8362b,
        c if c < 0.07 => 0x33343a,
        c if c < 0.09 => 0xcf8b62,
        c if c < 0.13 => PALE,
        _ => 0xd3cdc0,
    }
}

/// Reach of the lining over the tracks from the wall, as in `form_outer`.
const REACH: f64 = 0.95;
/// Namtaeryeong: the coloured panels across the tracks lie on the side of the
/// bore. They are hollow, with the name boards at the deepest place, and a dark
/// lining goes on over the tracks from the blue band (24707, 2068). It takes
/// 0.16 m at the foot, 0.2 m at the band and less than a metre over the roofs of
/// the trains.
fn hollow_wall(b: &Batch, &Face { a, z, x, sign, floor, top, centre, light, shade, .. }: &Face) {
    // Order and colours of the row in wall-patterns.json.
    const COLORS: [u32; 3] = [0x6f9482, 0xc06a45, 0xd8bf92];
    const WIDTH: f64 = 1.2;
    let wall = Wall::Panel;
    let (deep, low, high) = (floor + 1.35, floor + 2.75, floor + 3.05);
    if top < high + 0.5 {
        return;
    }
    let out = |h: f64| {
        let t = h - deep;
        0.012 + if t < 0. { 0.16 * js::pow(t / (deep - FOOT), 2.) } else { 0.2 * js::pow(t / (high - deep), 2.) }
    };
    let fall = |h: f64| {
        let i = (1..shade.len()).find(|&i| h <= shade[i].0).unwrap_or(shade.len() - 1);
        let ((p, k), (q, l)) = (shade[i - 1], shade[i]);
        k + (l - k) * js::max(0., js::min(1., (h - p) / (q - p)))
    };
    let at = |h: f64| P3(x + sign * out(h), h, fall(h));
    let between = |from: f64, to: f64, n: i32| (0..=n).map(move |i| from + (to - from) * f64::from(i) / f64::from(n));
    let line: Vec<ProfilePoint> = between(FOOT, deep, 5).chain(between(deep, low, 6).skip(1)).map(at).collect();
    let origin = js::round(centre / wall.pitch()) * wall.pitch();
    let start = js::round(a / WIDTH) * WIDTH;
    let middle = js::round((centre - start) / WIDTH);
    for i in js::range_to(0., js::ceil((z - start) / WIDTH)) {
        let (from, to) = (js::max(a, start + i * WIDTH), js::min(z, start + (i + 1.) * WIDTH));
        if to - from < 0.02 {
            continue;
        }
        let color = COLORS[(((i - middle) * b.course.dir % 3. + 3.) % 3.) as usize];
        let look = Sweep { lum: Some(light), uv_origin: origin, ..Default::default() };
        b.sweep_with(wall.material(), from, to, &line, color, wall.pitch(), 3.2, look);
    }
    let lit = || Sweep { lum: Some(light), ..Default::default() };
    b.sweep_with(Mat::PAINT, a, z, &[at(low), at((low + high) / 2.), at(high)], 0x3f8fcc, 1., 3.2, lit());
    let lining: Vec<ProfilePoint> = (0..=6)
        .map(|i| {
            let t = PI / 2. * f64::from(i) / 6.;
            let foot = out(high);
            P3(x + sign * (foot + (REACH - foot) * (1. - js::cos(t))), high + (top - high) * js::sin(t), 0.62 - 0.24 * js::sin(t))
        })
        .collect();
    b.sweep_with(Mat::BASE, a, z, &lining, 0x64625d, 1., 3.2, lit());
    let joint: Vec<ProfilePoint> = lining.iter().map(|p| P(p[0] + sign * 0.006, p[1])).collect();
    for d in js::upto(a + 1.2, z, 2.4) {
        b.sweep(Mat::BASE, d - 0.007, d + 0.007, &joint, 0x2f2e2c, 1., 3.2);
    }
}
