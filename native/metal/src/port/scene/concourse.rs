//! src/scene/concourse.ts
//!
//! The ticket hall above a Seoul underground platform. One plan for every
//! station: stairs, paid area, gates, open area and two exits. The kit of
//! parts is read off photographs. The plan and the sizes are estimates.
//! It is only built for a person on foot. See docs/seoul-concourse.md.
use super::floor_mirror::{Floor, Hole, mirror_lamps};
use super::geometry::*;
use super::korean_signs::{is_korail, station_font};
use super::platform_finish::{CEILING, CEILING_PITCH, Clad, Finish, GLOSS_PAVING, PAVING, PAVING_PITCH, TACTILE_TINT, Wall, tile_shaft};
use super::signs::{Sheet, Signs};
use super::stations::hall_crown::{Crown, Oval, crown_ceiling, crown_oval, hall_crown, in_oval};
use super::stations::line34_halls::line_hall;
use super::stations::nine_ceiling::{Room, Skip, nine_beds, nine_ceiling, nine_vault};
use super::stations::nine_desk::{nine_desk, nine_mural};
use super::stations::own_halls::{Post, own_ceiling, own_hall};
use super::stations::uline_hall::{in_uline_oval, u_line_floor, u_line_office, u_line_oval, u_line_ring};
use super::stations::bridge_hall::hall_footing;
use super::stations::line34_halls::Way;
use super::stations::line1_halls::{charcoal_boards, slat_ceiling, slat_hall, steel_heads};
use super::subway_entrances::entrances;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::course::{Course, Platform};
use crate::geom::{Color, Vector3, color, rgb};
use crate::js::{self, PI};
use crate::material::{Mat, Surfaces, mat};
use crate::model::Model;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, OnceLock, RwLock};

pub const RISER: f64 = 0.157;
const TREAD: f64 = 0.292;
/// Clear height of the hall.
const ROOM: f64 = 2.95;
/// Behind the stairs, from the stairs to the gates, and on to the exits.
const BACK: f64 = 5.;
const PAID: f64 = 8.6;
const FREE: f64 = 17.5;
pub const MOUTH_WIDTH: f64 = 2.8;
const GATE_ARM: Mat = mat("gate-arm");

#[derive(Clone, Copy, Debug)]
pub struct Flight {
    /// Middle of the first tread, and of the stairs across the track.
    pub d: f64,
    pub x: f64,
    pub width: f64,
    /// Treads up to the ceiling of the platform, and up to the hall.
    pub low: f64,
    pub count: f64,
}
/// The ceiling of the platform is left out over the whole of the stairs.
#[derive(Clone, Copy, Debug)]
pub struct Open {
    /// How far the opening goes from both walls.
    pub reach: f64,
    /// Where the way up crosses.
    pub middle: f64,
    /// Height of the ceiling of the platform.
    pub under: f64,
}
/// What the land leaves of a hall.
#[derive(Clone, Copy, Debug)]
struct Fit {
    /// Treads of the exits, as many as fit under the street. -1 where the
    /// hall would break through it.
    climb: f64,
    tall: Option<f64>,
}
#[derive(Debug, Default)]
pub struct Hall {
    /// Rail-relative height of its floor.
    pub y: f64,
    pub a: f64,
    pub gate: f64,
    pub z: f64,
    pub left: f64,
    pub right: f64,
    pub flights: Vec<Flight>,
    /// The opening above the stairs.
    pub well: [f64; 2],
    /// A second opening behind the landing, over escalators that come up from
    /// the other side.
    pub moving: Option<[f64; 2]>,
    pub mouths: [f64; 2],
    pub open: Option<Open>,
    /// The stairs climb outside the hall and end at doors in its back wall.
    pub doors: bool,
    /// It lies under the platforms, where no ground may cross it.
    pub under: bool,
    /// Lengths of the left and the right wall with windows, in halls above the
    /// street. No ground lies over those.
    pub windows: Option<[[f64; 2]; 2]>,
    /// Outside the gates the hall is this much higher, up to a second storey.
    pub tall: Option<f64>,
    /// The hall lies towards the start of the line: its own distances run
    /// backwards from this one, and its sides change places.
    pub turn: Option<f64>,
    /// Unknown until the land has been asked.
    pub(super) fit: OnceLock<Fit>,
}
impl Hall {
    /// A hall over the tracks fits under any street.
    pub fn above(self) -> Self {
        let _ = self.fit.set(Fit { climb: 0., tall: self.tall });
        self
    }
    pub fn climb(&self) -> f64 {
        self.fit.get().map_or(0., |f| f.climb)
    }
    /// Extra height outside the gates, where the ground leaves room for it.
    fn rise(&self) -> f64 {
        self.fit.get().map_or(self.tall, |f| f.tall).unwrap_or(0.)
    }
    /// Distance along the track of a place in the hall.
    pub fn track_d(&self, d: f64) -> f64 {
        self.turn.map_or(d, |at| 2. * at - d)
    }
    /// For `Batch::turned`.
    pub fn turned(&self) -> Option<[f64; 2]> {
        self.turn.map(|at| [at, self.left + self.right])
    }
    /// `x` to the right of the line as the hall sees it.
    pub fn place(&self, c: &Course, d: f64, x: f64, y: f64) -> Vector3 {
        let turn = self.turned();
        coord(&turned_frame(c, turn, d), x * turned_sign(c, turn, d), y)
    }
    /// Sides of the openings in the floor, in order.
    pub fn holes(&self) -> Vec<[f64; 2]> {
        if let Some(open) = self.open {
            return vec![[self.left, self.left + open.reach], [self.right - open.reach, self.right]];
        }
        // Stairs against a wall end there.
        let side = |f: &Flight| [js::max(self.left, f.x - f.width / 2. - 0.11), js::min(self.right, f.x + f.width / 2. + 0.11)];
        let mut holes: Vec<_> = self.flights.iter().map(side).collect();
        js::sort_by(&mut holes, |p, q| p[0] - q[0]);
        holes
    }
    /// Where the higher part starts, clear of the signs over the gates.
    fn loft(&self) -> f64 {
        self.gate + 3.4
    }
    fn measure(&self, c: &Course, ground: impl Fn(f64, f64) -> f64) -> Fit {
        let Self { a, z, left, right, .. } = *self;
        let cover = |d: f64, x: f64| {
            let p = self.place(c, d, x, self.y);
            ground(p.x, p.z) - p.y
        };
        if self.under {
            let free = |over: f64| over < -0.05 || over > ROOM + 0.05;
            let fits = [0., 0.25, 0.5, 0.75, 1.]
                .into_iter()
                .all(|t| [left, (left + right) / 2., right].into_iter().all(|x| free(cover(a + (z + 1.7 - a) * t, x))));
            return Fit { climb: if fits { 0. } else { -1. }, tall: self.tall };
        }
        let (mut least, mut exits, mut upper) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
        for i in js::range_to(0., 6.) {
            for x in [left, (left + right) / 2., right] {
                least = js::min(least, cover(a + (z - a) * i / 6., x));
            }
        }
        // A second storey needs its own cover, or the plain ceiling goes on.
        if self.tall.is_some() {
            let loft = self.loft();
            for i in js::range_to(0., 4.) {
                for x in [left, right] {
                    upper = js::min(upper, cover(loft - LEDGE + (z - loft + LEDGE) * i / 4., x));
                }
            }
        }
        let low = upper < ROOM + self.tall.unwrap_or(0.) + 0.45;
        for x in self.mouths {
            exits = js::min(exits, cover(z + 5., x));
        }
        // An unknown height counts as too low.
        let clear = exits > ROOM + 0.45;
        let climb = if least < ROOM + 0.45 || !clear { -1. } else { js::min(13., js::floor((exits - 2.95) / RISER)) };
        Fit { climb, tall: self.tall.filter(|_| !low) }
    }
    /// Whether the hall lies under the street all along.
    pub fn buried(&self, c: &Course, ground: impl Fn(f64, f64) -> f64) -> bool {
        self.fit.get_or_init(|| self.measure(c, ground)).climb >= 0.
    }
    /// Length of the stairs of an exit, with the landing behind them.
    pub fn mouth_run(&self) -> f64 {
        0.6 + self.climb() * 0.3 + 1.1
    }
}
/// Clear width and height of the doors at the top of outside stairs.
pub fn door_span(f: &Flight) -> [f64; 2] {
    [f.x - f.width / 2., f.x + f.width / 2.]
}
pub const DOOR_HEAD: f64 = 2.46;

/// By platform index: the web keys a `WeakMap` with the platform object.
#[derive(Default)]
struct Halls(RwLock<HashMap<usize, Arc<Hall>>>);
fn halls(c: &Course) -> Arc<Halls> {
    c.memo.get(Halls::default)
}
pub fn station_hall(c: &Course, st: &Platform) -> Option<Arc<Hall>> {
    halls(c).0.read().unwrap().get(&st.index).cloned()
}

