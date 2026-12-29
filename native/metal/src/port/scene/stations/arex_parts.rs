//! src/scene/stations/arex-parts.ts
use crate::course::{Course, Platform};
use crate::geom::{Shade, color};
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::airport_stations::DAYLIGHT;
use crate::scene::geometry::*;
use crate::scene::nine_signs::SignKey;
use crate::scene::open_concrete;
use crate::scene::open_station::Apron;
use crate::scene::props::placing::platform::ends_arex;
use crate::scene::signs::Signs;
use crate::scene::way::siding_at;

#[derive(Clone, Copy)]
pub struct Shed<'a> {
    pub b: &'a Batch,
    pub st: &'a Platform,
    pub aprons: &'a [Apron],
    pub labels: &'a Signs,
    pub a: f64,
    pub z: f64,
    pub f: f64,
    pub gap: f64,
    pub anchor: Option<f64>,
    pub seat: Option<Seat>,
}
/// Where the origin of the model lies on another line, and which way it runs
/// there.
#[derive(Clone, Copy)]
pub struct Seat {
    pub d: f64,
    pub run: f64,
    pub x: f64,
    pub turn: f64,
}

// Lateral offsets of the station models are given for the airport-bound
// course. The return course sees the same buildings from the other end.
pub fn along(s: &Shed, t: f64) -> f64 {
    s.seat.map_or(s.st.d + t * s.b.course.dir, |p| p.d + t * p.run)
}
pub fn across(s: &Shed, q: f64) -> f64 {
    match s.seat {
        Some(p) => p.x + q * p.turn,
        None if s.b.course.dir > 0. => q,
        None => s.anchor.unwrap_or(s.gap) - q,
    }
}
/// Half the distance between the outermost tracks. Trains call at the inner
/// pair where the passing loops run round the outside of the islands.
pub fn half_yard(s: &Shed) -> f64 {
    let siding = if s.st.siding.is_some() { siding_at(&s.b.course, s.st.d) } else { 0. };
    s.gap / 2. - js::min(0., siding)
}
pub fn turn_of(s: &Shed) -> f64 {
    s.seat.map_or(s.b.course.dir, |p| p.turn)
}

/// A straight member in the cross-section, with its depth kept vertical.
#[allow(clippy::too_many_arguments)]
pub fn beam(b: &Batch, key: Mat, d: f64, x: f64, y: f64, xx: f64, yy: f64, depth: f64, length: f64, color: u32) {
    let turn = if xx == x { HALF } else { js::atan((yy - y) / (xx - x)) };
    b.box_r(key, d, (x + xx) / 2., (y + yy) / 2., js::hypot(&[xx - x, yy - y]), depth, length, color, 0., 0., turn);
}

/// Door centres of the train standing at the stopping mark.
pub fn doorways(c: &Course, st: &Platform) -> Vec<f64> {
    let train = &c.line.train;
    let mut out = vec![];
    for i in js::range(0., train.count) {
        out.extend(train.doors_of(i as usize).map(|dz| c.shift(c.car(st.d, i), -dz)));
    }
    js::sort_by(&mut out, |a, b| a - b);
    out
}

#[allow(clippy::too_many_arguments)]
pub fn post(b: &Batch, d: f64, x: f64, f: f64, top: f64, r: f64, color: u32, foot: u32, plinth: f64) {
    b.pole(Mat::PAINT, d, x, (f + top) / 2., r, top - f, color);
    b.pole(Mat::PAINT, d, x, f + plinth / 2., r + 0.012, plinth, foot);
    b.face(Mat::SHADOW, d, x, f + 0.03, r * 7., r * 9., 0., 0xffffff, -HALF);
}

/// Granite blocks with a timber top stand in a row, one to a seat.
pub fn stools(b: &Batch, d: f64, x: f64, f: f64, count: f64, wood: u32) {
    for i in js::range(0., count) {
        let at = d + (i - (count - 1.) / 2.) * 1.02;
        b.box_(Mat::BASE, at, x, f + 0.2, 0.42, 0.4, 0.5, 0xc3c1bb);
        b.box_(Mat::PAINT, at, x, f + 0.425, 0.46, 0.05, 0.54, wood);
    }
}

