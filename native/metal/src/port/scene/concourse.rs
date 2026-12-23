//! src/scene/concourse.ts
//!
//! The ticket hall above a Seoul underground platform. One plan for every
//! station: stairs, paid area, gates, open area and two exits. The kit of
//! parts is read off photographs. The plan and the sizes are estimates.
//! It is only built for a person on foot. See docs/seoul-concourse.md.
use super::geometry::*;
use super::korean_signs::station_font;
use super::platform_finish::{CEILING, CEILING_PITCH, Clad, Finish, PAVING, PAVING_PITCH, TACTILE_TINT, Wall, tile_shaft};
use super::signs::{Sheet, Signs};
use super::subway_entrances::entrances;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::course::{Course, Platform};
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
const GLINT: Mat = mat("glint");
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
#[derive(Debug)]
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
    pub mouths: [f64; 2],
    /// Treads of the exits, as many as fit under the street. Unknown until
    /// the land has been asked, and -1 where the hall would break through it.
    climb: OnceLock<f64>,
}
impl Hall {
    pub fn climb(&self) -> f64 {
        self.climb.get().copied().unwrap_or(0.)
    }
    /// Whether the hall lies under the street all along.
    pub fn buried(&self, c: &Course, ground: impl Fn(f64, f64) -> f64) -> bool {
        let climb = *self.climb.get_or_init(|| {
            let cover = |d: f64, x: f64| {
                let p = c.place(d, x * c.layout_sign(d), self.y);
                ground(p.x, p.z) - p.y
            };
            let mut least = f64::INFINITY;
            let mut exits = f64::INFINITY;
            for i in js::range_to(0., 6.) {
                for x in [self.left, (self.left + self.right) / 2., self.right] {
                    least = js::min(least, cover(self.a + (self.z - self.a) * i / 6., x));
                }
            }
            for x in self.mouths {
                exits = js::min(exits, cover(self.z + 5., x));
            }
            // An unknown height counts as too low.
            let clear = exits > ROOM + 0.45;
            if least < ROOM + 0.45 || !clear {
                -1.
            } else {
                js::min(13., js::floor((exits - 2.95) / RISER))
            }
        });
        climb >= 0.
    }
    /// Length of the stairs of an exit, with the landing behind them.
    pub fn mouth_run(&self) -> f64 {
        0.6 + self.climb() * 0.3 + 1.1
    }
}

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
pub fn plan_hall(c: &Course, st: &Platform, f: f64, ceiling: f64, left: f64, right: f64, flights: Vec<Flight>) -> Arc<Hall> {
    let Flight { d, count, .. } = flights[0];
    let end = d + (count - 0.5) * TREAD;
    // Keep two metres and more over the lower treads.
    let start = d + js::max(0., (ceiling - f - 2.9) / RISER) * TREAD;
    let gate = end + PAID;
    let off = js::min(4.1, (right - left) * 0.24);
    let mid = (left + right) / 2.;
    let hall = Arc::new(Hall {
        y: f + count * RISER,
        a: start - BACK,
        gate,
        z: gate + FREE,
        left,
        right,
        flights,
        well: [start, end],
        mouths: [mid - off, mid + off],
        climb: OnceLock::new(),
    });
    halls(c).0.write().unwrap().insert(st.index, hall.clone());
    hall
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
    /// Short dark dashes.
    Dash,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row<'a> {
    route: &'a str,
    ids: Vec<&'a str>,
    #[serde(default)]
    pattern: Pattern,
    wall: Option<&'a str>,
    floor: Option<&'a str>,
    inlay: Option<&'a str>,
    post: Option<&'a str>,
    stripe: Option<&'a str>,
    ceiling: Option<&'a str>,
    booth: Option<&'a str>,
    door: Option<&'a str>,
    dado: Option<&'a str>,
}
#[derive(Clone, Copy, Default)]
struct Paints {
    pattern: Pattern,
    wall: Option<u32>,
    floor: Option<u32>,
    inlay: Option<u32>,
    post: Option<u32>,
    stripe: Option<u32>,
    ceiling: Option<u32>,
    booth: Option<u32>,
    door: Option<u32>,
    /// Stone along the foot of the walls and columns.
    dado: Option<u32>,
    /// No booth stands beside the gates.
    open: bool,
}
static PAINTS: LazyLock<HashMap<(&str, &str), Paints>> = LazyLock::new(|| {
    let rows: Vec<Row<'static>> = serde_json::from_str(include_str!("../../../../../src/seoul/concourse.json")).unwrap();
    let color = |s: Option<&str>| s.and_then(|s| s.strip_prefix('#')).map(|s| u32::from_str_radix(s, 16).unwrap());
    let mut paints = HashMap::new();
    for row in rows {
        let paint = Paints {
            pattern: row.pattern,
            wall: color(row.wall),
            floor: color(row.floor),
            inlay: color(row.inlay),
            post: color(row.post),
            stripe: color(row.stripe),
            ceiling: color(row.ceiling),
            booth: color(row.booth),
            door: color(row.door),
            dado: color(row.dado),
            open: row.booth == Some("none"),
        };
        for id in row.ids {
            paints.insert((row.route, id), paint);
        }
    }
    paints
});
/// Lines that share a prefix share a row, as `K5` and `K5M`.
fn paint(route: &str, id: &str) -> Paints {
    PAINTS.get(&(route.get(..2).unwrap_or(route), id)).copied().unwrap_or_default()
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
    out: Mat,
    booth: Mat,
    machine: Mat,
    office: Mat,
}
fn hall_signs(b: &Batch, st: &Platform) -> Prints {
    const INK: &str = "#1c2024";
    let c = &*b.course;
    let line = &c.line;
    let id = format!("Hall {} {} {}", line.code, st.stop.code, js::string(c.dir));
    let color = &*line.color;
    let number = line
        .code
        .strip_prefix('K')
        .and_then(|n| n.get(..1))
        .filter(|n| matches!(n.as_bytes()[0], b'1'..=b'9'));
    let sign = |name: &str, w: f64, h: f64, draw: &dyn Fn(&Pen)| {
        let key = mat(name);
        if !b.kit.has(key) {
            b.kit.sign(name, &Arc::new(canvas_map(w, h, |p, _, _| draw(p))), 1.05);
        }
        b.own_sign(key);
        key
    };
    let ends = [&line.stops[0].name, &line.stops[line.stops.len() - 1].name];
    let tracks = sign(&format!("{id} tracks"), 1536., 96., &|p| {
        rect(p, color, 0., 0., 1536., 96.);
        rect(p, "#f7f7f3", 560., 0., 416., 96.);
        write(p, "타는 곳", 700., 48., 62., 240., INK, 700);
        write(p, "Tracks", 898., 48., 34., 130., INK, 500);
        for (i, x) in [270., 1266.].into_iter().enumerate() {
            write(p, ends[i], x, 48., 50., 300., "#fff", 700);
            let s = if i == 1 { 1. } else { -1. };
            let o = x + s * (-215.);
            disc(p, "#fff", o, 48., 36.);
            let short: String = line.name.chars().take(2).collect();
            write(
                p,
                number.unwrap_or(&short),
                o,
                50.,
                if number.is_some() { 54. } else { 26. },
                58.,
                color,
                700,
            );
            arrow(p, x + s * 215., 48., 30., PI, "#fff");
        }
    });
    let list = exit_numbers(c, st);
    let out = sign(&format!("{id} out"), 1024., 96., &|p| {
        rect(p, "#ffc91c", 0., 0., 430., 96.);
        rect(p, "#f7f7f3", 430., 0., 594., 96.);
        write(p, "나가는 곳", 150., 48., 58., 240., INK, 700);
        write(p, "Way Out", 342., 48., 34., 140., INK, 500);
        let pitch = js::min(72., 470. / js::max(1., list.len() as f64));
        for (i, e) in list.iter().enumerate() {
            let x = 476. + pitch * i as f64;
            p.set_stroke_style(css(INK));
            p.set_line_width(3.);
            p.stroke_rect(x - pitch * 0.41, 18., pitch * 0.82, 60.);
            write(p, e, x, 50., pitch * 0.66, pitch * 0.74, INK, 700);
        }
        arrow(p, 984., 48., 30., 0., INK);
    });
    let booth = sign(&format!("{id} booth"), 512., 64., &|p| {
        rect(p, "#f4f4f1", 0., 0., 512., 64.);
        disc(p, "#2b4f9e", 120., 32., 24.);
        write(p, "i", 120., 33., 38., 20., "#fff", 700);
        write(p, &format!("{}  안내", st.stop.name), 290., 33., 38., 280., "#23303c", 700);
    });
    // Printed once for all stations.
    let machine = sign("Hall ticket machine", 256., 512., &|p| {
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
    let office = sign("Hall office", 256., 64., &|p| {
        rect(p, "#7d868b", 0., 0., 256., 64.);
        disc(p, "#23303c", 38., 32., 20.);
        write(p, "i", 38., 33., 30., 16., "#fff", 700);
        write(p, "고객안전실", 156., 33., 34., 170., "#fff", 700);
    });
    Prints {
        tracks,
        out,
        booth,
        machine,
        office,
    }
}

/// Fare gates, 1.25 m long. Old lines turn three arms, newer ones have
/// flaps that stand open. Nobody has to pay, so arms do not block the way.
/// Returns the ends of the row across the hall.
fn gates(b: &Batch, hall: &Hall, arms: bool, line: u32) -> [f64; 2] {
    const STEEL: u32 = 0xb4b9ba;
    let &Hall { y, gate: g, left, right, .. } = hall;
    let pitch = 0.92;
    let wide = 1.36;
    let from = left + 1.5;
    let to = right - 4.6;
    let lanes = js::max(2., js::min(9., js::floor((to - from - wide) / pitch)));
    let total = lanes * pitch + wide;
    let x0 = (from + to) / 2. - total / 2.;
    let mut posts: Vec<f64> = js::range(0., lanes + 1.).map(|i| x0 + i * pitch).collect();
    posts.push(x0 + total);
    for (i, &x) in posts.iter().enumerate() {
        let end = i == posts.len() - 1;
        for s in [-1., 1.] {
            b.box_(Mat::STEEL, g + s * 0.46, x, y + 0.49, 0.27, 0.98, 0.32, STEEL);
            b.box_(Mat::RUBBER, g + s * 0.622, x, y + 0.8, 0.15, 0.25, 0.012, 0x15191b);
            // Green arrow for the way through, red for the other.
            let open = end || if i % 3 == 0 { s < 0. } else { s > 0. };
            let (lamp, color) = if open { (Mat::LIGHT, 0x35e070) } else { (Mat::RED, 0xffffff) };
            b.box_(lamp, g + s * 0.631, x, y + 0.81, 0.075, 0.075, 0.008, color);
            b.box_(Mat::STEEL, g + s * 0.36, x, y + 0.12, 0.275, 0.24, 0.5, 0x90979a);
        }
        b.box_(Mat::STEEL, g, x, y + 0.72, 0.25, 0.42, 0.68, STEEL);
        b.box_(Mat::STEEL, g, x, y + 1., 0.29, 0.055, 1.27, 0xd4d7d6);
        b.box_(Mat::RUBBER, g + 0.3, x, y + 1.031, 0.2, 0.012, 0.3, 0x20262a);
        if end {
            continue;
        }
        let last = i as f64 == lanes;
        let gap = if last { wide } else { pitch };
        if last || !arms {
            // Low flaps folded back against the housings.
            for o in [0.17, gap - 0.17] {
                b.box_(GATE_ARM, g, x + o, y + 0.74, 0.022, 0.44, 0.3, if last { 0x2f6fb0 } else { 0x31383c });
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
    fence(posts[posts.len() - 1] + 0.17, right - 3.62);
    fence(right - 0.72, right - 0.06);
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
    /// The route map, where no wall of the platform carries one.
    pub map: Option<Sheet>,
}
impl Upstairs {
    pub fn build(&self, c: &Arc<Course>, kit: &Arc<Surfaces>) -> Model {
        let b = Batch::new(c, kit, "Ticket hall");
        build_hall(&b, &self.st, &self.hall, &self.dress, &self.labels);
        if let Some(map) = self.map.as_ref().filter(|map| !kit.has(map.key)) {
            map.paint(kit);
        }
        b.finish()
    }
}
/// Everything above the platform ceiling, apart from the stairs.
pub fn build_hall(b: &Batch, st: &Platform, hall: &Hall, dress: &Dress, labels: &Signs) {
    let &Hall {
        y,
        a,
        z,
        gate,
        left,
        right,
        well: [w0, w1],
        mouths,
        ..
    } = hall;
    let flights = &hall.flights;
    let finish = &dress.finish;
    let code = &*b.course.line.code;
    let paint = paint(code, &st.stop.code);
    let wall = paint.wall.unwrap_or(dress.wall);
    let post = paint.post.unwrap_or(dress.post);
    let slab = paint.floor.unwrap_or(dress.floor);
    let top = y + ROOM;
    let (key, pitch) = (finish.wall.material(), finish.wall.pitch());
    let print = hall_signs(b, st);
    let mut holes: Vec<[f64; 2]> = flights.iter().map(|f| [f.x - f.width / 2. - 0.11, f.x + f.width / 2. + 0.11]).collect();
    js::sort_by(&mut holes, |p, q| p[0] - q[0]);
    // Light falls off slightly between the rows of tubes and towards the walls.
    let lit = |d: f64, _: f64, _: f64| 1.02 + 0.1 * js::cos((d - gate) * PI / 1.5);
    let floor = |u: f64, v: f64, l: f64, r: f64| {
        b.sweep_with(
            PAVING,
            u,
            v,
            &[P(l, y), P(r, y)],
            slab,
            PAVING_PITCH,
            3.2,
            Sweep {
                lum: Some(&lit),
                ..Sweep::default()
            },
        );
    };
    floor(a, w0, left, right);
    floor(w1, z, left, right);
    let mut from = left;
    for &[l, r] in holes.iter().chain([&[right, right]]) {
        floor(w0, w1, from, l);
        from = r;
    }
    // A darker border and bands across the open area.
    let inlay = paint.inlay.unwrap_or(0x77756f);
    let band = |u: f64, v: f64, l: f64, r: f64| b.sweep(PAVING, u, v, &[P(l, y + 0.004), P(r, y + 0.004)], inlay, PAVING_PITCH, 3.2);
    for [l, r] in [[left, left + 0.42], [right - 0.42, right]] {
        band(a, z, l, r);
    }
    let l0 = left + 0.42;
    let r0 = right - 0.42;
    // Whole squares on both sides of the gates, clear of the stairs.
    let fields = [[w1 + 3.2, gate - 1.4], [gate + 1.4, z - 0.8]];
    if matches!(paint.pattern, Pattern::Cross | Pattern::Grid) {
        for d in js::upto(gate + 3.2, z - 1., 4.8) {
            band(d, d + 0.6, l0, r0);
        }
    }
    let odd = |i: usize| (i % 2) as f64;
    match paint.pattern {
        Pattern::Cross => {}
        Pattern::Grid => {
            for x in [left + (right - left) * 0.36, left + (right - left) * 0.64] {
                band(gate + 1.4, z - 0.8, x - 0.2, x + 0.2);
            }
        }
        Pattern::Check => {
            for [u, v] in fields {
                let rows = js::upto(u, f64::INFINITY, 0.8).take_while(|d| d + 0.8 <= v);
                for (i, d) in rows.enumerate() {
                    for x in js::upto(l0 + odd(i) * 0.8, f64::INFINITY, 1.6).take_while(|x| x + 0.8 <= r0) {
                        band(d, d + 0.8, x, x + 0.8);
                    }
                }
            }
        }
        Pattern::Dash => {
            for [u, v] in fields {
                let rows = js::upto(u, f64::INFINITY, 0.6).take_while(|d| d + 0.6 <= v);
                for (i, d) in rows.enumerate() {
                    for x in js::upto(l0 + 0.3 + odd(i) * 0.6, f64::INFINITY, 1.2).take_while(|x| x + 0.5 < r0) {
                        b.face(Mat::BASE, d, x + 0.25, y + 0.005, 0.5, 0.09, 0., inlay, -HALF);
                    }
                }
            }
        }
    }
    // Tactile path from the stairs through the wide gate to both exits.
    let guide = |key: Mat, u: f64, v: f64, l: f64, r: f64| b.sweep(key, u, v, &[P(l, y + 0.012), P(r, y + 0.012)], TACTILE_TINT, 0.3, 3.2);
    let [x0, x1] = gates(b, hall, matches!(code.as_bytes(), [b'K', b'1'..=b'8', ..]), dress.line);
    let lane = x1 - 0.68;
    for &Flight { x, width, .. } in flights {
        guide(Mat::BUMPS, w1 + 0.3, w1 + 0.6, x - width / 2., x + width / 2.);
        guide(Mat::RIBS, w1 + 0.6, w1 + 2.4, x - 0.15, x + 0.15);
        if js::abs(x - lane) > 0.3 {
            guide(Mat::RIBS, w1 + 2.4, w1 + 2.7, js::min(x, lane) - 0.15, js::max(x, lane) + 0.15);
        }
    }
    guide(Mat::RIBS, w1 + 2.7, gate - 0.9, lane - 0.15, lane + 0.15);
    guide(Mat::RIBS, gate + 0.9, z - 3.3, lane - 0.15, lane + 0.15);
    guide(
        Mat::RIBS,
        z - 3.3,
        z - 3.,
        js::min(lane, mouths[0]) - 0.15,
        js::max(lane, mouths[1]) + 0.15,
    );
    for x in mouths {
        guide(Mat::RIBS, z - 3., z - 0.7, x - 0.15, x + 0.15);
        guide(Mat::BUMPS, z - 0.6, z - 0.3, x - MOUTH_WIDTH / 2., x + MOUTH_WIDTH / 2.);
    }
    // Walls with a black skirting and a stripe of the line colour.
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.sweep(key, a, z, &[P3(x, y, 0.82), P(x, y + 1.2), P3(x, top, 0.92)], wall, pitch, 3.2);
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.012, y), P(x + s * 0.012, y + 0.13)], 0x2a2829, 1., 3.2);
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(x + s * 0.012, top - 0.4), P(x + s * 0.012, top - 0.28)],
            dress.line,
            1.,
            3.2,
        );
    }
    let sheets = Sheets(b);
    // Some halls have stone along the foot of the walls and columns.
    if let Some(dado) = paint.dado {
        for (x, s) in [(left, 1.), (right, -1.)] {
            b.sweep(PAVING, a, z, &[P(x + s * 0.008, y + 0.13), P(x + s * 0.008, y + 1.2)], dado, PAVING_PITCH, 3.2);
        }
        sheets.draw(PAVING, a + 0.008, left, right, y + 0.13, y + 1.2, dado, PAVING_PITCH);
    }
    sheets.draw(key, a, left, right, y, top, wall, pitch);
    sheets.draw(Mat::BASE, a + 0.012, left, right, y, y + 0.13, 0x2a2829, 1.);
    from = left;
    let head = y + 2.48;
    for x in mouths.into_iter().chain([right + MOUTH_WIDTH / 2.]) {
        let l = x - MOUTH_WIDTH / 2.;
        sheets.draw(key, z, from, l, y, top, wall, pitch);
        sheets.draw(Mat::BASE, z - 0.012, from, l, y, y + 0.13, 0x2a2829, 1.);
        if let Some(dado) = paint.dado.filter(|_| l - from > 0.01) {
            sheets.draw(PAVING, z - 0.008, from, l, y + 0.13, y + 1.2, dado, PAVING_PITCH);
        }
        if l < right {
            sheets.draw(key, z, l, l + MOUTH_WIDTH, head, top, wall, pitch);
        }
        from = l + MOUTH_WIDTH;
    }
    // Suspended panels, cross tubes in rows.
    let glow = |d: f64, _: f64, _: f64| 1.4 + 0.12 * js::cos((d - gate) * PI / 1.5);
    b.sweep_with(
        CEILING,
        a,
        z,
        &[P(left, top), P(right, top)],
        paint.ceiling.unwrap_or(dress.ceiling),
        CEILING_PITCH,
        1.5,
        Sweep {
            lum: Some(&glow),
            ..Sweep::default()
        },
    );
    let tubes = js::max(3., js::round((right - left) / 3.4));
    for d in js::upto(gate - js::floor((gate - a - 1.) / 3.) * 3., z - 0.8, 3.) {
        for i in js::range(0., tubes) {
            let x = left + (right - left) * (i + 0.5) / tubes;
            // Swept, as a box would drop a shadow on the floor below.
            b.sweep(
                Mat::STEEL,
                d - 0.15,
                d + 0.15,
                &[P(x - 0.66, top), P(x - 0.66, top - 0.045), P(x + 0.66, top - 0.045), P(x + 0.66, top)],
                0xc6c9c8,
                1.,
                3.2,
            );
            b.box_(Mat::LAMP, d, x, top - 0.052, 1.22, 0.02, 0.2, 0xe8f0ff);
            // No reflection hangs over the open stairs.
            if d < w0 - 1. || d > w1 + 1. || !flights.iter().any(|f| js::abs(x - f.x) < f.width / 2. + 1.7) {
                b.face(GLINT, d, x, y + 0.02, 3.2, 1.9, 0., 0xe8f0ff, -HALF);
            }
        }
    }
    columns(b, hall, dress, post, &paint);
    // Tiled parapets round the stairs, with a rail on top.
    for &[l, r] in &holes {
        for (x, s) in [(l, -1.), (r, 1.)] {
            b.sweep(
                key,
                w0,
                w1,
                &[P(x, y - 0.55), P(x, y + 1.02), P(x + s * 0.12, y + 1.02), P(x + s * 0.12, y)],
                wall,
                pitch,
                3.2,
            );
            b.sweep(
                Mat::STEEL,
                w0,
                w1,
                &[
                    P(x + s * 0.03, y + 1.02),
                    P(x + s * 0.03, y + 1.07),
                    P(x + s * 0.09, y + 1.07),
                    P(x + s * 0.09, y + 1.02),
                ],
                0xc3c8c9,
                1.,
                3.2,
            );
            sheets.draw(key, w1, js::min(x, x + s * 0.12), js::max(x, x + s * 0.12), y, y + 1.02, wall, pitch);
        }
        sheets.draw(key, w0, l - 0.12, r + 0.12, y - 0.55, y + 1.02, wall, pitch);
        sheets.draw(key, w0 - 0.12, l - 0.12, r + 0.12, y, y + 1.02, wall, pitch);
        b.box_(Mat::STEEL, w0 - 0.06, (l + r) / 2., y + 1.045, r - l + 0.24, 0.05, 0.14, 0xc3c8c9);
    }
    if !paint.open {
        booth(b, hall, paint.booth.unwrap_or(0x8f7e70), print.booth);
    }
    // Suspended signs over the gates. Each side reads its own.
    let hang = |d: f64, x: f64, h: f64, w: f64, tall: f64, front: Option<Mat>, rear: Option<Mat>| {
        b.box_(Mat::RUBBER, d, x, h, w + 0.06, tall + 0.06, 0.12, 0x24282b);
        if let Some(front) = front {
            b.face(front, d - 0.064, x, h, w, tall, 0., WHITE, 0.);
        }
        if let Some(rear) = rear {
            b.face(rear, d + 0.064, x, h, w, tall, PI, WHITE, 0.);
        }
        for o in [-0.42, 0.42] {
            b.box_(
                Mat::STEEL,
                d,
                x + o * w,
                (h + tall / 2. + top) / 2.,
                0.035,
                top - h - tall / 2.,
                0.035,
                0x7f888b,
            );
        }
    };
    let span = js::min(8.8, x1 - x0 + 0.8);
    let centre = (x0 + x1) / 2.;
    hang(gate + 1.1, centre, y + 2.42, span, span / 16., None, Some(print.tracks));
    hang(
        gate - 1.1,
        centre,
        y + 2.42,
        span * 0.72,
        span * 0.72 * 96. / 1024.,
        Some(print.out),
        None,
    );
    for &Flight { x, .. } in flights {
        hang(w1 + 0.5, x, y + 2.45, 3.2, 0.3, Some(print.out), None);
        b.face(print.tracks, w1 + 0.566, x, y + 2.45, 3.2, 0.2, PI, WHITE, 0.);
    }
    for x in mouths {
        hang(z - 1.6, x, y + 2.5, 2.7, 0.253, Some(print.out), None);
    }
    b.box_(Mat::RUBBER, gate + 2.7, centre, y + 2.44, 2.46, 0.75, 0.17, 0x131719);
    b.face(labels.led, gate + 2.79, centre, y + 2.44, 2.38, 0.67, PI, WHITE, 0.);
    for o in [-0.8, 0.8] {
        b.box_(
            Mat::STEEL,
            gate + 2.7,
            centre + o,
            (y + 2.8 + top) / 2.,
            0.035,
            top - y - 2.8,
            0.035,
            0x7f888b,
        );
    }
    // Ticket machines, prints and the network map along the walls.
    for i in js::range(0., 4.) {
        let d = gate + 3. + i * 0.94;
        b.box_(Mat::PAINT, d, left + 0.36, y + 0.95, 0.68, 1.9, 0.9, 0x24406f);
        b.face(print.machine, d, left + 0.704, y + 0.97, 0.84, 1.68, HALF, WHITE, 0.);
    }
    let board = |d: f64, s: f64, key: Mat, w: f64, h: f64| {
        let x = if s > 0. { left } else { right };
        b.box_(Mat::STEEL, d, x + s * 0.03, y + 1.55, 0.06, h + 0.1, w + 0.1, 0x5e666b);
        b.face(key, d, x + s * 0.066, y + 1.55, w, h, s * HALF, WHITE, 0.);
    };
    board(gate + 9.6, 1., labels.map, 4.4, 1.1);
    board(gate - 4.4, -1., labels.map, 4.4, 1.1);
    const ADS: [Mat; 4] = [mat("ad0"), mat("ad1"), mat("ad2"), mat("ad3")];
    for (i, ad) in ADS.into_iter().enumerate() {
        board(gate + 5.6 + i as f64 * 2.1, -1., ad, 1.5, 1.5);
    }
    for (i, &ad) in ADS[1..3].iter().enumerate() {
        board(gate - 3.4 - i as f64 * 2.1, 1., ad, 1.5, 1.5);
    }
    // Staff room, extinguishers and a hydrant.
    let door = z - 2.6;
    b.box_(Mat::STEEL, door, right - 0.03, y + 1.12, 0.06, 2.24, 1.86, 0x8a9296);
    for o in [-0.45, 0.45] {
        b.box_(Mat::PAINT, door + o, right - 0.065, y + 1.05, 0.05, 2.08, 0.86, paint.door.unwrap_or(0x6d777c));
    }
    b.face(print.office, door, right - 0.1, y + 2.36, 1.5, 0.34, -HALF, WHITE, 0.);
    b.box_(Mat::PAINT, door - 1.9, right - 0.09, y + 0.75, 0.18, 1.3, 0.72, 0xc9cccb);
    b.box_(Mat::RED, door - 1.9, right - 0.19, y + 1.52, 0.05, 0.11, 0.11, 0xffffff);
    for d in [gate + 7.6, gate - 6.6] {
        b.pole(Mat::PAINT, d, left + 0.2, y + 0.3, 0.085, 0.5, 0xb0231c);
    }
    exits(b, hall, wall, finish.wall);
}
/// Two rows of columns clear of the stairs, the gates and the way out.
fn columns(b: &Batch, hall: &Hall, dress: &Dress, post: u32, paint: &Paints) {
    let &Hall {
        y,
        a,
        z,
        gate,
        left,
        right,
        well: [w0, w1],
        ..
    } = hall;
    let top = y + ROOM;
    let island = hall.flights.len() == 1;
    let off = (right - left) * if island { 0.27 } else { 0.34 };
    let r = dress.finish.radius * 0.95;
    let tiled = dress.finish.clad == Clad::Tile;
    let skin = if dress.finish.clad == Clad::Steel { Mat::STEEL } else { Mat::BASE };
    for k in js::range(0., 8.) {
        for s in [-1., 1.] {
            let d = gate + s * 3.9 + s * k * 7.;
            if d < a + 1.2 || d > z - 2.4 {
                continue;
            }
            for x in [left + off, right - off] {
                // None stands in the way of the stairs, where islands lie off the middle.
                let blocks = |f: &Flight| js::abs(x - f.x) < f.width / 2. + r + 0.3;
                if d > w0 - r - 0.2 && d < w1 + 1.5 && hall.flights.iter().any(blocks) {
                    continue;
                }
                let part = |key: Mat, at: f64, tall: f64, grow: f64, color: u32| {
                    if dress.round {
                        b.pole(key, d, x, at, r + grow, tall, color);
                    } else {
                        b.box_(key, d, x, at, (r + grow) * 1.6, tall, (r + grow) * 1.6, color);
                    }
                };
                if tiled {
                    // The tiles keep their size on every column.
                    let q = if dress.round { r } else { r * 0.8 };
                    let tile = mat(if dress.round { "post-tile" } else { "post-tile-flat" });
                    let wide = r * if dress.round { 2. } else { 1.6 };
                    b.place(&tile_shaft(q, ROOM, dress.round), tile, d, x, y + ROOM / 2., wide, ROOM, wide, post);
                } else {
                    part(skin, y + ROOM / 2., ROOM, 0., post);
                }
                part(Mat::BASE, y + 0.07, 0.14, 0.012, 0x2a2829);
                part(Mat::STEEL, top - 0.04, 0.08, 0.02, 0x9a9c9d);
                if let Some(stripe) = paint.stripe {
                    for at in [0.62, 2.24] {
                        part(Mat::PAINT, y + at, 0.2, 0.006, stripe);
                    }
                }
                if let Some(dado) = paint.dado {
                    part(Mat::BASE, y + 0.67, 1.06, 0.004, dado);
                }
                b.face(Mat::SHADOW, d, x, y + 0.016, 2., 2., 0., 0xffffff, -HALF);
                // A round bench hugs the second pair of columns outside the gates.
                if s > 0. && k == 1. && dress.round {
                    b.pole(Mat::STEEL, d, x, y + 0.2, r + 0.24, 0.4, 0x8d9294);
                    b.pole(Mat::PAINT, d, x, y + 0.425, r + 0.46, 0.05, 0x9a6f45);
                }
            }
        }
    }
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
    let [w0, w1] = hall.well;
    let end = w1 + 2.4;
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
            let built = buried.then(|| upstairs.build(&c, &kit));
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