/// Treads from the platform to its ceiling, and to the hall above that.
pub fn flight(d: f64, x: f64, width: f64, rise: f64) -> Flight {
    let low = js::ceil(rise / RISER);
    Flight {
        d,
        x,
        width,
        low,
        count: low + 3.,
    }
}
pub fn keep_hall(c: &Course, st: &Platform, hall: Hall) -> Arc<Hall> {
    let hall = Arc::new(hall);
    halls(c).0.write().unwrap().insert(st.index, hall.clone());
    hall
}
/// The opening of a bank of stairs with escalators behind the landing.
#[derive(Clone, Copy, Debug)]
pub struct Bank {
    pub from: f64,
    pub moving: [f64; 2],
}
#[allow(clippy::too_many_arguments)]
pub fn plan_hall(
    c: &Course, st: &Platform, f: f64, ceiling: f64, left: f64, right: f64, flights: Vec<Flight>, bank: Option<Bank>, tall: Option<f64>,
) -> Arc<Hall> {
    let Flight { d, count, .. } = flights[0];
    let moving = bank.map(|b| b.moving);
    let end = d + (count - 0.5) * TREAD;
    // Keep two metres and more over the lower treads.
    let start = bank.map_or_else(|| d + js::max(0., (ceiling - f - 2.9) / RISER) * TREAD, |b| b.from);
    let gate = moving.map_or(end, |m| m[1]) + PAID;
    let off = js::min(4.1, (right - left) * 0.24);
    let mid = (left + right) / 2.;
    let hall = Hall {
        y: f + count * RISER,
        a: start - BACK,
        gate,
        z: gate + FREE,
        left,
        right,
        flights,
        well: [start, end],
        moving,
        mouths: [mid - off, mid + off],
        tall,
        ..Hall::default()
    };
    keep_hall(c, st, hall)
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Pattern {
    /// Cross bands.
    #[default]
    Cross,
    /// Bands both ways.
    Grid,
    /// A chequerboard.
    Check,
    /// Small groups of dark slabs far apart.
    Patch,
    /// Short dark dashes.
    Dash,
    /// Longer dark strips that lie both ways.
    Strips,
    /// Loose dark stones.
    Scatter,
    /// No inlay at all.
    Plain,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Lights {
    /// Square panels.
    Panel,
    /// Tubes along the hall.
    Along,
    /// Unbroken rows of them.
    Line,
    /// Downlights.
    Spot,
}
/// Fare gates where they differ from those of the operator.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Gates {
    Arms,
    Steel,
}
/// An upper floor that looks down into the high part over a railing.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Gallery {
    Glass,
    Bars,
}
/// Shape of the columns where they differ from the platform's.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Column {
    Round,
    Square,
    None,
}
/// Depth of the upper floor behind its railing.
const LEDGE: f64 = 3.4;
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(default)]
struct Paints {
    pattern: Pattern,
    lights: Option<Lights>,
    /// A round bench hugs a column.
    bench: bool,
    /// Matt tiles of 0.4 m instead of polished slabs.
    tiled: bool,
    tall: Option<f64>,
    column: Option<Column>,
    /// Facing of the columns.
    shell: Option<Clad>,
    /// One large feature in the ceiling of the open area.
    crown: Option<Crown>,
    gates: Option<Gates>,
    /// Large wall panels where the platform has tiles.
    cladding: Option<Wall>,
    gallery: Option<Gallery>,
    #[serde(skip)]
    shades: Shades,
    /// Hoops round every column: height above the floor, depth and colour.
    #[serde(skip)]
    hoops: &'static [(f64, f64, u32)],
    /// No booth stands beside the gates.
    #[serde(skip)]
    open: bool,
    /// No coloured stripe along the walls.
    #[serde(skip)]
    bare: bool,
}
#[derive(Clone, Copy, Default)]
struct Shades {
    wall: Option<u32>,
    floor: Option<u32>,
    inlay: Option<u32>,
    post: Option<u32>,
    /// Every other column.
    mate: Option<u32>,
    stripe: Option<u32>,
    ceiling: Option<u32>,
    booth: Option<u32>,
    door: Option<u32>,
    /// Stone along the foot of the walls and columns.
    dado: Option<u32>,
    /// Tall panel beside the way down.
    guide: Option<u32>,
    /// Sill of a square ticket office.
    counter: Option<u32>,
    /// Frames of the windows.
    frame: Option<u32>,
    /// Columns dressed as trees.
    tree: Option<u32>,
    /// Coloured bands across the ceiling through the rows of columns.
    lattice: Option<u32>,
    crown: Option<u32>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row<'a> {
    route: &'a str,
    ids: Vec<&'a str>,
    band: Option<&'a str>,
    #[serde(flatten)]
    paint: Paints,
    wall: Option<&'a str>,
    floor: Option<&'a str>,
    inlay: Option<&'a str>,
    post: Option<&'a str>,
    mate: Option<&'a str>,
    stripe: Option<&'a str>,
    ceiling: Option<&'a str>,
    booth: Option<&'a str>,
    door: Option<&'a str>,
    dado: Option<&'a str>,
    guide: Option<&'a str>,
    counter: Option<&'a str>,
    frame: Option<&'a str>,
    tree: Option<&'a str>,
    #[serde(default)]
    hoops: Vec<(f64, f64, &'a str)>,
    lattice: Option<&'a str>,
    crown_color: Option<&'a str>,
}
static PAINTS: LazyLock<HashMap<(&str, &str), Paints>> = LazyLock::new(|| {
    let rows: Vec<Row<'static>> = serde_json::from_str(include_str!("../../../../../src/seoul/concourse.json")).unwrap();
    let color = |s: Option<&str>| s.and_then(|s| s.strip_prefix('#')).map(|s| u32::from_str_radix(s, 16).unwrap());
    let mut paints = HashMap::new();
    for row in rows {
        let shades = Shades {
            wall: color(row.wall),
            floor: color(row.floor),
            inlay: color(row.inlay),
            post: color(row.post),
            mate: color(row.mate),
            stripe: color(row.stripe),
            ceiling: color(row.ceiling),
            booth: color(row.booth),
            door: color(row.door),
            dado: color(row.dado),
            guide: color(row.guide),
            counter: color(row.counter),
            frame: color(row.frame),
            tree: color(row.tree),
            lattice: color(row.lattice),
            crown: color(row.crown_color),
        };
        let hoops = row.hoops.iter().map(|&(at, deep, c)| (at, deep, color(Some(c)).unwrap())).collect::<Vec<_>>().leak();
        let paint = Paints { shades, hoops, open: row.booth == Some("none"), bare: row.band == Some("none"), ..row.paint };
        for id in row.ids {
            paints.insert((row.route, id), paint);
        }
    }
    paints
});
/// Lines that share a prefix share a row, as `K5` and `K5M`.
fn paint(route: &str, id: &str) -> Option<Paints> {
    PAINTS.get(&(route.get(..2).unwrap_or(route), id)).copied()
}
/// Extra height of a hall outside its gates.
pub fn hall_rise(route: &str, id: &str) -> Option<f64> {
    paint(route, id)?.tall
}
/// Halls above the street nobody has described yet.
fn bare_hall() -> Paints {
    Paints {
        pattern: Pattern::Plain,
        open: true,
        bare: true,
        lights: Some(Lights::Panel),
        shades: Shades { floor: Some(0xbab8b2), ..Shades::default() },
        ..Paints::default()
    }
}
/// Ceilings are lit by the floor, which turns them brown. Photographs show
/// them nearly as pale as the walls.
fn pale(ceiling: u32) -> Color {
    let mut c = color(ceiling);
    let g = (c.r + c.g + c.b) / 3.;
    *c.lerp(rgb(g, g, g), 0.35).multiply(rgb(0.92, 0.98, 1.12))
}

pub struct Dress {
    pub finish: Finish,
    pub wall: u32,
    pub post: u32,
    pub ceiling: u32,
    pub floor: u32,
    pub line: u32,
    pub round: bool,
}

fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn write(p: &Pen, text: &str, x: f64, y: f64, size: f64, width: f64, color: &str, weight: u16) {
    p.set_fill_style(css(color));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), weight, size));
    p.fill_text(text, x, y, Some(width));
}
fn arrow(p: &Pen, x: f64, y: f64, r: f64, turn: f64, color: &str) {
    p.save();
    p.translate(x, y);
    p.rotate(turn);
    p.set_stroke_style(css(color));
    p.set_line_width(r * 0.3);
    p.begin_path();
    p.move_to(0., r);
    p.line_to(0., -r * 0.8);
    p.move_to(-r * 0.72, -r * 0.12);
    p.line_to(0., -r * 0.86);
    p.line_to(r * 0.72, -r * 0.12);
    p.stroke();
    p.restore();
}
fn disc(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
/// Exits of a station, in the order of their numbers.
pub fn exit_numbers(c: &Course, st: &Platform) -> Vec<&'static str> {
    let p = c.frame(st.d);
    // `parseFloat`: a side exit such as 3-1 counts as its main number.
    let number = |exit: &str| -> Option<u32> { exit.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok() };
    let mut list: Vec<&str> = vec![];
    for e in entrances() {
        let near = (e.x - p.x) * (e.x - p.x) + (e.z - p.z) * (e.z - p.z) < 250000.;
        if e.station == st.stop.name && near && number(e.exit).is_some() && !list.contains(&e.exit) {
            list.push(e.exit);
        }
    }
    list.sort_by_key(|e| number(e));
    list.truncate(12);
    list
}
struct Prints {
    tracks: Mat,
    gates: Mat,
    out: Mat,
    booth: Mat,
    machine: Mat,
    office: Mat,
    guide: Option<Mat>,
}
/// `turn` is set in a hall that lies towards the start of the line.
fn hall_signs(b: &Batch, st: &Platform, tint: Option<u32>, turn: bool) -> Prints {
    const INK: &str = "#1c2024";
    let c = &*b.course;
    let line = &c.line;
    let (route, code) = (&*line.code, &*st.stop.code);
    let id = format!("Hall {} {} {}", route, code, js::string(c.dir));
    let color = &*line.color;
    let number = route.strip_prefix('K').and_then(|n| n.get(..1)).filter(|n| matches!(n.as_bytes()[0], b'1'..=b'9'));
    let short: String = line.name.chars().take(2).collect();
    let (short, size) = number.map_or((&*short, 26.), |n| (n, 54.));
    let sign = |name: &str, w: f64, h: f64, draw: &dyn Fn(&Pen)| {
        let key = mat(name);
        if !b.kit.has(key) {
            b.kit.sign(name, &Arc::new(canvas_map(w, h, |p, _, _| draw(p))), 1.05);
        }
        b.own_sign(key);
        key
    };
    let mut ends = [&*line.stops[0].name, &*line.stops[line.stops.len() - 1].name];
    if turn {
        ends.reverse();
    }
    // Korail prints the whole beam navy, the number in a disc of the line colour.
    let rail = is_korail(line, code, st.outside);
    // Line 9 hangs charcoal beams with white lettering, and yellow for the way
    // out: photographs 30247, 32379, 27494 and 24128.
    // So do the extensions of Lines 7 and 8 (25222, 41502, 18674, 18662), but
    // the way out keeps a yellow field there. The first sections of both lines
    // hang white boards with a panel in the line colour (25211, 25403, 26823).
    let seven = route.starts_with("K7");
    let eight = route.starts_with("K8");
    let old = seven && code < "751" || eight && code >= "810";
    let late = !old && (seven || eight) || charcoal_boards(route, code);
    let shade = if seven {
        "#647a3c"
    } else if old {
        "#bf3f78"
    } else {
        color
    };
    // The Gimpo Goldline has black beams (32860, 32876), and
    // so has the airport railway below ground (24863, 43722).
    let black = match route {
        "Km" => Some("#232326"),
        "Ke" => Some("#2b2d33"),
        _ if route.starts_with("K9") => Some("#403e3d"),
        _ => None,
    };
    // The U Line hangs amber boards throughout (31117, 44756, 43868).
    let amber = route.starts_with("Kj");
    let nine = black.is_some();
    let beam = black.unwrap_or(if amber {
        "#e08a22"
    } else if rail {
        "#263f80"
    } else if late {
        "#34363b"
    } else {
        color
    });
    let plain = beam == color;
    let red = route == "Kg";
    let circle = |p: &Pen, x: f64, r: f64| {
        p.begin_path();
        p.arc(x, 48., r, 0., PI * 2.);
        p.stroke();
    };
    let tracks = sign(&format!("{id} tracks"), 1536., 96., &|p| {
        if red {
            // One dark board with the line's name in a red disc at both ends.
            rect(p, "#26272b", 0., 0., 1536., 96.);
            write(p, "타는 곳", 690., 48., 62., 240., "#fff", 700);
            write(p, "Tracks", 890., 48., 34., 130., "#fff", 500);
            for (end, s) in ends.iter().zip([-1., 1.]) {
                disc(p, "#d4232f", 768. + s * 560., 48., 38.);
                write(p, "신분당", 768. + s * 560., 50., 26., 66., "#fff", 700);
                write(p, end, 768. + s * 400., 48., 48., 230., "#fff", 700);
                arrow(p, 768. + s * 690., 48., 30., PI, "#fff");
            }
        } else if old {
            rect(p, "#f1f1ec", 0., 0., 1536., 96.);
            write(p, "타는 곳", 690., 48., 66., 250., INK, 700);
            write(p, "Tracks", 900., 48., 36., 140., INK, 500);
            for (end, s) in ends.iter().zip([-1., 1.]) {
                let x = 768. + s * 445.;
                rect(p, shade, x - 190., 0., 380., 96.);
                write(p, end, x - s * 50., 50., 50., 230., "#fff", 700);
                p.set_stroke_style(css("#fff"));
                p.set_line_width(5.);
                circle(p, x + s * 130., 34.);
                write(p, number.unwrap_or(""), x + s * 130., 50., 48., 50., "#fff", 700);
                arrow(p, 768. + s * 700., 48., 34., PI, INK);
            }
        } else {
            rect(p, beam, 0., 0., 1536., 96.);
            if plain {
                rect(p, "#f7f7f3", 560., 0., 416., 96.);
            }
            let ink = if plain { INK } else { "#fff" };
            write(p, "타는 곳", 700., 48., 62., 240., ink, 700);
            write(p, "Tracks", 898., 48., 34., 130., ink, 500);
            for (end, (x, s)) in ends.iter().zip([(270., -1.), (1266., 1.)]) {
                write(p, end, x, 48., 50., 300., "#fff", 700);
                let o = x + s * (-215.);
                let fill = if plain {
                    "#fff"
                } else if late {
                    shade
                } else {
                    color
                };
                disc(p, fill, o, 48., 36.);
                write(p, short, o, 50., size, 58., if plain { color } else { "#fff" }, 700);
                arrow(p, x + s * 215., 48., 30., PI, "#fff");
            }
        }
    });
    // Over the gates the arrival display fills the middle of the board, so the
    // words stand on either side of it. The display scales with the board.
    let gates = sign(&format!("{id} gates"), 1536., 96., &|p| {
        rect(p, if red { "#26272b" } else { beam }, 0., 0., 1536., 96.);
        for (end, s) in ends.iter().zip([-1., 1.]) {
            let at = |u: f64| 768. + s * u;
            let fill = if red {
                "#d4232f"
            } else if plain {
                "#fff"
            } else {
                color
            };
            disc(p, fill, at(716.), 48., 37.);
            if red {
                write(p, "신분당", at(716.), 50., 25., 64., "#fff", 700);
            } else {
                write(p, short, at(716.), 50., size, 58., if plain { color } else { "#fff" }, 700);
            }
            write(p, end, at(565.), 48., 48., 200., "#fff", 700);
            write(p, "타는 곳", at(383.), 36., 36., 140., "#fff", 700);
            write(p, "Tracks", at(383.), 71., 22., 120., "#fff", 500);
            arrow(p, at(272.), 48., 28., PI, "#fff");
        }
    });
    let list = exit_numbers(c, st);
    let out = sign(&format!("{id} out"), 1024., 96., &|p| {
        let ink = if nine { "#ffc91c" } else { INK };
        let dark = nine || late || amber;
        rect(p, if nine || amber { beam } else { "#ffc91c" }, 0., 0., 430., 96.);
        rect(p, if dark { beam } else { "#f7f7f3" }, 430., 0., 594., 96.);
        write(p, "나가는 곳", 150., 48., 58., 240., ink, 700);
        write(p, "Way Out", 342., 48., 34., 140., ink, 500);
        let pitch = js::min(72., 470. / js::max(1., list.len() as f64));
        for (i, e) in list.iter().enumerate() {
            let x = 476. + pitch * i as f64;
            if dark {
                rect(p, "#ffc91c", x - pitch * 0.41, 18., pitch * 0.82, 60.);
            } else {
                p.set_stroke_style(css(ink));
                p.set_line_width(3.);
                p.stroke_rect(x - pitch * 0.41, 18., pitch * 0.82, 60.);
            }
            write(p, e, x, 50., pitch * 0.66, pitch * 0.74, INK, 700);
        }
        arrow(p, 984., 48., 30., 0., if dark { "#fff" } else { ink });
    });
    let booth = sign(&format!("{id} booth"), 512., 64., &|p| {
        rect(p, "#f4f4f1", 0., 0., 512., 64.);
        disc(p, "#2b4f9e", 120., 32., 24.);
        write(p, "i", 120., 33., 38., 20., "#fff", 700);
        write(p, &format!("{}  안내", st.stop.name), 290., 33., 38., 280., "#23303c", 700);
    });
    // Printed once for all stations.
    let mut machine = sign("Hall ticket machine", 256., 512., &|p| {
        rect(p, "#c9cdcf", 0., 0., 256., 512.);
        rect(p, "#2456a6", 0., 0., 256., 64.);
        write(p, "교통카드 발매·충전", 128., 33., 25., 236., "#fff", 700);
        rect(p, "#10202c", 28., 86., 200., 140.);
        rect(p, "#3f8fd0", 36., 94., 184., 124.);
        for i in 0..6 {
            let color = if i % 3 == 1 { "#f2c94a" } else { "#eef4f8" };
            rect(p, color, 44. + (i % 3 * 58) as f64, 104. + (i / 3 * 56) as f64, 50., 46.);
        }
        rect(p, "#5b6469", 30., 250., 92., 16.);
        rect(p, "#5b6469", 30., 284., 92., 16.);
        rect(p, "#d9443a", 150., 246., 74., 58.);
        rect(p, "#22282c", 158., 254., 58., 42.);
        rect(p, "#6d767b", 28., 340., 200., 72.);
        rect(p, "#2a3135", 40., 352., 176., 48.);
        rect(p, "#a4abaf", 0., 440., 256., 72.);
    });
    if route.starts_with("K9") {
        machine = sign("Hall ticket machine nine", 256., 512., &|p| {
            // Grey cabinets let into the wall, with a dark head: photograph 39257.
            rect(p, "#a5a8a9", 0., 0., 256., 512.);
            rect(p, "#26282b", 0., 0., 256., 58.);
            write(p, "교통카드 판매·충전", 128., 30., 25., 236., "#f4f4f0", 700);
            rect(p, "#1a1d20", 14., 72., 150., 122.);
            rect(p, "#dfe6ea", 20., 78., 138., 110.);
            for i in 0..4 {
                let color = if i == 1 { "#f0b93a" } else { "#5d9ed2" };
                rect(p, color, (28 + i % 2 * 66) as f64, (102 + i / 2 * 44) as f64, 58., 36.);
            }
            for (color, x, y, w, h) in [
                ("#e9e2c8", 176., 72., 66., 60.),
                ("#d6503c", 180., 144., 58., 20.),
                ("#2a2d30", 180., 172., 58., 24.),
                ("#8b8f91", 0., 208., 256., 5.),
                ("#2a2d30", 28., 226., 86., 40.),
                ("#2a2d30", 146., 226., 86., 16.),
                ("#46b45a", 146., 250., 30., 14.),
                ("#f1ead2", 22., 286., 92., 86.),
                ("#f1ead2", 142., 286., 92., 86.),
                ("#c9a13c", 22., 286., 92., 16.),
                ("#c9a13c", 142., 286., 92., 16.),
                ("#54585a", 40., 392., 176., 46.),
                ("#8b8f91", 0., 452., 256., 60.),
            ] {
                rect(p, color, x, y, w, h);
            }
        });
    }
    let office = sign("Hall office", 256., 64., &|p| {
        rect(p, "#7d868b", 0., 0., 256., 64.);
        disc(p, "#23303c", 38., 32., 20.);
        write(p, "i", 38., 33., 30., 16., "#fff", 700);
        write(p, "고객안전실", 156., 33., 34., 170., "#fff", 700);
    });
    // Tall panel beside the way down, as on Incheon Line 2 (33071, 33068, 33041).
    let guide = tint.map(|tint| {
        sign(&format!("Hall guide {} {}", route, js::string(c.dir)), 256., 1024., &|p| {
            rect(p, &format!("#{tint:06x}"), 0., 0., 256., 1024.);
            arrow(p, 72., 92., 44., PI * 1.25, "#fff");
            p.set_fill_style(css("#fff"));
            p.begin_path();
            p.move_to(136., 132.);
            for i in js::range(0., 4.) {
                p.line_to(136. + i * 22., 132. - i * 21.);
                p.line_to(136. + i * 22., 111. - i * 21.);
            }
            p.line_to(224., 48.);
            p.line_to(224., 132.);
            p.fill();
            write(p, "타는 곳", 128., 214., 62., 214., "#fff", 700);
            write(p, "Tracks", 128., 274., 36., 200., "#fff", 500);
            rect(p, "#fff", 28., 330., 200., 4.);
            for (i, end) in ends.iter().enumerate() {
                write(p, end, 128., (392 + i * 66) as f64, 42., 206., "#fff", 700);
            }
        })
    });
    Prints { tracks, gates, out, booth, machine, office, guide }
}