/// A board across the platform, read from both ends.
#[allow(clippy::too_many_arguments)]
pub fn cross_board(b: &Batch, key: SignKey, d: f64, x: f64, y: f64, w: f64, h: f64, roof: f64) {
    b.box_(Mat::PAINT, d, x, y, w + 0.09, h + 0.08, 0.15, 0x22262b);
    for s in [-1., 1.] {
        b.face(key, d + s * (0.081 + b.print_gap(d)), x, y, w, h, if s > 0. { PI } else { 0. }, WHITE, 0.);
        b.box_(Mat::STEEL, d, x + s * w * 0.36, (roof + y) / 2., 0.036, roof - y, 0.036, 0x33383c);
    }
}
/// Lit blue board naming the end of the line, with the arrow towards the track
/// on either face. k points from that track to the platform. Photos 1, 6257,
/// 6509, 6514 and 43819.
#[allow(clippy::too_many_arguments)]
pub fn way_board(&Shed { b, st, labels, .. }: &Shed, d: f64, x: f64, y: f64, w: f64, h: f64, roof: f64, k: f64, own: bool) {
    b.box_(Mat::PAINT, d, x, y, w + 0.09, h + 0.08, 0.15, 0x2b3f66);
    let [right, left] = if own { [Some(labels.platform), labels.far_platform] } else { [labels.back_platform, labels.far_back_platform] };
    for e in [-1., 1.] {
        let key = if k * e * b.course.layout_sign(st.d) > 0. { right } else { left };
        b.face(key.unwrap_or(labels.platform), d + e * (0.081 + b.print_gap(d)), x, y, w, h, if e > 0. { PI } else { 0. }, WHITE, 0.);
        b.box_(Mat::STEEL, d, x + e * w * 0.36, (roof + y) / 2., 0.036, roof - y, 0.036, 0x33383c);
    }
}
/// The station name between two hangers, read from either platform edge.
pub fn name_board(b: &Batch, labels: &Signs, st: &Platform, d: f64, x: f64, y: f64, roof: f64) {
    b.box_(Mat::PAINT, d, x, y, 0.13, 0.7, 3.05, 0x1f2327);
    for s in [-1., 1.] {
        b.face(labels.name_for(s == st.side), d, x + s * (0.072 + b.print_gap(d)), y, 2.96, 0.62, s * HALF, WHITE, 0.);
        b.box_(Mat::STEEL, d + s * 1.1, x, (roof + y) / 2., 0.036, roof - y, 0.036, 0x33383c);
    }
}

pub fn ends(s: &Shed) {
    let &Shed { b, st, a, z, f, .. } = s;
    let roof = |x: f64| if st.stop.code == "A08" { super::arex_unseo::unseo_height(s, x) } else { f64::INFINITY };
    for &Apron { left, right, fence } in s.aprons {
        let w = right - left;
        let m = (left + right) / 2.;
        for end in [a, z] {
            b.box_(Mat::BASE, end, m, (f - 0.51) / 2., w, f + 0.51, 0.16, 0x777875);
            b.box_(Mat::BASE, end, m, f - 0.085, w, 0.161, 0.18, 0xc9ccc8);
            if ends_arex::close(b, &st.stop.code, end, js::sign(end - (a + z) / 2.), [left, right], fence, f, &roof) {
                continue;
            }
            for h in [0.42, 0.8, 1.18] {
                b.box_(Mat::STEEL, end, m, f + h, w, 0.04, 0.04, 0xb4babc);
            }
            let n = js::ceil(w / 1.4);
            for j in js::range_to(0., n) {
                b.box_(Mat::STEEL, end, left + 0.043 + j * (w - 0.086) / n, f + 0.6, 0.05, 1.2, 0.05, 0xa2a8aa);
            }
        }
    }
}

