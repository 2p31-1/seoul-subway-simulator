//! src/scene/stations/wall-patterns.ts
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use crate::scene::stations::wall_dashes::{dashes, Bend};
use crate::scene::stations::wall_gears::wall_gear;
use crate::scene::stations::wall_letters::wall_letters;
use crate::scene::stations::wall_piers::{pilaster, Ribs, Stand};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

// Tile patterns of the individual platform walls on lines 2 to 4. Every
// layer lies on the wall itself and repeats its joints, so the photographs
// only have to supply heights, widths and colours. Heights are in metres
// above the platform. A negative height counts down from the ceiling.
enum Shape {
    /// Courses along the whole wall.
    Band(u32),
    /// Upright strips. `names` centres them on the station name boards.
    Pier { width: f64, every: f64, at: Vec<f64>, names: bool, color: u32, ribs: Option<Ribs> },
    /// Panels of a fixed width in a repeating order of colours. Above `cove`
    /// they bend over to the ceiling in a quarter circle of that radius.
    Run { width: f64, colors: Vec<u32>, cove: f64 },
    /// Tile pictures, top course first. A dot leaves the wall as it is.
    /// With `cut` only the lower right half of every tile has the colour.
    Tiles { rows: Vec<&'static str>, colors: HashMap<char, u32>, every: Option<f64>, gears: bool, cut: bool },
    /// Diagonal stripes. `lean` is their run per rise.
    Slant { width: f64, every: f64, color: u32, lean: f64, at: Vec<f64> },
    /// The station name on the joint `base` between a pale and a brown stripe of
    /// the width `stripe`. With `lean` they are the stripes of a `Slant` layer,
    /// `width` along the wall.
    Letters { base: f64, stripe: f64, every: f64, first: f64, width: f64, lean: f64 },
    /// Upright stripes that bend once at height `turn`. One stands behind every
    /// name board. Towards both ends of the platform they close up, `step` apart,
    /// until the wall between them has shrunk to nothing.
    Chevron { width: f64, step: f64, shrink: f64, turn: f64, lean: f64, color: u32 },
    /// Glazed panels of long tiles, `at` from the middle of each bay. Every
    /// column repeats its own two colours upwards.
    Glazed { every: f64, at: f64, cell: [f64; 2], columns: Vec<[u32; 2]> },
    /// Short strips scattered over the bend of a `Run` with the same `cove`.
    Dashes { width: f64, every: f64, cove: f64, color: u32 },
    /// Half discs standing on the skirting inside a stone rim.
    Arch { radius: f64, rim: f64, every: f64, rim_color: u32, colors: Vec<u32> },
}
struct Layer {
    from: Option<f64>,
    to: Option<f64>,
    plain: bool,
    /// Another tile than the wall behind.
    wall: Option<Wall>,
    shape: Shape,
}
pub struct WallPattern {
    pub wall: Option<Wall>,
    pub tile: Option<u32>,
    layers: Vec<Layer>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Colors<'a> {
    #[serde(borrow)]
    List(Vec<&'a str>),
    Tiles(HashMap<char, &'a str>),
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Places {
    One(f64),
    Many(Vec<f64>),
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Observed<'a> {
    kind: &'a str,
    from: Option<f64>,
    to: Option<f64>,
    plain: Option<bool>,
    /// Drawn in comparisons with the web only. The app shows it another way.
    web: Option<bool>,
    wall: Option<Wall>,
    base: Option<f64>,
    stripe: Option<f64>,
    first: Option<f64>,
    width: Option<f64>,
    every: Option<f64>,
    cove: Option<f64>,
    lean: Option<f64>,
    step: Option<f64>,
    shrink: Option<f64>,
    turn: Option<f64>,
    at: Option<Places>,
    names: Option<bool>,
    /// A pier with `ribs` stands `depth` off the wall.
    depth: Option<f64>,
    ribs: Option<f64>,
    fret: Option<&'a str>,
    radius: Option<f64>,
    rim: Option<f64>,
    color: Option<&'a str>,
    rim_color: Option<&'a str>,
    #[serde(borrow)]
    colors: Option<Colors<'a>>,
    rows: Option<Vec<&'a str>>,
    /// Every two by two tiles of one colour carry a toothed ring.
    gears: Option<bool>,
    /// The colour covers half of each tile, below the diagonal.
    cut: Option<bool>,
    cell: Option<[f64; 2]>,
    columns: Option<Vec<[&'a str; 2]>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row<'a> {
    route: &'a str,
    id: &'a str,
    dir: i8,
    wall: Option<Wall>,
    tile: Option<&'a str>,
    #[serde(borrow, default)]
    layers: Vec<Observed<'a>>,
}
fn paint(value: &str) -> u32 {
    u32::from_str_radix(value.strip_prefix('#').unwrap(), 16).unwrap()
}
impl Layer {
    fn new(o: Observed<'static>) -> Self {
        let color = |c: Option<&str>| paint(c.unwrap());
        let list = |c: Option<Colors>| match c {
            Some(Colors::List(list)) => list.into_iter().map(paint).collect(),
            _ => panic!("{} needs a list of colours", o.kind),
        };
        let many = |at: Option<Places>| match at {
            Some(Places::Many(at)) => at,
            Some(Places::One(at)) => vec![at],
            None => vec![0.],
        };
        let shape = match o.kind {
            "band" => Shape::Band(color(o.color)),
            "pier" => Shape::Pier {
                width: o.width.unwrap(),
                every: o.every.unwrap_or_default(),
                at: many(o.at),
                names: o.names.unwrap_or_default(),
                color: color(o.color),
                ribs: o.ribs.map(|count| Ribs { depth: o.depth.unwrap(), count, fret: o.fret.map(paint) }),
            },
            "run" => Shape::Run { width: o.width.unwrap(), colors: list(o.colors), cove: o.cove.unwrap_or(0.) },
            "tiles" => Shape::Tiles {
                rows: o.rows.unwrap(),
                colors: match o.colors {
                    Some(Colors::Tiles(map)) => map.into_iter().map(|(k, c)| (k, paint(c))).collect(),
                    _ => panic!("tiles need named colours"),
                },
                every: o.every,
                gears: o.gears.unwrap_or_default(),
                cut: o.cut.unwrap_or_default(),
            },
            "slant" => Shape::Slant { width: o.width.unwrap(), every: o.every.unwrap(), color: color(o.color), lean: o.lean.unwrap_or(1.), at: many(o.at) },
            "letters" => Shape::Letters {
                base: o.base.unwrap(),
                stripe: o.stripe.unwrap(),
                every: o.every.unwrap(),
                first: o.first.unwrap_or(0.),
                width: o.width.unwrap_or(0.),
                lean: o.lean.unwrap_or(0.),
            },
            "chevron" => Shape::Chevron {
                width: o.width.unwrap(),
                step: o.step.unwrap(),
                shrink: o.shrink.unwrap(),
                turn: o.turn.unwrap(),
                lean: o.lean.unwrap(),
                color: color(o.color),
            },
            "glazed" => Shape::Glazed {
                every: o.every.unwrap(),
                at: match o.at {
                    Some(Places::One(at)) => at,
                    _ => panic!("glazed panels need one place"),
                },
                cell: o.cell.unwrap(),
                columns: o.columns.unwrap().into_iter().map(|pair| pair.map(paint)).collect(),
            },
            "dashes" => Shape::Dashes { width: o.width.unwrap(), every: o.every.unwrap(), cove: o.cove.unwrap(), color: color(o.color) },
            "arch" => Shape::Arch {
                radius: o.radius.unwrap(),
                rim: o.rim.unwrap(),
                every: o.every.unwrap(),
                rim_color: color(o.rim_color),
                colors: list(o.colors),
            },
            kind => panic!("unknown layer {kind}"),
        };
        Self { from: o.from, to: o.to, plain: o.plain.unwrap_or_default(), wall: o.wall, shape }
    }
}

static ROWS: LazyLock<Vec<((&str, &str, i8), WallPattern)>> = LazyLock::new(|| {
    let rows: Vec<Row<'static>> = serde_json::from_str(include_str!("../../data/wall-patterns.json")).unwrap();
    // The walls of ticket halls, with "hall" after the route.
    let halls: Vec<Row<'static>> = serde_json::from_str(include_str!("../../data/hall-patterns.json")).unwrap();
    rows.into_iter()
        .chain(halls)
        .map(|r| {
            let layers = r.layers.into_iter().filter(|o| if WEB_LOOK { o.kind != "dashes" } else { o.web != Some(true) }).map(Layer::new).collect();
            ((r.route, r.id, r.dir), WallPattern { wall: r.wall, tile: r.tile.map(paint), layers })
        })
        .collect()
});
/// Direction zero is the finish common to both walls. A row for one
/// direction replaces it, because the two sides are often different.
pub fn wall_pattern(route: &str, id: &str, dir: f64) -> Option<&'static WallPattern> {
    let find = |dir: i8| ROWS.iter().find(|(key, _)| *key == (route, id, dir)).map(|(_, pattern)| pattern);
    find(dir as i8).or_else(|| find(0))
}

/// How far a pilaster with ribs stands off the wall at a place, `at` metres from the middle
/// of the platform in the direction of the first course, and nothing where there is none.
pub fn stands_out(route: &str, id: &str, dir: f64, at: f64) -> f64 {
    let Some(pattern) = wall_pattern(route, id, dir) else { return 0. };
    let deep = pattern.layers.iter().enumerate().filter_map(|(order, layer)| {
        let Shape::Pier { width, every, at: places, names: false, ribs: Some(ribs), .. } = &layer.shape else { return None };
        let on = places.iter().any(|o| js::abs(at - o - js::round((at - o) / every) * every) < width / 2.);
        on.then(|| 0.007 + 0.003 * order as f64 + ribs.depth)
    });
    deep.fold(0., js::max)
}

/// Height and length of one tile on each kind of wall.
fn unit(wall: Wall) -> (f64, f64) {
    match wall {
        Wall::Square => (0.2, 0.2),
        Wall::Mosaic => (0.1, 0.1),
        Wall::Hex => (0.0525, 0.06),
        Wall::Brick => (0.1, 0.2),
        Wall::Slim => (0.4 / 6., 0.2),
        Wall::Course => (0.1, 0.2),
        Wall::Upright => (0.2, 0.1),
        Wall::Stave => (0.2, 0.4 / 6.),
        Wall::Wide => (0.2, 0.3),
        Wall::Panel => (0.6, 1.2),
        Wall::Sheet => (0.72, 1.6),
        Wall::Ribbed => (0.48, 0.48),
        Wall::Marble | Wall::Folded => (0.6, 0.6),
        Wall::Granite => (0.4, 0.8),
        Wall::Coarse => (0.6, 0.9),
        Wall::Ashlar => (0.2, 0.32),
        Wall::Lozenge => (0.12, 0.24),
        Wall::Pilaster => (0.064, 0.3),
        Wall::Speckle => (0.6, 1.2),
        Wall::Board => (2.7, 0.45),
        // Laid in the tunnel halls only, which have no patterns.
        Wall::Clay | Wall::Herringbone => unreachable!("a wall without patterns"),
    }
}
pub struct WallFace<'a> {
    pub a: f64,
    pub z: f64,
    pub x: f64,
    pub sign: f64,
    pub floor: f64,
    /// Where the lowest course of the wall behind begins.
    pub foot: f64,
    pub top: f64,
    pub centre: f64,
    pub half: f64,
    pub dir: f64,
    pub wall: Wall,
    pub light: &'a dyn Fn(f64) -> f64,
    /// Falloff of the wall behind, see `wall_light`.
    pub shade: &'a [(f64, f64)],
}
pub const FOOT: f64 = -0.36;
fn falloff(at: &[(f64, f64)], h: f64) -> f64 {
    let i = (1..at.len()).find(|&i| h <= at[i].0).unwrap_or(1);
    let ((p, k), (q, l)) = (at[i - 1], at[i]);
    k + (l - k) * js::min(1., js::max(0., (h - p) / js::or(q - p, 1.)))
}
/// Middles of the name boards on a platform wall that ends at `z`.
pub fn name_boards(centre: f64, half: f64, z: f64) -> Vec<f64> {
    let mut boards = vec![centre];
    let first = centre - js::floor((half - 3.) / 4.7) * 4.7 + 4.7;
    boards.extend(js::upto(first, z - 2.06, 14.1).filter(|d| js::abs(d - centre) >= 1.));
    boards
}
pub fn paint_wall(b: &Batch, pattern: &WallPattern, w: WallFace) {
    let WallFace { a, z, x, sign, floor, foot, top, centre, half, dir, wall, light, shade } = w;
    let shade = |h: f64| falloff(shade, h);
    // Name boards repeat at every third bay counted from the first one.
    let boards = name_boards(centre, half, z);
    // Repeats counted from the middle of the platform.
    let repeats = |every: f64| js::through(-js::ceil(half / every), half / every, 1.);
    for (order, layer) in pattern.layers.iter().enumerate() {
        let wall = layer.wall.unwrap_or(wall);
        let (rise, run) = unit(wall);
        let origin = js::round(centre / wall.pitch()) * wall.pitch();
        let course = |h: f64| foot + js::round(((if h < 0. { top + h } else { floor + h }) - foot) / rise) * rise;
        let joint = |d: f64| js::round(d / run) * run;
        let plain = layer.plain;
        let face = x + sign * (0.007 + 0.003 * order as f64);
        let mat = if plain { Mat::PAINT } else { wall.material() };
        let tile = if plain { 1. } else { wall.pitch() };
        let level = |h: Option<f64>, rest: f64| {
            h.map_or(rest, |h| js::min(top, if !plain { course(h) } else if h < 0. { top + h } else { floor + h }))
        };
        let lum = |d: f64, _: f64, _: f64| light(d);
        let strip = |d: f64, e: f64, low: f64, high: f64, color: u32| {
            let d = js::max(a, d);
            let e = js::min(z, e);
            if e - d < 0.02 || high - low < 0.01 {
                return;
            }
            let inner = [0.86, 1.36, 2.7].into_iter().filter(|&h| h > low + 0.02 && h < high - 0.02);
            let points: Vec<_> = std::iter::once(low).chain(inner).chain([high]).map(|h| P3(face, h, shade(h))).collect();
            b.sweep_with(mat, d, e, &points, color, tile, 3.2, Sweep { lum: Some(&lum), uv_origin: if plain { 0. } else { origin }, ..Default::default() });
        };
        let low = level(layer.from, foot);
        let high = level(layer.to, top);
        match &layer.shape {
            &Shape::Band(color) => strip(a, z, low, high, color),
            &Shape::Pier { width, every, ref at, names, color, ribs: Some(ref ribs) } if !names => {
                let stand = Stand { a, z, x: face, sign, low, high, material: mat, tile, light, shade: &shade };
                for i in repeats(every) {
                    for o in at {
                        pilaster(b, ribs, &stand, centre + (i * every + o) * dir, width, color, ribs.fret.is_some() && i % 2. == 0.);
                    }
                }
            }
            &Shape::Pier { width, every, ref at, names, color, .. } => {
                let put = |d: f64| {
                    let from = if plain { d - width / 2. } else { joint(d - width / 2.) };
                    strip(from, from + if plain { width } else { js::max(run, joint(width)) }, low, high, color);
                };
                if names {
                    for d in &boards {
                        for o in at {
                            put(d + o * dir);
                        }
                    }
                } else {
                    for i in repeats(every) {
                        for o in at {
                            put(centre + (i * every + o) * dir);
                        }
                    }
                }
            }
            Shape::Run { width, colors, cove } => {
                let r = *cove;
                let n = colors.len() as f64;
                let start = joint(a);
                let count = js::ceil((z - start) / width);
                let middle = js::round((centre - start) / width);
                for i in js::range_to(0., count) {
                    let j = ((i - middle) * dir % n + n) % n;
                    let color = colors[j as usize];
                    let from = start + i * width;
                    strip(from, from + width, low, js::min(high, top - r), color);
                    let (d, e) = (js::max(a, from), js::min(z, from + width));
                    if r == 0. || e - d < 0.02 {
                        continue;
                    }
                    let bend: Vec<_> = (0..=6)
                        .map(|k| {
                            let u = k as f64 * PI / 12.;
                            let h = top - r + r * js::sin(u);
                            P3(face + sign * r * (1. - js::cos(u)), h, shade(h))
                        })
                        .collect();
                    let bent = Sweep { lum: Some(&lum), uv_origin: if plain { 0. } else { origin }, ..Default::default() };
                    b.sweep_with(mat, d, e, &bend, color, tile, 3.2, bent);
                }
            }
            &Shape::Dashes { width, every, cove, color } => {
                let bend = Bend { a, z, centre, dir, face, sign, top, light, shade: &shade };
                dashes(b, &bend, cove, every, width, color);
            }
            Shape::Tiles { rows, colors, every, gears, cut } => {
                // Whether the reader's right hand points along the line.
                let onward = b.coord(centre, x, 0.);
                let (east, front) = (b.coord(centre + 1., x, 0.) - onward, b.coord(centre, x + sign, 0.) - onward);
                let onward = v3(0., 1., 0.).cross(front).dot(east) > 0.;
                let length = rows[0].len();
                let every = every.unwrap_or(length as f64 * run);
                let base = course(layer.from.unwrap());
                for i in repeats(every) {
                    for (k, row) in rows.iter().enumerate() {
                        let y = base + (rows.len() - 1 - k) as f64 * rise;
                        let row: Vec<char> = row.chars().collect();
                        let mut j = 0;
                        for same in row.chunk_by(|a, b| a == b) {
                            let n = same.len() as f64;
                            let u = i * every + (j as f64 - length as f64 / 2.) * run;
                            if let Some(&color) = colors.get(&same[0]) {
                                let d = joint(centre + if dir > 0. { u } else { -u - n * run });
                                if *cut {
                                    for g in js::range(0., n) {
                                        let e = d + g * run;
                                        if e < a || e + run > z || y + rise > top {
                                            continue;
                                        }
                                        let (l, r) = if onward { (e, e + run) } else { (e + run, e) };
                                        let tone = *Color::of(color).multiply_scalar(shade(y + rise / 2.) * light(e));
                                        let tip = b.coord(r, face, y + rise);
                                        b.quad(Mat::PAINT, b.coord(l, face, y), b.coord(r, face, y), tip, tip, tone, 1.);
                                    }
                                    j += same.len();
                                    continue;
                                }
                                strip(d, d + n * run, y, js::min(top, y + rise), color);
                                // Counted on the lower course of each pair.
                                for g in js::range(0., if *gears && k % 2 == 1 { js::floor(n / 2.) } else { 0. }) {
                                    let e = d + g * 2. * run;
                                    if e > a && e + 2. * run < z && y + 2. * rise < top {
                                        let mut tone = Color::default();
                                        tone.set_scalar(shade(y + rise) * light(e));
                                        wall_gear(b, e, face, y, sign, tone);
                                    }
                                }
                            }
                            j += same.len();
                        }
                    }
                }
            }
            &Shape::Glazed { every, at, cell: [width, height], ref columns } => {
                let n = columns.len() as f64;
                let rows = js::round((high - low) / height);
                for i in repeats(every) {
                    for (j, &[tile, ground]) in columns.iter().enumerate() {
                        let d = centre + (i * every + at) * dir + (j as f64 - n / 2.) * width;
                        // The second colour fills the column, the first lies over every other tile.
                        strip(d, d + width, low, high, ground);
                        if d <= a || d + width >= z {
                            continue;
                        }
                        let u = face + sign * 0.002;
                        for k in js::upto(0., rows, 2.) {
                            let (y, h) = (low + k * height, low + (k + 1.) * height);
                            let piece = [P3(u, y, shade(y)), P3(u, js::min(high, h), shade(h))];
                            b.sweep_with(Mat::PAINT, d, d + width, &piece, tile, 1., 3.2, Sweep { lum: Some(&lum), ..Default::default() });
                        }
                    }
                }
            }
            &Shape::Slant { width, every, color, lean, ref at } => {
                let lean = lean * dir;
                let color = Color::of(color);
                let h = high - low;
                for (i, o) in repeats(every).flat_map(|i| at.iter().map(move |o| (i, o))) {
                    let d = centre + (i * every + o) * dir;
                    if js::min(d, d + h * lean) < a || js::max(d, d + h * lean) + width > z {
                        continue;
                    }
                    // Three lifts follow the vertical falloff of the lamps.
                    for j in js::range(0., 3.) {
                        let u = h * j / 3.;
                        let v = h * (j + 1.) / 3.;
                        let k = shade(low + (u + v) / 2.) * light(d + (u + v) / 2. * lean);
                        b.quad(
                            mat,
                            b.coord(d + u * lean, face, low + u),
                            b.coord(d + u * lean + width, face, low + u),
                            b.coord(d + v * lean + width, face, low + v),
                            b.coord(d + v * lean, face, low + v),
                            *color.clone().multiply_scalar(k),
                            tile,
                        );
                    }
                }
            }
            &Shape::Letters { base, stripe, every, first, width, lean } => {
                let rise = dir * lean;
                let l = stripe * 4.2;
                for i in repeats(every) {
                    // The pale stripe is above the brown one, before it on a rising joint.
                    let d = centre + (i * every + first) * dir + (floor + base - foot) * rise + if rise < 0. { width } else { 0. };
                    if d - l > a && d + l < z {
                        let mut tone = Color::default();
                        tone.set_scalar(shade(floor + base) * light(d));
                        wall_letters(b, d, face, floor + base, rise, stripe, sign, tone);
                    }
                }
            }
            &Shape::Chevron { width, step, shrink, turn, lean, color } => {
                let bend = course(turn);
                let color = Color::of(color);
                let levels = [low, (low + bend) / 2., bend, (bend + high) / 2., high];
                // Both edges are given at the skirting.
                let stripe = |from: f64, to: f64| {
                    let edge = |d: f64, h: f64| js::max(a, js::min(z, d + (bend - js::abs(h - bend) - low) * lean * dir));
                    for lift in levels.windows(2) {
                        let (u, v) = (lift[0], lift[1]);
                        let (p, q, r, s) = (edge(from, u), edge(to, u), edge(to, v), edge(from, v));
                        if q - p + r - s < 0.02 {
                            continue;
                        }
                        let k = shade((u + v) / 2.) * light((p + q) / 2.);
                        let corners = [b.coord(p, face, u), b.coord(q, face, u), b.coord(r, face, v), b.coord(s, face, v)];
                        let [p, q, r, s] = corners;
                        b.quad(mat, p, q, r, s, *color.clone().multiply_scalar(k), tile);
                    }
                };
                let mut reach = 0.;
                for inward in [1., -1.] {
                    let end = centre - inward * half;
                    // Start beyond the end, so the lean leaves no wedge of bare wall.
                    let mut last = -2. * step;
                    let mut i = 1.;
                    while i * shrink < step {
                        let next = i * step - i * shrink / 2.;
                        let (p, q) = (end + inward * last, end + inward * next);
                        stripe(js::min(p, q), js::max(p, q));
                        last = i * step + i * shrink / 2.;
                        reach = next;
                        i += 1.;
                    }
                }
                for d in &boards {
                    if js::abs(d - centre) < half - reach - step {
                        stripe(d + 0.5 * dir - width / 2., d + 0.5 * dir + width / 2.);
                    }
                }
            }
            &Shape::Arch { radius, rim, every, rim_color, ref colors } => {
                let parts = 9.;
                for i in repeats(every) {
                    let d = centre + (i + 0.5) * every * dir;
                    if d - radius - rim < a || d + radius + rim > z {
                        continue;
                    }
                    let disc = |r: f64, lift: f64, tone: u32| {
                        let at = |k: f64| d - r * js::cos(k * PI / parts);
                        let tall = |e: f64| js::max(0., r * r - js::pow(e - d, 2.)).sqrt();
                        let lum = |e: f64, _: f64, y: f64| shade(y) * light(e);
                        let height = |e: f64, _: f64, h: f64| floor + h * js::max(0.001, tall(e));
                        let u = face + lift * sign;
                        let row = [P(u, 0.), P(u, 0.5), P(u, 1.)];
                        let points = if lift != 0. { &row[..] } else { &[row[0], row[2]] };
                        for j in js::range(0., parts) {
                            b.sweep_with(
                                mat,
                                at(j),
                                at(j + 1.),
                                points,
                                tone,
                                tile,
                                9.,
                                Sweep { lum: Some(&lum), height: Some(&height), uv_origin: origin, ..Default::default() },
                            );
                        }
                    };
                    disc(radius + rim, 0., rim_color);
                    let n = colors.len() as f64;
                    disc(radius, 0.004, colors[((i % n + n) % n) as usize]);
                }
            }
        }
    }
}