/// One Line 9 housing. The first stage has grey bodies with raked ends and a
/// pale disc on each side (photographs 32396, 32383, 50858); Sinbanghwa and the
/// later stages have boxes edged in champagne with a dark pane (32424, 24128,
/// 32316). `open` tells which end shows the green arrow.
fn nine_gate(b: &Batch, g: f64, x: f64, y: f64, late: bool, open: impl Fn(f64) -> bool) {
    let w = 0.14;
    let (side, edge, sheet) = if late { (0xd3d2cd, 0xcfc5a8, Mat::BASE) } else { (0xc2c4c4, 0xb4b7b8, Mat::STEEL) };
    let line: [[f64; 2]; 6] = if late {
        [[-0.72, 0.03], [-0.72, 0.93], [-0.64, 1.], [0.64, 1.], [0.72, 0.93], [0.72, 0.03]]
    } else {
        [[-0.64, 0.03], [-0.7, 0.72], [-0.42, 1.], [0.42, 1.], [0.7, 0.72], [0.64, 0.03]]
    };
    let at = |[t, h]: [f64; 2], o: f64| b.coord(g + t, x + o * w, y + h);
    for o in [-1., 1.] {
        b.quad(Mat::BASE, at(line[0], o), at(line[5], o), at(line[4], o), at(line[1], o), side, 1.);
        b.quad(Mat::BASE, at(line[1], o), at(line[4], o), at(line[3], o), at(line[2], o), if late { edge } else { side }, 1.);
        if late {
            for s in [-1., 1.] {
                b.box_(Mat::RUBBER, g + s * 0.36, x + o * (w + 0.004), y + 0.62, 0.008, 0.27, 0.3, 0x2b2f34);
                b.box_(Mat::PAINT, g + s * 0.69, x + o * (w + 0.003), y + 0.48, 0.008, 0.9, 0.055, edge);
            }
        } else {
            for (r, h, c) in [(0.12, 0.01, 0xd8cba6), (0.075, 0.016, 0x8b8d8e)] {
                b.rod(Mat::PAINT, b.coord(g, x + o * w, y + 0.62), b.coord(g, x + o * (w + h), y + 0.62), r, c, 0.);
            }
        }
    }
    for pair in line.windows(2) {
        b.quad(sheet, at(pair[0], -1.), at(pair[0], 1.), at(pair[1], 1.), at(pair[1], -1.), edge, 1.);
    }
    for s in [-1., 1.] {
        let (t, h) = if late { (0.727, 0.66) } else { (0.695, 0.58) };
        b.box_(Mat::RUBBER, g + s * t, x, y + h, 0.13, 0.2, 0.012, 0x15191b);
        let (lamp, color) = if open(s) { (Mat::LIGHT, 0x35e070) } else { (Mat::RED, 0xffffff) };
        b.box_(lamp, g + s * (t + 0.008), x, y + h, 0.075, 0.075, 0.008, color);
        // Card reader on the top, under a small pale plate.
        let (top, lean) = if late { (1.006, 0.) } else { (0.945, -s * 0.785) };
        b.box_r(Mat::RUBBER, g + s * 0.5, x, y + top, 0.2, 0.014, 0.16, 0x20262a, 0., lean, 0.);
        b.box_(Mat::PAINT, g + s * 0.3, x, y + 1.03, 0.13, 0.06, 0.09, if late { 0xd8b338 } else { 0xd9b07c });
    }
}
/// How the gates of a hall differ from the common ones.
struct Lane {
    /// Three arms instead of flaps.
    arms: bool,
    line: u32,
    /// No way beside the gates is left for a booth.
    closed: bool,
    /// Later stages of Line 9.
    late: bool,
    /// Blue ends and rails of Korail.
    rail: bool,
}
/// Fare gates, 1.25 m long. Old lines turn three arms, newer ones have
/// flaps that stand open. Nobody has to pay, so arms do not block the way.
/// Returns the ends of the row across the hall.
fn gates(b: &Batch, hall: &Hall, Lane { arms, line, closed, late, rail }: Lane) -> [f64; 2] {
    const STEEL: u32 = 0xb4b9ba;
    // Line 6 has orange end panels with a grab rail that rises from them
    // (photographs 27386, 24850), lines 5 and 7 red panels on plain steel (23435, 25212).
    // Line 7 has olive end panels and caps by now (25218, 25907, 25222, 41502).
    // The Byeollae extension leaves the steel plain (18674, 18662).
    let c = &*b.course;
    let code = c.line.code.get(..2).unwrap_or(&c.line.code);
    let plain = code == "K8" && &*c.nearest(hall.track_d(hall.gate)).stop.code < "810";
    let (orange, olive, lime, dark, gold) = (code == "K6", code == "K7", code == "Kl", code == "Kg", code == "Km");
    let azure = code == "Kj";
    let red = matches!(code, "K5" | "K8") && !plain;
    let nine = code == "K9";
    const SHELL: u32 = 0xd98a35;
    // Korail has blue ends and caps with a tall blue rail over the entry
    // (photographs 18870, 31402, 25605, 31435, 23899, 18893). Yadang has the
    // plain steel ones without a rail (33096, 25431), and some stations of
    // Line 1 have silver ones with arms ("gates" in concourse.json).
    const BLUE: u32 = 0x4a76b8;
    const BRONZE: u32 = 0x7a6236;
    let &Hall { y, gate: g, left, right, .. } = hall;
    let pitch = 0.92;
    let wide = 1.36;
    let from = left + 1.5;
    let to = right - 4.6;
    let lanes = js::max(2., js::min(if azure { 4. } else { 9. }, js::floor((to - from - wide) / pitch)));
    let total = lanes * pitch + wide;
    let x0 = (from + to) / 2. - total / 2.;
    let mut posts: Vec<f64> = js::range(0., lanes + 1.).map(|i| x0 + i * pitch).collect();
    posts.push(x0 + total);
    for (i, &x) in posts.iter().enumerate() {
        let end = i == posts.len() - 1;
        // Green arrow for the way through, red for the other.
        let open = |s: f64| end || if i % 3 == 0 { s < 0. } else { s > 0. };
        let signal = |d: f64, h: f64, s: f64| {
            let (lamp, color) = if open(s) { (Mat::LIGHT, 0x35e070) } else { (Mat::RED, 0xffffff) };
            b.box_(lamp, d, x, y + h, 0.075, 0.075, 0.008, color);
        };
        if nine {
            nine_gate(b, g, x, y, late, open);
        }
        for s in [-1., 1.].into_iter().filter(|_| !nine) {
            b.box_(Mat::STEEL, g + s * 0.46, x, y + 0.49, 0.27, 0.98, 0.32, STEEL);
            b.box_(Mat::RUBBER, g + s * 0.622, x, y + 0.8, 0.15, 0.25, 0.012, 0x15191b);
            signal(g + s * 0.631, 0.81, s);
            b.box_(Mat::STEEL, g + s * 0.36, x, y + 0.12, 0.275, 0.24, 0.5, 0x90979a);
            if orange {
                for o in [-1., 1.] {
                    b.box_(Mat::PAINT, g + s * 0.605, x + o * 0.105, y + 0.57, 0.062, 0.78, 0.06, SHELL);
                }
                b.box_(Mat::PAINT, g + s * 0.615, x, y + 1., 0.28, 0.05, 0.12, SHELL);
                b.box_(Mat::PAINT, g + s * 0.615, x, y + 0.2, 0.285, 0.09, 0.06, SHELL);
                // The rail starts at one side of the housing and leans inwards.
                b.rod(Mat::PAINT, b.coord(g + s * 0.6, x - 0.1, y + 1.), b.coord(g + s * 0.5, x - 0.1, y + 1.33), 0.024, SHELL, 0.);
            }
            // Lime end panels under dark rounded tops on the Ui line (23931, 32956).
            // A pale blue band and a rounded blue panel on the U Line (31117, 44756).
            if azure {
                b.box_(Mat::PAINT, g + s * 0.36, x, y + 0.93, 0.285, 0.06, 0.55, 0x5b9ad6);
                b.box_(Mat::PAINT, g + s * 0.34, x, y + 0.68, 0.262, 0.3, 0.26, 0x4f8fd0);
            }
            if lime {
                b.box_(Mat::PAINT, g + s * 0.6, x, y + 0.5, 0.05, 0.98, 0.325, 0xa3c62f);
                b.box_(Mat::RUBBER, g + s * 0.42, x, y + 1.01, 0.4, 0.06, 0.3, 0x2a2d2f);
            }
            // Bronze ends on the wide gate and a bronze handle over every housing of
            // the Gimpo Goldline, 32860 and 43659.
            if gold {
                if i + 2 >= posts.len() {
                    b.box_(Mat::PAINT, g + s * 0.6, x, y + 0.34, 0.33, 0.62, 0.06, 0x86692f);
                }
                b.rod(Mat::PAINT, b.coord(g + s * 0.42, x, y + 1.), b.coord(g + s * 0.34, x, y + 1.24), 0.022, BRONZE, 0.);
            }
            // Black ends with red edges and a black top on the Shinbundang line (41850, 25887).
            if dark {
                b.box_(Mat::RUBBER, g + s * 0.6, x, y + 0.5, 0.28, 1., 0.33, 0x1d1f22);
                b.box_(Mat::RUBBER, g + s * 0.3, x, y + 1.01, 0.3, 0.05, 0.62, 0x1d1f22);
                for o in [-1., 1.] {
                    b.box_(Mat::PAINT, g + s * 0.766, x + o * 0.128, y + 0.5, 0.014, 0.94, 0.006, 0xc22a33);
                }
                signal(g + s * 0.77, 0.84, s);
            }
            if olive {
                b.box_(Mat::PAINT, g + s * 0.6, x, y + 0.46, 0.285, 0.88, 0.05, 0x66763a);
                b.box_(Mat::PAINT, g + s * 0.52, x, y + 1.035, 0.29, 0.03, 0.24, 0x66763a);
                b.box_(Mat::RUBBER, g + s * 0.627, x, y + 0.8, 0.19, 0.27, 0.012, 0x15191b);
                signal(g + s * 0.635, 0.81, s);
            }
            if rail {
                b.box_(Mat::PAINT, g + s * 0.6, x, y + 0.49, 0.285, 0.98, 0.05, BLUE);
                b.box_(Mat::RUBBER, g + s * 0.627, x, y + 0.8, 0.15, 0.25, 0.012, 0x15191b);
                signal(g + s * 0.635, 0.81, s);
                b.box_(Mat::PAINT, g + s * 0.33, x, y + 1.03, 0.3, 0.035, 0.6, BLUE);
                let (p, q) = if s > 0. { (0.5, 0.42) } else { (-0.28, -0.2) };
                for o in [-0.11, 0.11] {
                    b.rod(Mat::PAINT, b.coord(g + p, x + o, y + 1.03), b.coord(g + q, x + o, y + 1.3), 0.02, BLUE, 0.);
                }
            }
            if red {
                for o in [-1., 1.] {
                    b.box_(Mat::PAINT, g + s * 0.42, x + o * 0.139, y + 0.72, 0.008, 0.2, 0.26, 0x8f2f2c);
                }
            }
        }
        if gold {
            b.box_(Mat::PAINT, g, x, y + 1.24, 0.05, 0.04, 0.72, BRONZE);
        }
        if rail {
            for o in [-0.11, 0.11] {
                b.rod(Mat::PAINT, b.coord(g - 0.2, x + o, y + 1.3), b.coord(g + 0.42, x + o, y + 1.3), 0.02, BLUE, 0.);
            }
        }
        if orange {
            b.box_(Mat::PAINT, g, x - 0.1, y + 1.33, 0.05, 0.035, 1.02, SHELL);
        }
        if !nine {
            b.box_(Mat::STEEL, g, x, y + 0.72, 0.25, 0.42, 0.68, STEEL);
            b.box_(Mat::STEEL, g, x, y + 1., 0.29, 0.055, 1.27, 0xd4d7d6);
            b.box_(Mat::RUBBER, g + 0.3, x, y + 1.031, 0.2, 0.012, 0.3, 0x20262a);
        }
        if end {
            continue;
        }
        let last = i as f64 == lanes;
        let gap = if last { wide } else { pitch };
        if last || !arms {
            // Low flaps folded back against the housings.
            // They stay inside the housing on Line 9.
            for o in [0.17, gap - 0.17].into_iter().filter(|_| !nine) {
                b.box_(GATE_ARM, g, x + o, y + 0.74, 0.022, 0.44, 0.3, if last && !gold { 0x2f6fb0 } else { 0x31383c });
            }
            continue;
        }
        let hub = b.coord(g + 0.05, x + 0.15, y + 0.78);
        for (dx, dy, dz) in [(0.52, 0.02, 0.), (0.2, -0.36, -0.26), (0.16, -0.3, 0.3)] {
            b.rod(GATE_ARM, hub, b.coord(g + 0.05 + dz, x + 0.15 + dx, y + 0.78 + dy), 0.02, line, 0.);
        }
    }
    // Bent tube barriers with glass close the rest of the line.
    let fence = |u: f64, v: f64| {
        if v - u < 0.35 {
            return;
        }
        let n = js::max(1., js::round((v - u) / 1.35));
        let l = (v - u) / n;
        for i in js::range(0., n) {
            let m = u + (i + 0.5) * l;
            let w = l - 0.09;
            for s in [-1., 1.] {
                b.pole(Mat::STEEL, g, m + s * w / 2., y + 0.54, 0.024, 1.08, 0xc3c8c9);
            }
            b.box_(Mat::STEEL, g, m, y + 1.08, w, 0.045, 0.045, 0xc3c8c9);
            b.box_(Mat::STEEL, g, m, y + 0.2, w, 0.035, 0.035, 0xc3c8c9);
            b.box_(Mat::GLASS, g, m, y + 0.62, w - 0.14, 0.7, 0.014, 0xa9d3cd);
        }
    };
    fence(left + 0.06, posts[0] - 0.17);
    fence(posts[posts.len() - 1] + 0.17, if closed { right - 0.06 } else { right - 3.62 });
    if !closed {
        fence(right - 0.72, right - 0.06);
    }
    [x0, x0 + total]
}
/// Round glass booth on a brown base, beside the gates.
fn booth(b: &Batch, hall: &Hall, color: u32, print: Mat) {
    let &Hall { y, gate: d, right, .. } = hall;
    let x = right - 2.15;
    let r = 1.36;
    b.pole(Mat::PAINT, d, x, y + 0.06, r + 0.12, 0.12, 0xf0f0ec);
    b.pole(Mat::PAINT, d, x, y + 0.56, r, 0.9, color);
    b.pole(Mat::PAINT, d, x, y + 1.03, r + 0.05, 0.06, 0xf0f0ec);
    b.pole(Mat::GLASS, d, x, y + 1.62, r - 0.03, 1.12, 0xbfd9da);
    b.pole(Mat::PAINT, d, x, y + 2.3, r + 0.1, 0.28, 0xf0f0ec);
    for i in js::range(0., 8.) {
        let t = PI * (i + 0.5) / 4.;
        b.pole(Mat::STEEL, d + js::cos(t) * r, x + js::sin(t) * r, y + 1.62, 0.022, 1.12, 0xbfc5c6);
    }
    for yaw in [PI, 0.] {
        b.wrap(print, d, x, y + 2.3, r + 0.108, 0.27, yaw, WHITE);
    }
    b.box_(Mat::PAINT, d, x, y + 1.1, 1.4, 0.05, 0.6, 0x9a8068);
    b.face(Mat::SHADOW, d, x, y + 0.03, 4., 4., 0., 0xffffff, -HALF);
}