/// The studs at one door of the airport railway. The triangles stand between
/// the studs and the sill, the middle one with its back to the door: photos
/// 36893, 36891, 35963, 34187, 40821, 40372, 40832 and 36555. Magongnaru prints them
/// on the studs instead (#39347).
pub fn door_studs<'a>(b: &Batch, d: f64, at: &dyn Fn(f64) -> f64, f: f64, printed: bool, color: impl Into<Shade<'a>>) {
    let s = js::sign(at(1.) - at(0.));
    let near = 0.62;
    // On the studs, or on the stone and its dark bands.
    let on = if printed { 0.012 } else { 0.0115 };
    let row = [P(at(near), f + 0.0105), P(at(near + 0.3), f + 0.0105)];
    b.sweep_with(Mat::OCHRE_BUMPS, d - 0.9, d + 0.9, &row, color, 0.3, 2., Sweep { uv_origin: d, ..Sweep::default() });
    for o in [-0.72, 0., 0.72] {
        let q = d + o;
        let foot = match (printed, o == 0.) {
            (true, false) => near + 0.297,
            (true, true) => near + 0.003,
            (false, false) => near - 0.01,
            (false, true) => 0.34,
        };
        let long = (if o == 0. { s } else { -s }) * if printed { 0.13 } else { 0.17 };
        let stretch = |t: f64| js::max(0., 1. - js::abs(t - q) / 0.13);
        let form = Sweep { shift: Some(&|_| at(foot)), stretch: Some(&stretch), ..Sweep::default() };
        b.sweep_with(Mat::PAINT, q - 0.13, q + 0.13, &[P(0., f + on), P(long, f + on)], 0x2d3034, 1., 0.13, form);
    }
}

/// Warning tiles in front of the screen doors, and dark bands in the floor.
pub fn paving(s: &Shed, bands: f64, color: u32) {
    let &Shed { b, a, z, f, .. } = s;
    let doors = doorways(&b.course, s.st);
    for &Apron { left, right, fence } in s.aprons {
        for side in [-1., 1.] {
            if fence == side {
                continue;
            }
            let edge = if side < 0. { left } else { right };
            for &d in &doors {
                door_studs(b, d, &|u| edge - side * u, f, false, 0xffffff);
            }
        }
        // Unseo and Geomam have a guide strip along the doors (photos 412,
        // 46909 and 974). At Geomam it runs just behind the studs; the
        // distance is an estimate from the picture.
        let strip = match &*s.st.stop.code {
            "A07" => Some(1.2),
            "A08" => Some(1.95),
            _ => None,
        };
        if let Some(off) = strip {
            for side in [-1., 1.].into_iter().filter(|side| fence != *side) {
                let x = (if side < 0. { left } else { right }) - side * off;
                b.sweep(Mat::OCHRE_RIBS, a, z, &[P(x - 0.15, f + 0.0105), P(x + 0.15, f + 0.0105)], 0xffffff, 0.3, 3.2);
            }
        }
        if bands == 0. {
            continue;
        }
        let w = right - left - 2. * 0.95;
        for d in js::upto(a + bands / 2., z, bands) {
            b.box_(Mat::BASE, d, (left + right) / 2., f + 0.004, w, 0.012, 0.42, color);
        }
    }
}

/// Paired luminaires on either side of a column.
pub fn lamps(b: &Batch, d: f64, x: f64, y: f64, reach: f64) {
    for s in [-1., 1.] {
        b.box_(Mat::STEEL, d, x + s * reach / 2., y + 0.09, reach, 0.05, 0.07, 0xb7bec1);
        b.pole(Mat::PAINT, d, x + s * reach, y + 0.05, 0.17, 0.12, 0xc6cccf);
        b.pole(Mat::LAMP, d, x + s * reach, y - 0.03, 0.15, 0.04, 0xf3f7fb);
    }
}

pub type Point = [f64; 2];
/// Points of a barrel roof, from the left springing to the right one.
pub fn barrel(centre: f64, r: f64, base: f64, rise: f64, power: f64, n: f64) -> Vec<Point> {
    let at = |i: f64| {
        let t = PI * (1. - i / n);
        let x = js::cos(t);
        let y = js::sin(t);
        [centre + r * js::sign(x) * js::pow(js::abs(x), 2. / power), base + rise * js::pow(js::max(0., y), 2. / power)]
    };
    js::range_to(0., n).map(at).collect()
}
/// Height of a barrel at one offset from its centre line.
pub fn barrel_height(x: f64, r: f64, base: f64, rise: f64, power: f64) -> f64 {
    base + rise * js::pow(js::max(0., 1. - js::pow(js::abs(x / r), power)), 1. / power)
}