/// Ticket office beside the gates: white ribbed steel, a coloured sill and
/// windows to all sides. Read off photographs 25040, 23688 and 30712.
fn office(b: &Batch, hall: &Hall, color: u32, print: Mat) {
    let &Hall { y, gate, right, .. } = hall;
    let (a, z) = (gate - 1.9, gate + 2.2);
    let (l, r) = (right - 3.45, right - 0.02);
    let top = y + ROOM;
    let mid = (l + r) / 2.;
    let (sill, low, high) = (y + 0.94, y + 1.12, y + 2.08);
    const PALE: u32 = 0xf0f1ef;
    let (ribbed, ribs) = (Wall::Ribbed.material(), Wall::Ribbed.pitch());
    let across = |key: Mat, d: f64, u: f64, v: f64, c: u32, tile: f64| {
        b.quad(key, b.coord(d, l, u), b.coord(d, l, v), b.coord(d, r, v), b.coord(d, r, u), c, tile);
    };
    for [u, v] in [[y + 0.13, sill], [high, top]] {
        b.sweep(ribbed, a, z, &[P(l, u), P(l, v)], PALE, ribs, 3.2);
        for d in [a, z] {
            across(ribbed, d, u, v, PALE, ribs);
        }
    }
    b.box_(Mat::BASE, gate + 0.15, mid, y + 0.065, r - l + 0.02, 0.13, z - a + 0.02, 0x2a2829);
    b.box_(Mat::PAINT, gate + 0.15, mid, (sill + low) / 2., r - l + 0.06, low - sill, z - a + 0.06, color);
    // Behind the glass a lit room with a counter.
    b.box_(Mat::PAINT, gate + 0.15, mid + 0.5, (low + high) / 2., r - l - 1.1, high - low, z - a - 1., 0xd9dad6);
    b.sweep(Mat::GLASS, a, z, &[P(l, low), P(l, high)], 0xb9cdd2, 1., 3.2);
    for d in [a, z] {
        across(Mat::GLASS, d, low, high, 0xb9cdd2, 1.);
    }
    for d in [a + 0.03, gate + 0.15, z - 0.03] {
        b.box_(Mat::STEEL, d, l + 0.02, (low + high) / 2., 0.06, high - low, 0.06, 0xc3c8c9);
    }
    for d in [a + 0.02, z - 0.02] {
        for x in [mid, r - 0.03] {
            b.box_(Mat::STEEL, d, x, (low + high) / 2., 0.06, high - low, 0.06, 0xc3c8c9);
        }
    }
    b.face(print, z + 0.012, mid, y + 2.36, 1.7, 0.36, PI, WHITE, 0.);
    b.face(print, a - 0.012, mid, y + 2.36, 1.7, 0.36, 0., WHITE, 0.);
    b.face(print, gate + 0.15, l - 0.012, y + 2.36, 1.7, 0.36, -HALF, WHITE, 0.);
}
/// Platform walls that go on through the ceiling to the floor of the hall.
fn open_walls(b: &Batch, hall: &Hall, wall: u32, key: Mat, pitch: f64) {
    let Some(open) = hall.open else { return };
    let [w0, w1] = hall.well;
    for x in [hall.left, hall.right] {
        b.sweep(key, w0, w1, &[P(x, open.under - 0.02), P3(x, hall.y, 0.8)], wall, pitch, 3.2);
    }
}

/// A tiled sheet across the hall.
struct Sheets<'a>(&'a Batch);
#[allow(clippy::too_many_arguments)]
impl Sheets<'_> {
    fn draw(&self, key: Mat, d: f64, l: f64, r: f64, low: f64, high: f64, color: u32, tile: f64) {
        let b = self.0;
        b.quad(
            key,
            b.coord(d, l, low),
            b.coord(d, l, high),
            b.coord(d, r, high),
            b.coord(d, r, low),
            color,
            tile,
        );
    }
}
/// What a worker needs to build the hall of a finished station.
pub struct Upstairs {
    pub hall: Arc<Hall>,
    pub st: Platform,
    pub dress: Dress,
    pub labels: Signs,
    /// The route map and the posters, painted here where no wall of the
    /// platform carries them.
    pub sheets: Vec<Sheet>,
}
impl Upstairs {
    /// `ground` is the height of the terrain.
    pub fn build(&self, c: &Arc<Course>, kit: &Arc<Surfaces>, ground: &dyn Fn(f64, f64) -> f64) -> Model {
        let b = Batch::new(c, kit, "Ticket hall").turned(self.hall.turned());
        *b.lamps.borrow_mut() = Some(vec![]);
        let hall = &*self.hall;
        build_hall(&b, &self.st, hall, &self.dress, &self.labels);
        let lamps = b.lamps.take().unwrap_or_default();
        let wells = std::iter::once(hall.well).chain(hall.moving).filter(|_| !hall.doors);
        let sides = hall.holes();
        let holes: Vec<_> = wells.flat_map(|[from, to]| sides.iter().map(move |&[left, right]| Hole { from, to, left, right })).collect();
        mirror_lamps(&b, &lamps, &[Floor { left: hall.left, right: hall.right, a: hall.a, z: hall.z }], hall.y, 3., &holes);
        hall_footing(&b, &self.st, hall, ground);
        for sheet in self.sheets.iter().filter(|s| b.uses(s.key) && !kit.has(s.key)) {
            sheet.paint(kit);
        }
        b.finish()
    }
}
/// Everything above the platform ceiling, apart from the stairs.
pub fn build_hall(b: &Batch, st: &Platform, hall: &Hall, dress: &Dress, labels: &Signs) {
    let &Hall { y, a, z, gate, left, right, well: [w0, w1], mouths, moving, open, .. } = hall;
    let flights = &hall.flights;
    let finish = &dress.finish;
    let line = &b.course.line;
    let (code, id) = (&*line.code, &*st.stop.code);
    let paint = paint(code, id).unwrap_or_else(|| if hall.doors || hall.windows.is_some() { bare_hall() } else { Paints::default() });
    let shades = &paint.shades;
    let wall = shades.wall.unwrap_or(dress.wall);
    let slab = shades.floor.unwrap_or(dress.floor);
    // Two lines with halls of their own, see own_halls.rs.
    let own = matches!(code, "Ke" | "Km");
    // A short hall has no room for some of the parts along its walls.
    let fits = |d: f64, half: f64| d - half > a && d + half < z;
    let top = y + ROOM;
    let facing = paint.cladding.unwrap_or(finish.wall);
    let (key, pitch) = (facing.material(), facing.pitch());
    let print = hall_signs(b, st, shades.guide, hall.turn.is_some());
    // Distance of both rows of columns from the walls.
    let aisle = (right - left) * if flights.len() == 1 { 0.27 } else { 0.34 };
    // Polished 0.6 m slabs, or matt tiles of 0.4 m.
    let (stone, slabs) = if paint.tiled { (PAVING, PAVING_PITCH) } else { (GLOSS_PAVING, 2.4) };
    let holes = hall.holes();
    // Where the last opening ends.
    let landing = moving.map_or(w1, |m| m[1]);
    // Light falls off slightly between the rows of tubes and towards the walls.
    let lit = |d: f64, _: f64, _: f64| 1.02 + 0.1 * js::cos((d - gate) * PI / 1.5);
    let lay = |u: f64, v: f64, l: f64, r: f64, h: f64| {
        let shine = Sweep { lum: Some(&lit), ..Sweep::default() };
        b.sweep_with(stone, u, v, &[P(l, h), P(r, h)], slab, slabs, 3.2, shine);
    };
    lay(a, w0, left, right, y);
    lay(landing, z, left, right, y);
    let mut wells = vec![];
    if !hall.doors {
        wells.push([w0, w1]);
        wells.extend(moving);
    }
    for &[u, v] in &wells {
        let mut from = left;
        for &[l, r] in holes.iter().chain([&[right, right]]) {
            if l > from + 0.01 {
                lay(u, v, from, l, y);
            }
            from = r;
        }
    }
    // The landing between the two openings lies just over that of the stairs.
    if let Some(moving) = moving {
        lay(w1, moving[0], left, right, y + 0.003);
    }
    inlays(b, hall, &paint, stone, slabs, landing);
    // Tactile path from the stairs through the wide gate to both exits.
    let guide = |key: Mat, u: f64, v: f64, l: f64, r: f64| b.sweep(key, u, v, &[P(l, y + 0.012), P(r, y + 0.012)], TACTILE_TINT, 0.3, 3.2);
    let across = |u: f64, v: f64, p: f64, q: f64| guide(Mat::RIBS, u, v, js::min(p, q) - 0.15, js::max(p, q) + 0.15);
    let number = id.parse::<f64>().unwrap_or(f64::NAN);
    let digit = code.strip_prefix('K').and_then(|n| n.bytes().next()).unwrap_or(0);
    let korail = matches!(digit, b'1' | b'c' | b'f') && is_korail(line, id, st.outside);
    let nine = digit == b'9';
    let [x0, x1] = gates(b, hall, Lane {
        arms: paint.gates.map_or(!korail && matches!(digit, b'1'..=b'4'), |g| g == Gates::Arms),
        line: dress.line,
        closed: paint.open && shades.counter.is_none(),
        late: nine && (id == "904" || number > 925.),
        rail: korail && paint.gates.is_none(),
    });
    let lane = x1 - 0.68;
    if let Some(Open { reach, middle, .. }) = open {
        // From the tops of both short flights to the middle, then on to the gates.
        let x = (left + right) / 2.;
        guide(Mat::RIBS, middle - 0.15, middle + 0.15, left + reach + 0.3, right - reach - 0.3);
        for o in [-1., 1.] {
            let at = x + o * ((right - left) / 2. - reach - 0.17);
            guide(Mat::BUMPS, middle - 1., middle + 1., at - 0.15, at + 0.15);
        }
        guide(Mat::RIBS, middle + 0.15, w1 + 2.4, x - 0.15, x + 0.15);
        if js::abs(x - lane) > 0.3 {
            across(w1 + 2.4, w1 + 2.7, x, lane);
        }
    } else {
        for &Flight { x, width, .. } in flights {
            guide(Mat::BUMPS, w1 + 0.3, w1 + 0.6, x - width / 2., x + width / 2.);
            if moving.is_some() {
                across(w1 + 0.8, w1 + 1.1, x, lane);
                continue;
            }
            guide(Mat::RIBS, w1 + 0.6, w1 + 2.4, x - 0.15, x + 0.15);
            if js::abs(x - lane) > 0.3 {
                across(w1 + 2.4, w1 + 2.7, x, lane);
            }
        }
    }
    guide(Mat::RIBS, if moving.is_some() { w1 + 1.1 } else { w1 + 2.7 }, gate - 0.9, lane - 0.15, lane + 0.15);
    guide(Mat::RIBS, gate + 0.9, z - 3.3, lane - 0.15, lane + 0.15);
    guide(Mat::RIBS, z - 3.3, z - 3., js::min(lane, mouths[0]) - 0.15, js::max(lane, mouths[1]) + 0.15);
    for x in mouths {
        guide(Mat::RIBS, z - 3., z - 0.7, x - 0.15, x + 0.15);
        guide(Mat::BUMPS, z - 0.6, z - 0.3, x - MOUTH_WIDTH / 2., x + MOUTH_WIDTH / 2.);
    }
    // Walls with a black skirting and a stripe of the line colour.
    for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        let [u, v] = hall.windows.map_or([z, z], |w| w[i]);
        let whole = [P3(x, y, 0.82), P(x, y + 1.2), P3(x, top, 0.92)];
        b.sweep(key, a, u, &whole, wall, pitch, 3.2);
        if v > u {
            let frame = shades.frame.unwrap_or(0xe9ebea);
            let (sill, head) = (y + 0.86, y + 2.42);
            let n = js::round((v - u) / 1.4);
            b.sweep(key, v, z, &whole, wall, pitch, 3.2);
            b.sweep(key, u, v, &[P3(x, y, 0.82), P(x, sill)], wall, pitch, 3.2);
            b.sweep(key, u, v, &[P(x, head), P3(x, top, 0.92)], wall, pitch, 3.2);
            b.sweep(Mat::GLASS, u, v, &[P(x, sill), P(x, head)], 0xc4d6d8, 1., 3.2);
            for h in [sill, head] {
                b.box_(Mat::PAINT, (u + v) / 2., x + s * 0.03, h, 0.16, 0.06, v - u, frame);
            }
            for j in js::range_to(0., n) {
                b.box_(Mat::PAINT, u + (v - u) * j / n, x + s * 0.01, (sill + head) / 2., 0.1, head - sill, 0.07, frame);
            }
        }
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.012, y), P(x + s * 0.012, y + 0.13)], 0x2a2829, 1., 3.2);
        if !paint.bare {
            let stripe = [P(x + s * 0.012, top - 0.4), P(x + s * 0.012, top - 0.28)];
            b.sweep(Mat::PAINT, a, z, &stripe, dress.line, 1., 3.2);
        }
    }
    open_walls(b, hall, wall, key, pitch);
    let sheets = Sheets(b);
    // Some halls have stone along the foot of the walls and columns.
    if let Some(dado) = shades.dado {
        for (x, s) in [(left, 1.), (right, -1.)] {
            b.sweep(PAVING, a, z, &[P(x + s * 0.008, y + 0.13), P(x + s * 0.008, y + 1.2)], dado, PAVING_PITCH, 3.2);
        }
        sheets.draw(PAVING, a + 0.008, left, right, y + 0.13, y + 1.2, dado, PAVING_PITCH);
    }
    // Outside the gates some halls are open to the storey above. A pale beam
    // runs round the opening at the height of its floor.
    let tall = hall.rise();
    let loft = if tall > 0. { hall.loft() } else { z };
    let top_at = |d: f64| if d > loft { top + tall } else { top };
    // Only the hall of Line 9 with a storey above has a vault instead of columns.
    let vault = nine && tall > 0.;
    if tall > 0. {
        let beam = if vault { 0xc9cbca } else { 0xdcd3b8 };
        storey(b, hall, paint.gallery, loft, top, top + tall, beam, wall, key, pitch);
    }
    let mut side = left;
    let mut doors: Vec<[f64; 2]> = if hall.doors { flights.iter().map(door_span).collect() } else { vec![] };
    js::sort_by(&mut doors, |p, q| p[0] - q[0]);
    for [l, r] in doors.into_iter().chain([[right, right]]) {
        sheets.draw(key, a, side, l, y, top, wall, pitch);
        sheets.draw(Mat::BASE, a + 0.012, side, l, y, y + 0.13, 0x2a2829, 1.);
        if r > l {
            sheets.draw(key, a, l, r, y + DOOR_HEAD, top, wall, pitch);
            for x in [l, r] {
                b.box_(Mat::STEEL, a - 0.08, x, y + DOOR_HEAD / 2., 0.08, DOOR_HEAD, 0.24, 0xb9bdbe);
            }
            b.box_(Mat::STEEL, a - 0.08, (l + r) / 2., y + DOOR_HEAD, r - l + 0.08, 0.08, 0.24, 0xb9bdbe);
        }
        side = r;
    }
    let mut from = left;
    let head = y + 2.48;
    for x in mouths.into_iter().chain([right + MOUTH_WIDTH / 2.]) {
        let l = x - MOUTH_WIDTH / 2.;
        sheets.draw(key, z, from, l, y, top, wall, pitch);
        sheets.draw(Mat::BASE, z - 0.012, from, l, y, y + 0.13, 0x2a2829, 1.);
        if let Some(dado) = shades.dado.filter(|_| l - from > 0.01) {
            sheets.draw(PAVING, z - 0.008, from, l, y + 0.13, y + 1.2, dado, PAVING_PITCH);
        }
        if l < right {
            sheets.draw(key, z, l, l + MOUTH_WIDTH, head, top, wall, pitch);
        }
        from = l + MOUTH_WIDTH;
    }
    // Suspended panels, cross tubes in rows.
    let rim = shades.ceiling.unwrap_or(dress.ceiling);
    let lid = pale(rim);
    let bright = |d: f64, _: f64, _: f64| 2.2 + 0.12 * js::cos((d - gate) * PI / 1.5);
    let panels = |u: f64, v: f64, l: f64, r: f64, h: f64| {
        let glow = Sweep { lum: Some(&bright), ..Sweep::default() };
        b.sweep_with(CEILING, u, v, &[P(l, h), P(r, h)], lid, CEILING_PITCH, 1.5, glow);
    };
    let crown = paint.crown.map(|kind| (kind, crown_oval(kind, gate, z, left, right)));
    let flush = (code.starts_with("Kj") && hall.under).then(|| u_line_oval(hall));
    if let Some(flush) = &flush {
        u_line_ring(b, flush, top);
        u_line_office(b, hall);
        u_line_floor(b, hall, shades.inlay.unwrap_or(0x77756f));
    }
    let slats = if tall == 0. { slat_hall(code, id) } else { None };
    let room = Room { left, right, a, z, gate, y, top, lane };
    // Hoops and the disc hang below a whole ceiling.
    let recess = matches!(paint.crown, Some(Crown::Louver | Crown::Halo));
    match &crown {
        Some((_, oval)) if recess => crown_ceiling(oval, a, z, left, right, |u, v, l, r| panels(u, v, l, r, top)),
        _ if slats.is_some() => slat_ceiling(b, &room, aisle),
        _ => {
            panels(a, loft, left, right, top);
            let start = if paint.gallery.is_some() && tall > 0. { loft - LEDGE } else { loft };
            panels(start, z, left, right, top + tall);
        }
    }
    if let Some((kind, oval)) = &crown {
        let clear = |d: f64| d > a + 1.6 && d < z - 2. && js::abs(d - gate) > 1.8;
        hall_crown(b, *kind, oval, top, shades.crown.unwrap_or(rim), rim, clear);
    }
    if let Some(color) = shades.lattice.filter(|_| tall == 0.) {
        const W: f64 = 0.24;
        let strip = |u: f64, v: f64, l: f64, r: f64| b.sweep(Mat::PAINT, u, v, &[P(l, top - 0.006), P(r, top - 0.006)], color, 1., 3.2);
        for x in [left + aisle, right - aisle] {
            strip(a, z, x - W, x + W);
        }
        for k in js::range(0., 8.) {
            for s in [-1., 1.] {
                let d = gate + s * (3.9 + k * 7.);
                if d > a + 1. && d < z - 1. {
                    strip(d - W, d + W, left, right);
                }
            }
        }
    }
    if vault {
        nine_vault(b, left, right, loft, z, top, top + tall);
    }
    // Where the ordinary lamps are left out.
    let dark: Option<Skip> = if vault {
        Some(Box::new(move |d, _| d > loft))
    } else if nine {
        nine_ceiling(b, id, &room)
    } else if own {
        own_ceiling(b, id, &room)
    } else if slats.is_some() {
        Some(Box::new(|_, _| true))
    } else {
        None
    };
    if nine {
        nine_beds(b, id, &room, mouths[0]);
    }
    let tubes = js::max(3., js::round((right - left) / 3.4));
    let [w, l] = match paint.lights {
        Some(Lights::Panel) => [0.33, 0.33],
        Some(Lights::Along) => [0.15, 0.66],
        Some(Lights::Line) => [0.15, 1.5],
        Some(Lights::Spot) => [0.1, 0.1],
        None => [0.66, 0.15],
    };
    let tray = |u: f64, v: f64, x: f64, h: f64| {
        b.sweep(Mat::STEEL, u, v, &[P(x - w, h), P(x - w, h - 0.045), P(x + w, h - 0.045), P(x + w, h)], 0xc6c9c8, 1., 3.2);
    };
    let rows = paint.lights == Some(Lights::Line);
    if rows {
        for [u, v, h] in [[a, loft, top], [loft, z, top + tall]] {
            if v <= u {
                continue;
            }
            for i in js::range(0., tubes) {
                let x = left + (right - left) * (i + 0.5) / tubes;
                tray(u + 0.4, v - 0.4, x, h);
                b.sweep(Mat::LAMP, u + 0.45, v - 0.45, &[P(x - w + 0.05, h - 0.06), P(x + w - 0.05, h - 0.06)], 0xe8f0ff, 1., 3.2);
            }
        }
    }
    let trim = if paint.lights == Some(Lights::Spot) { 0.04 } else { 0.1 };
    for d in js::upto(gate - js::floor((gate - a - 1.) / 3.) * 3., z - 0.8, 3.) {
        for i in js::range(0., tubes) {
            let x = left + (right - left) * (i + 0.5) / tubes;
            if crown.as_ref().is_some_and(|(kind, oval)| *kind == Crown::Rings || in_oval(oval, d, x, 0.8)) {
                continue;
            }
            if dark.as_ref().is_some_and(|dark| dark(d, x)) || flush.as_ref().is_some_and(|flush| in_uline_oval(flush, d, x)) {
                continue;
            }
            // Swept, as a box would drop a shadow on the floor below.
            if !rows {
                let h = top_at(d);
                tray(d - l, d + l, x, h);
                b.box_(Mat::LAMP, d, x, h - 0.052, w * 2. - trim, 0.02, l * 2. - trim, 0xe8f0ff);
            }
        }
    }
    // Stout columns of these lines keep off the tactile path.
    let stout = finish.radius + 0.7;
    let off = if own && js::abs(right - aisle - lane) < stout { right - lane + finish.radius + 0.7 } else { aisle };
    let until = if vault { loft - 0.8 } else { f64::INFINITY };
    let posts = columns(b, hall, dress, &paint, off, landing, until, &crown, &|d| top_at(d) - y);
    if slats.is_some_and(|slats| slats.steel) {
        steel_heads(b, &room, &posts);
    }
    // Tiled parapets round the stairs, with a rail on top.
    // Halls open to the platform have glass round the opening (ui_atrium.rs).
    for (i, &[u, v]) in wells.iter().enumerate().filter(|_| open.is_none()) {
        for &[l, r] in &holes {
            // People come out at `way`, where the parapet ends.
            let (shut, way, out) = if i == 1 { (v, u, 1.) } else { (u, v, -1.) };
            for (x, s) in [(l, -1.), (r, 1.)] {
                b.sweep(key, u, v, &[P(x, y - 0.55), P(x, y + 1.02), P(x + s * 0.12, y + 1.02), P(x + s * 0.12, y)], wall, pitch, 3.2);
                let rail = [P(x + s * 0.03, y + 1.02), P(x + s * 0.03, y + 1.07), P(x + s * 0.09, y + 1.07), P(x + s * 0.09, y + 1.02)];
                b.sweep(Mat::STEEL, u, v, &rail, 0xc3c8c9, 1., 3.2);
                sheets.draw(key, way, js::min(x, x + s * 0.12), js::max(x, x + s * 0.12), y, y + 1.02, wall, pitch);
            }
            sheets.draw(key, shut, l - 0.12, r + 0.12, y - 0.55, y + 1.02, wall, pitch);
            sheets.draw(key, shut + out * 0.12, l - 0.12, r + 0.12, y, y + 1.02, wall, pitch);
            b.box_(Mat::STEEL, shut + out * 0.06, (l + r) / 2., y + 1.045, r - l + 0.24, 0.05, 0.14, 0xc3c8c9);
        }
    }
    if let Some(guide) = print.guide {
        for &Flight { x, .. } in flights {
            let (s, side) = if x - left < right - x { (1., left) } else { (-1., right) };
            b.face(guide, w1 + 0.62, side + s * 0.02, y + 1.4, 0.63, 2.52, s * HALF, WHITE, 0.);
        }
    }
    if let Some(color) = shades.counter {
        office(b, hall, color, print.office);
    }
    if !paint.open {
        booth(b, hall, shades.booth.unwrap_or(0x8f7e70), print.booth);
    }
    // Suspended signs over the gates. Each side reads its own.
    let hang = |d: f64, x: f64, h: f64, w: f64, high: f64, front: Option<Mat>, rear: Option<Mat>| {
        b.box_(Mat::RUBBER, d, x, h, w + 0.06, high + 0.06, 0.12, 0x24282b);
        if let Some(front) = front {
            b.face(front, d - 0.064, x, h, w, high, 0., WHITE, 0.);
        }
        if let Some(rear) = rear {
            b.face(rear, d + 0.064, x, h, w, high, PI, WHITE, 0.);
        }
        for o in [-0.42, 0.42] {
            b.box_(Mat::STEEL, d, x + o * w, (h + high / 2. + top_at(d)) / 2., 0.035, top_at(d) - h - high / 2., 0.035, 0x7f888b);
        }
    };
    let span = js::min(8.8, x1 - x0 + 0.8);
    let centre = (x0 + x1) / 2.;
    hang(gate + 1.1, centre, y + 2.42, span, span / 16., None, Some(print.gates));
    hang(gate - 1.1, centre, y + 2.42, span * 0.72, span * 0.72 * 96. / 1024., Some(print.out), flush.is_some().then_some(print.tracks));
    let ways: Vec<f64> = if open.is_some() { vec![centre] } else { flights.iter().map(|f| f.x).collect() };
    for x in ways {
        hang(w1 + 0.5, x, y + 2.45, 3.2, 0.3, Some(print.out), None);
        b.face(print.tracks, w1 + 0.566, x, y + 2.45, 3.2, 0.2, PI, WHITE, 0.);
    }
    for x in mouths {
        hang(z - 1.6, x, y + 2.5, 2.7, 0.253, Some(print.out), None);
    }
    // Set into the board, so that it hides none of the words.
    let k = span / 8.8;
    let head = y + 2.44 + 0.36 * k;
    b.box_(Mat::RUBBER, gate + 1.2, centre, y + 2.44, 2.46 * k, 0.75 * k, 0.17, 0x131719);
    b.face(labels.led, gate + 1.29, centre, y + 2.44, 2.38 * k, 0.67 * k, PI, WHITE, 0.);
    for o in [-0.8, 0.8] {
        b.box_(Mat::STEEL, gate + 1.2, centre + o * k, (head + top) / 2., 0.035, top - head, 0.035, 0x7f888b);
    }
    // Ticket machines, prints and the network map along the walls.
    let cabinet = if nine {
        0x9a9d9e
    } else if code == "Km" {
        0x7d6434
    } else {
        0x24406f
    };
    for i in js::range(0., 4.) {
        let d = gate + 3. + i * 0.94;
        if !fits(d, 0.45) {
            continue;
        }
        b.box_(Mat::PAINT, d, left + 0.36, y + 0.95, 0.68, 1.9, 0.9, cabinet);
        b.face(print.machine, d, left + 0.704, y + 0.97, 0.84, 1.68, HALF, WHITE, 0.);
    }
    let board = |d: f64, s: f64, key: Mat, w: f64, h: f64| {
        if !fits(d, w / 2.) {
            return;
        }
        let x = if s > 0. { left } else { right };
        b.box_(Mat::STEEL, d, x + s * 0.03, y + 1.55, 0.06, h + 0.1, w + 0.1, 0x5e666b);
        b.face(key, d, x + s * 0.066, y + 1.55, w, h, s * HALF, WHITE, 0.);
    };
    if hall.windows.is_none() {
        board(gate + 9.6, 1., labels.map, 4.4, 1.1);
    }
    board(gate - 4.4, -1., labels.map, 4.4, 1.1);
    let art = own && own_hall(b, id, &room, &posts);
    if hall.windows.is_none() && !art {
        for (i, &ad) in labels.ads.iter().enumerate() {
            board(gate + 5.6 + i as f64 * 2.1, -1., ad, 1.5, 1.5);
        }
    }
    for (i, &ad) in labels.ads[1..3].iter().enumerate() {
        board(gate - 3.4 - i as f64 * 2.1, 1., ad, 1.5, 1.5);
    }
    let up = y + hall.climb() * RISER;
    let ways = mouths.map(|x| Way { l: x - MOUTH_WIDTH / 2., r: x + MOUTH_WIDTH / 2., z, end: z + hall.mouth_run(), top: up + 2.48 });
    line_hall(b, (code.get(..2).unwrap_or(code), id), &room, &posts, &ways);
    if nine && number < 927. {
        nine_desk(b, right, y, gate);
    }
    if nine {
        nine_mural(b, id, (left + right) / 2., y, a);
    }
    // Staff room, extinguishers and a hydrant.
    let door = z - 2.6;
    b.box_(Mat::STEEL, door, right - 0.03, y + 1.12, 0.06, 2.24, 1.86, 0x8a9296);
    for o in [-0.45, 0.45] {
        b.box_(Mat::PAINT, door + o, right - 0.065, y + 1.05, 0.05, 2.08, 0.86, shades.door.unwrap_or(0x6d777c));
    }
    b.face(print.office, door, right - 0.1, y + 2.36, 1.5, 0.34, -HALF, WHITE, 0.);
    b.box_(Mat::PAINT, door - 1.9, right - 0.09, y + 0.75, 0.18, 1.3, 0.72, 0xc9cccb);
    b.box_(Mat::RED, door - 1.9, right - 0.19, y + 1.52, 0.05, 0.11, 0.11, 0xffffff);
    for d in [gate + 7.6, gate - 6.6].into_iter().filter(|&d| fits(d, 0.1)) {
        b.pole(Mat::PAINT, d, left + 0.2, y + 0.3, 0.085, 0.5, 0xb0231c);
    }
    exits(b, hall, wall, facing);
}
/// A darker border and bands across the open area. `landing` is where the
/// openings in the floor end.
fn inlays(b: &Batch, hall: &Hall, paint: &Paints, stone: Mat, slabs: f64, landing: f64) {
    let &Hall { y, a, z, gate, left, right, well: [w0, w1], .. } = hall;
    let color = paint.shades.inlay.unwrap_or(0x77756f);
    let band = |u: f64, v: f64, l: f64, r: f64| b.sweep(stone, u, v, &[P(l, y + 0.004), P(r, y + 0.004)], color, slabs, 3.2);
    let l0 = left + 0.42;
    let r0 = right - 0.42;
    if !matches!(paint.pattern, Pattern::Scatter | Pattern::Plain) {
        for [l, r] in [[left, l0], [r0, right]] {
            if hall.open.is_some() {
                band(a, w0, l, r);
                band(w1, z, l, r);
            } else {
                band(a, z, l, r);
            }
        }
    }
    if matches!(paint.pattern, Pattern::Cross | Pattern::Grid) {
        for d in js::upto(gate + 3.2, z - 1., 4.8) {
            band(d, d + 0.6, l0, r0);
        }
    }
    let odd = |i: usize| (i % 2) as f64;
    // Rows of slabs that are `long`, every `step` from `from`, up to `to`.
    let fill = |from: f64, step: f64, long: f64, to: f64| js::upto(from, f64::INFINITY, step).take_while(move |v| v + long <= to);
    // Whole squares on both sides of the gates, clear of the stairs.
    let fields = [[landing + 3.2, gate - 1.4], [gate + 1.4, z - 0.8]];
    match paint.pattern {
        Pattern::Cross | Pattern::Plain => {}
        Pattern::Grid => {
            for x in [left + (right - left) * 0.36, left + (right - left) * 0.64] {
                band(gate + 1.4, z - 0.8, x - 0.2, x + 0.2);
            }
        }
        Pattern::Check => {
            for [u, v] in fields {
                for (i, d) in fill(u, 0.6, 0.6, v).enumerate() {
                    for x in fill(l0 + odd(i) * 0.6, 1.2, 0.6, r0) {
                        band(d, d + 0.6, x, x + 0.6);
                    }
                }
            }
        }
        Pattern::Strips => {
            for [u, v] in fields {
                for (i, d) in fill(u + 0.6, 2.4, 1.8, v).enumerate() {
                    for (j, x) in fill(l0 + 0.6 + odd(i) * 1.8, 3.6, 1.8, r0).enumerate() {
                        if (i + j) % 2 == 1 {
                            band(d, d + 1.8, x, x + 0.3);
                        } else {
                            band(d, d + 0.3, x, x + 1.8);
                        }
                    }
                }
            }
        }
        Pattern::Patch => {
            for [u, v] in fields {
                for (i, d) in fill(u + 0.9, 4.2, 1.8, v).enumerate() {
                    for x in fill(l0 + 1.2 + odd(i) * 2.4, 4.8, 1.8, r0) {
                        for [p, q] in [[0., 0.6], [0.6, 0.], [0.6, 1.2], [1.2, 0.6]] {
                            band(d + p, d + p + 0.6, x + q, x + q + 0.6);
                        }
                    }
                }
            }
        }
        Pattern::Scatter => {
            for [u, v] in fields {
                for (i, d) in fill(u, 0.6, 0.6, v).enumerate() {
                    // Two in seven rows of stones, in short staggered runs.
                    let first = l0 + (i * 7 % 11) as f64 * 0.6;
                    let wide = if i % 3 == 0 { 1.2 } else { 0.6 };
                    if i % 7 < 5 {
                        for x in fill(first, 6.6, wide, r0) {
                            band(d, d + 0.6, x, x + wide);
                        }
                    }
                }
            }
        }
        Pattern::Dash => {
            for [u, v] in fields {
                for (i, d) in fill(u, 0.6, 0.6, v).enumerate() {
                    for x in js::upto(l0 + 0.3 + odd(i) * 0.6, f64::INFINITY, 1.2).take_while(|x| x + 0.5 < r0) {
                        b.face(Mat::BASE, d, x + 0.25, y + 0.005, 0.5, 0.09, 0., color, -HALF);
                    }
                }
            }
        }
    }
}
/// Walls of the storey above, from `top` to `high`, and the beam at its floor.
#[allow(clippy::too_many_arguments)]
fn storey(b: &Batch, hall: &Hall, gallery: Option<Gallery>, loft: f64, top: f64, high: f64, beam: u32, wall: u32, key: Mat, pitch: f64) {
    let &Hall { z, left, right, .. } = hall;
    let sheets = Sheets(b);
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.sweep(key, loft, z, &[P(x, top), P(x, high)], wall, pitch, 3.2);
        let edge = [P(x, top - 0.02), P(x + s * 0.14, top - 0.02), P(x + s * 0.14, top + 0.95), P(x, top + 0.95)];
        b.sweep(Mat::BASE, loft, z, &edge, beam, 1., 3.2);
        b.sweep(Mat::STEEL, loft, z, &[P(x + s * 0.143, top + 0.44), P(x + s * 0.143, top + 0.47)], 0x8f8b80, 1., 3.2);
    }
    sheets.draw(Mat::BASE, loft, left, right, top - 0.02, top + 0.95, beam, 1.);
    if let Some(gallery) = gallery {
        let back = loft - LEDGE;
        let rail = top + 1.95;
        let n = js::max(2., js::round((right - left) / 1.5));
        let l = (right - left) / n;
        let mid = (left + right) / 2.;
        sheets.draw(key, back, left, right, top, high, wall, pitch);
        for x in [left, right] {
            b.sweep(key, back, loft, &[P(x, top), P(x, high)], wall, pitch, 3.2);
        }
        b.sweep(Mat::BASE, back, loft, &[P(left, top + 0.95), P(right, top + 0.95)], 0xb9b4aa, 1., 3.2);
        b.box_(Mat::STEEL, loft - 0.1, mid, rail, right - left, 0.06, 0.06, 0xb9bdbe);
        for i in js::range_to(0., n) {
            b.box_(Mat::STEEL, loft - 0.1, left + i * l, (top + 0.95 + rail) / 2., 0.05, rail - top - 0.95, 0.05, 0xb9bdbe);
        }
        if gallery == Gallery::Glass {
            b.box_(Mat::GLASS, loft - 0.1, mid, top + 1.44, right - left, 0.8, 0.016, 0xa9c9c6);
        } else {
            for k in js::range(1., 5.) {
                b.box_(Mat::STEEL, loft - 0.1, mid, top + 0.95 + k * 0.2, right - left, 0.03, 0.03, 0xa7a19a);
            }
        }
        for i in js::range(0., 4.) {
            b.box_(Mat::LAMP, back + 1.6, left + (right - left) * (i + 0.5) / 4., high - 0.03, 1.3, 0.03, 0.24, 0xe8f0ff);
        }
    } else {
        sheets.draw(key, loft, left, right, top + 0.95, high, wall, pitch);
    }
    sheets.draw(key, z, left, right, top, high, wall, pitch);
    sheets.draw(Mat::BASE, z - 0.14, left, right, top - 0.02, top + 0.95, beam, 1.);
    for h in [-0.02, 0.95] {
        b.sweep(Mat::BASE, z - 0.14, z, &[P(left, top + h), P(right, top + h)], beam, 1., 3.2);
    }
}
/// A column dressed as a tree: upright fins round the shaft lean out into a
/// round canopy under the ceiling. Read from photograph 29896 of Sangok.
fn tree_column(b: &Batch, d: f64, x: f64, y: f64, h: f64, color: u32) {
    b.pole(Mat::PAINT, d, x, y + h / 2., 0.42, h, color);
    b.pole(Mat::PAINT, d, x, y + h - 0.07, 1.5, 0.14, color);
    for i in js::range(0., 10.) {
        let u = i / 10. * PI * 2.;
        let at = |r: f64, t: f64| b.coord(d + js::cos(u) * r, x + js::sin(u) * r, y + t);
        b.rod(Mat::PAINT, at(0.44, 0.), at(0.44, h * 0.62), 0.07, color, 0.);
        b.rod(Mat::PAINT, at(0.44, h * 0.6), at(0.72, h * 0.82), 0.07, color, 0.);
        b.rod(Mat::PAINT, at(0.7, h * 0.8), at(1.42, h - 0.1), 0.07, color, 0.);
    }
    b.face(Mat::SHADOW, d, x, y + 0.016, 2.6, 2.6, 0., 0xffffff, -HALF);
}
/// Two rows of columns clear of the stairs, the gates and the way out, `off`
/// from the walls. `until` ends them before a vault and `height` tells the
/// clear height at a distance.
#[allow(clippy::too_many_arguments)]
fn columns(
    b: &Batch, hall: &Hall, dress: &Dress, paint: &Paints, off: f64, landing: f64, until: f64, crown: &Option<(Crown, Oval)>,
    height: &dyn Fn(f64) -> f64,
) -> Vec<Post> {
    let &Hall { y, a, z, gate, left, right, well: [w0, w1], .. } = hall;
    let shades = &paint.shades;
    let tint = shades.post.unwrap_or(dress.post);
    let round = paint.column.map_or(dress.round, |c| c == Column::Round);
    let shell = paint.shell.unwrap_or(dress.finish.clad);
    let r = dress.finish.radius * 0.95;
    let skin = if shell == Clad::Steel { Mat::STEEL } else { Mat::BASE };
    // A column carries the disc or stands under the oval.
    let middle = crown.as_ref().filter(|(kind, _)| matches!(kind, Crown::Halo | Crown::Drop)).map(|c| &c.1);
    let mut posts = vec![];
    if paint.column == Some(Column::None) {
        return posts;
    }
    for k in js::range(0., 8.) {
        for s in [-1., 1.] {
            let centre = middle.filter(|_| k == 7. && s > 0.);
            let d = centre.map_or(gate + s * 3.9 + s * k * 7., |o| o.d);
            if d < a + 1.2 || d > z - 2.4 || d > until {
                continue;
            }
            let row = centre.map_or(vec![left + off, right - off], |o| vec![o.x]);
            let halo = matches!(crown, Some((Crown::Halo, _))) && centre.is_some();
            for x in row {
                if let Some(tree) = shades.tree.filter(|_| centre.is_none() && s > 0. && (k == 1. || k == 2.)) {
                    let near = |f: &Flight| js::abs(x - f.x) < f.width / 2. + 2. && d > w0 - 2. && d < w1 + 3.;
                    if !hall.flights.iter().any(near) {
                        tree_column(b, d, x, y, height(d - 0.8), tree);
                        continue;
                    }
                }
                let h = height(d - 0.8) + if halo { 0.28 } else { 0. };
                let post = shades.mate.filter(|_| k % 2. != 0.).unwrap_or(tint);
                if centre.is_none() && crown.as_ref().is_some_and(|(kind, oval)| *kind != Crown::Rings && in_oval(oval, d, x, 0.6)) {
                    continue;
                }
                // None stands in the way of the stairs, where islands lie off the middle.
                let blocks = |f: &Flight| js::abs(x - f.x) < f.width / 2. + r + 0.3;
                if d > w0 - r - 0.2 && d < landing + 1.5 && hall.flights.iter().any(blocks) {
                    continue;
                }
                let part = |key: Mat, at: f64, tall: f64, grow: f64, color: u32| {
                    if round {
                        b.pole(key, d, x, at, r + grow, tall, color);
                    } else {
                        b.box_(key, d, x, at, (r + grow) * 1.6, tall, (r + grow) * 1.6, color);
                    }
                };
                if shell == Clad::Tile {
                    // The tiles keep their size on every column.
                    let q = if round { r } else { r * 0.8 };
                    let tile = mat(if round { "post-tile" } else { "post-tile-flat" });
                    let wide = r * if round { 2. } else { 1.6 };
                    b.place(&tile_shaft(q, h, round), tile, d, x, y + h / 2., wide, h, wide, post);
                } else {
                    part(skin, y + h / 2., h, 0., post);
                }
                // The curved panels of Line 9 stand on a slim metal foot.
                if shell == Clad::Panel && round {
                    part(Mat::STEEL, y + 0.07, 0.14, 0.008, 0xb4b6b7);
                } else {
                    part(Mat::BASE, y + 0.07, 0.14, 0.012, 0x2a2829);
                }
                part(Mat::STEEL, y + h - 0.04, 0.08, 0.02, 0x9a9c9d);
                // Joints of the curved panels.
                if dress.finish.clad == Clad::Panel && dress.round {
                    for at in [0.75, 1.48, 2.21] {
                        part(Mat::STEEL, y + at, 0.014, 0.004, 0x77787a);
                    }
                }
                if let Some(stripe) = shades.stripe {
                    for at in [0.62, 2.24] {
                        part(Mat::PAINT, y + at, 0.2, 0.006, stripe);
                    }
                }
                for &(at, deep, c) in paint.hoops.iter().filter(|hoop| hoop.0 + hoop.1 / 2. < h - 0.1) {
                    part(Mat::PAINT, y + at, deep, 0.007, c);
                }
                if let Some(dado) = shades.dado {
                    part(Mat::BASE, y + 0.67, 1.06, 0.004, dado);
                }
                b.face(Mat::SHADOW, d, x, y + 0.016, 2., 2., 0., 0xffffff, -HALF);
                posts.push([d, x, r, h]);
                // A round bench hugs the second pair of columns outside the gates where one is photographed.
                if s > 0. && k == 1. && round && paint.bench {
                    b.pole(Mat::BASE, d, x, y + 0.19, r + 0.1, 0.38, 0x4a4644);
                    b.pole(Mat::PAINT, d, x, y + 0.41, r + 0.42, 0.055, 0x9a6f45);
                }
            }
        }
    }
    posts
}
/// Two flights up to the street. The way out goes on from their landing.
fn exits(b: &Batch, hall: &Hall, wall: u32, tile: Wall) {
    let &Hall { y, z, mouths, .. } = hall;
    let n = hall.climb();
    let run = hall.mouth_run();
    let up = y + n * RISER;
    let head = 2.48;
    for x in mouths {
        let l = x - MOUTH_WIDTH / 2.;
        let r = x + MOUTH_WIDTH / 2.;
        b.sweep(PAVING, z, z + 0.6, &[P(l, y), P(r, y)], 0xc9c7c2, PAVING_PITCH, 3.2);
        for i in js::range(0., n) {
            let d = z + 0.75 + i * 0.3;
            b.box_(Mat::GRANITE, d, x, y + (i + 0.5) * RISER, MOUTH_WIDTH, RISER, 0.3, 0xb9b6b0);
            b.box_(
                Mat::STEEL,
                d - 0.13,
                x,
                y + (i + 1.) * RISER + 0.002,
                MOUTH_WIDTH - 0.06,
                0.008,
                0.04,
                0xd9ad48,
            );
        }
        // Solid below the treads, so nobody sees through the flight.
        b.sweep(PAVING, z + 0.6 + n * 0.3, z + run, &[P(l, up), P(r, up)], 0xc9c7c2, PAVING_PITCH, 3.2);
        for (side, s) in [(l, 1.), (r, -1.)] {
            b.sweep(tile.material(), z, z + run, &[P(side, y), P(side, up + head)], wall, tile.pitch(), 3.2);
            b.rod(
                Mat::STEEL,
                b.coord(z + 0.5, side + s * 0.09, y + 0.86),
                b.coord(z + 0.6 + n * 0.3, side + s * 0.09, up + 0.86),
                0.022,
                0xc3c8c9,
                0.,
            );
        }
        // The ceiling climbs with the stairs.
        let low = |d: f64| head - 0.02 + (up - y) * js::min(1., js::max(0., (d - z - 0.6) / js::max(0.3, n * 0.3)));
        b.sweep_with(
            CEILING,
            z,
            z + run,
            &[P(l, y), P(r, y)],
            0xdedcd6,
            CEILING_PITCH,
            0.6,
            Sweep {
                height: Some(&|d, _, _| y + low(d)),
                ..Sweep::default()
            },
        );
        Sheets(b).draw(tile.material(), z + run, l, r, up, up + head, wall, tile.pitch());
        b.box_(Mat::LAMP, z + run - 0.5, x, up + head - 0.06, 1.22, 0.03, 0.2, 0xe8f0ff);
        b.box_(Mat::LAMP, z + run - 0.02, x, up + 2., 0.9, 0.3, 0.02, 0x9fe8b4);
    }
}
/// Lining of the stairs as far as it can be seen from the platform, for as
/// long as there is no hall.
pub fn build_shaft(b: &Batch, hall: &Hall, wall: u32, finish: &Finish, ceiling: u32) {
    if hall.doors {
        // A lobby behind each door hides the empty building.
        let (a, y) = (hall.a, hall.y);
        let (z, high) = (a + 3., y + DOOR_HEAD);
        let (key, pitch) = (finish.wall.material(), finish.wall.pitch());
        for [l, r] in hall.flights.iter().map(door_span) {
            b.sweep(PAVING, a - 0.2, z, &[P(l, y + 0.004), P(r, y + 0.004)], 0xc9c8c3, PAVING_PITCH, 3.2);
            for x in [l, r] {
                b.sweep(key, a - 0.2, z, &[P(x, y), P3(x, high, 0.8)], wall, pitch, 3.2);
            }
            Sheets(b).draw(key, z, l, r, y, high, wall, pitch);
            b.sweep(CEILING, a - 0.2, z, &[P(l, high), P(r, high)], ceiling, CEILING_PITCH, 3.2);
            b.box_(Mat::LAMP, a + 1.4, (l + r) / 2., high - 0.03, 1.2, 0.03, 0.2, 0xe8f0ff);
        }
        return;
    }
    let [w0, w1] = hall.well;
    let end = hall.moving.map_or(w1 + 2.4, |m| m[1]);
    open_walls(b, hall, wall, finish.wall.material(), finish.wall.pitch());
    if let Some(Open { reach, .. }) = hall.open {
        // The part of the hall that is seen from the platform and the trains.
        let &Hall { y, left, right, .. } = hall;
        let (key, pitch) = (finish.wall.material(), finish.wall.pitch());
        let (a, z, high) = (w0 - 3., w1 + 3., y + ROOM);
        for x in [left, right] {
            b.sweep(key, a, z, &[P(x, y), P3(x, high, 0.8)], wall, pitch, 3.2);
        }
        for d in [a, z] {
            Sheets(b).draw(key, d, left, right, y, high, wall, pitch);
        }
        for [u, v, l, r] in [[a, w0, left, right], [w1, z, left, right], [w0, w1, left + reach, right - reach]] {
            b.sweep(PAVING, u, v, &[P(l, y), P(r, y)], 0xd8d8d4, PAVING_PITCH, 3.2);
        }
        let bright = Sweep { lum: Some(&|_, _, _| 2.), ..Sweep::default() };
        b.sweep_with(CEILING, a, z, &[P(left, high), P(right, high)], pale(ceiling), CEILING_PITCH, 1.5, bright);
        for d in js::upto(a + 1.5, z, 3.) {
            for x in [left + 1.6, left + 4.4, (left + right) / 2., right - 4.4, right - 1.6] {
                b.box_(Mat::LAMP, d, x, high - 0.02, 0.6, 0.02, 0.6, 0xe8f0ff);
            }
        }
        return;
    }
    let top = hall.y + 2.7;
    let (key, pitch) = (finish.wall.material(), finish.wall.pitch());
    for &Flight { x, width, .. } in &hall.flights {
        let l = x - width / 2. - 0.11;
        let r = x + width / 2. + 0.11;
        let low = hall.y - 0.52;
        for side in [l, r] {
            b.sweep(key, w0, end, &[P(side, low), P3(side, top, 0.8)], wall, pitch, 3.2);
        }
        for d in [w0, end] {
            Sheets(b).draw(key, d, l, r, low, top, wall, pitch);
        }
        b.sweep(CEILING, w0, end, &[P(l, top), P(r, top)], ceiling, CEILING_PITCH, 3.2);
        for d in js::upto(w0 + 1.5, end, 2.6) {
            b.box_(Mat::LAMP, d, x, top - 0.03, 1.2, 0.03, 0.2, 0xe8f0ff);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::Network;
    use crate::material::Surfaces;
    use crate::oracle::{Value, check, course, line, model};
    use crate::scene::land::{Land, Surface};
    use crate::scene::passages::Passages;
    use crate::scene::station::Station;

    /// Street at one height everywhere.
    struct Flat(f64);
    impl Surface for Flat {
        fn ground(&self, _: f64, _: f64) -> f64 {
            self.0
        }
    }
    impl Land for Flat {}

    #[test]
    fn same_as_web() {
        check("scene/concourse", |_, input| {
            let kit = Surfaces::open();
            crate::scene::seoul_facades::load_seoul_trees(&kit);
            let c = course(input);
            let net: Network = input["net"].list().iter().map(|l| Arc::new(line(l))).collect();
            let st = &c.stations[input["index"].num() as usize];
            let station = Station::new(&c, &kit, st, &net);
            let Some(upstairs) = &station.upstairs else { return Value::Null };
            let land = Flat(input["ground"].num());
            let hall = &upstairs.hall;
            let buried = hall.buried(&c, |x, z| land.ground(x, z));
            let built = buried.then(|| upstairs.build(&c, &kit, &|x, z| land.ground(x, z)));
            let ways = [None].into_iter().chain(entrances().filter(|e| e.station == st.stop.name).take(6).map(Some)).map(|e| {
                let to = Passages::inside(&c, &land, st, e);
                let feet = to.feet;
                let way = to.way.iter().flatten().flat_map(|p| [p.x, p.y, p.z]);
                [feet.x, feet.y, feet.z, to.yaw, to.d].into_iter().chain(way).collect::<Vec<f64>>().into()
            });
            Value::object([
                ("buried", buried.into()),
                ("climb", hall.climb().into()),
                ("exits", Value::List(exit_numbers(&c, st).into_iter().map(|e| e.into()).collect())),
                ("shaft", station.shaft.as_ref().map_or(Value::Null, |m| model(m, &kit))),
                ("hall", built.as_ref().map_or(Value::Null, |m| model(m, &kit))),
                ("ways", Value::List(ways.collect())),
            ])
        });
    }
}