/// A point `drop` metres inside the skin, towards `mid`.
fn inside([x, y]: Point, mid: Point, drop: f64) -> Point {
    let l = js::or(js::hypot(&[mid[0] - x, mid[1] - y]), 1.);
    [x + (mid[0] - x) * drop / l, y + (mid[1] - y) * drop / l]
}
const MILKY: Mat = mat("milky-glass");
/// One bay of a roof. Skylights leave theirs open.
pub enum Skin {
    Glass(u32),
    /// Tinted panes that hide most of what lies behind them.
    Tinted(u32),
    Solid {
        outer: u32,
        inner: u32,
    },
}
/// The underside of a roof only receives the brown light from the ground.
/// Cool the lining and raise it to the grey of the photographs.
fn cool(c: u32) -> u32 {
    let scale = |v: u32, k: f64| js::round(v as f64 * k) as u32;
    scale(c >> 16, 0.82) << 16 | scale(c >> 8 & 255, 0.935) << 8 | c & 255
}
pub const LINING_LIGHT: f64 = 3.4;
/// Panels between the ribs. The lining hangs just inside the weather skin.
pub fn shell(b: &Batch, [a, z]: [f64; 2], points: &[Point], skin: impl Fn(f64) -> Option<Skin>, mid: Point, light: f64) {
    for (i, pair) in points.windows(2).enumerate() {
        let (p, q) = (pair[0], pair[1]);
        let line = [P(p[0], p[1]), P(q[0], q[1])];
        match skin(i as f64) {
            None => {}
            Some(Skin::Glass(color)) => b.sweep(Mat::GLASS, a, z, &line, color, 1., 3.2),
            Some(Skin::Tinted(tone)) => {
                // Milky panes, bright in the sun and sea green in the shade.
                if !WEB_LOOK && !b.kit.has(MILKY) {
                    let pane = Material { transparent: true, opacity: 0.56, roughness: 0.22, metalness: 0.05, ..Material::standard() };
                    b.kit.set("milky-glass", pane);
                }
                b.sweep(if WEB_LOOK { Mat::GLASS } else { MILKY }, a, z, &line, tone, 1., 3.2);
            }
            Some(Skin::Solid { outer, inner }) => {
                b.sweep(open_concrete::sheet(b, &line), a, z, &line, outer, 1., 3.2);
                let lining = [q, p].map(|p| inside(p, mid, 0.06)).map(|[x, y]| P3(x, y, light));
                b.sweep(Mat::BASE, a, z, &lining, cool(inner), 1., 3.2);
            }
        }
    }
}
/// Milky polycarbonate between the ribs. The airport stations change this
/// light with the hour, and only instances share their material.
pub fn skylight(b: &Batch, a: f64, z: f64, p: Point, q: Point, n: f64) {
    if !b.kit.has(DAYLIGHT) {
        b.kit.set("arex-skylight", Material { color: color(0xc5e7ff), ..Material::basic() });
    }
    let l = (z - a) / n;
    for i in js::range(0., n) {
        beam(b, DAYLIGHT, a + (i + 0.5) * l, p[0], p[1], q[0], q[1], 0.03, l - 0.09, 0xf6f0e4);
    }
}
/// One rib that follows the same points, drop metres inside the skin.
pub fn rib(b: &Batch, d: f64, points: &[Point], mid: Point, drop: f64, r: f64, color: u32) {
    let at = |p: Point| {
        let [x, y] = inside(p, mid, drop);
        b.coord(d, x, y)
    };
    for pair in points.windows(2) {
        b.rod(Mat::PAINT, at(pair[0]), at(pair[1]), r, color, if r < 0.13 { 2. * r } else { 0. });
    }
}
