//! src/scene/stations/house-parts.ts
use crate::canvas::{canvas_map, css, hex};
use crate::geom::*;
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, Material, Surfaces, mat};
use crate::scene::geometry::{self, Batch, HALF};
use super::roof_tops::Top;
use crate::scene::wayside::cross_section;
use std::cell::{Cell, RefCell};
use std::sync::Arc;

/// Where a building stands. Local metres: u along the track, v from the
/// footprint's centre away from the track, y above the forecourt.
pub struct Site<'a> {
    pub b: &'a Batch,
    pub stop: &'a Stop,
    /// Numbers of the exits, where the map has them.
    pub exits: &'a [&'static str],
    pub x: f64,
    pub z: f64,
    pub base: f64,
    /// Unit vectors of u and v.
    pub along: [f64; 2],
    pub out: [f64; 2],
    pub yaw: f64,
    /// `b.face` from u, v and a height above the forecourt.
    pub d: f64,
    pub q: f64,
    pub s: f64,
    /// Whether the house stands at an angle to the rails.
    pub turned: bool,
    pub rail: f64,
    /// Half length and front of the parts that touch the ground.
    pub half: Cell<f64>,
    pub front: Cell<f64>,
    /// What has been drawn so far, for the finish of the flat roofs.
    pub blocks: RefCell<Vec<Top>>,
    pub slopes: RefCell<Vec<Top>>,
}
pub type Spot = [f64; 3];
#[allow(clippy::too_many_arguments)]
impl Site<'_> {
    pub fn at(&self, [u, v, y]: Spot) -> Vector3 {
        let ([tx, tz], [ox, oz]) = (self.along, self.out);
        v3(self.x + tx * u + ox * v, self.base + y, self.z + tz * u + oz * v)
    }
    pub fn box_(&self, key: Mat, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32) {
        if y - high / 2. < 2. {
            self.half.set(js::max(self.half.get(), js::abs(u) + along / 2.));
            self.front.set(js::max(self.front.get(), v + deep / 2.));
        }
        self.blocks.borrow_mut().push(Top { u, v, y: y + high / 2., along, deep, high, color });
        let o = self.at([u, v, y]);
        self.b.block(key, o.x, o.y, o.z, deep, high, along, color, self.yaw);
    }
    /// Three or four corners.
    pub fn quad(&self, color: u32, p: &[Spot]) {
        self.slopes.borrow_mut().push(Top::round(p));
        let [e, f, g] = [0, 1, 2].map(|i| self.at(p[i]));
        self.b.quad(Mat::BASE, e, f, g, p.get(3).map_or(g, |&h| self.at(h)), color, 2.);
    }
    pub fn rod(&self, e: Spot, f: Spot, r: f64, color: u32) {
        self.b.rod(Mat::BASE, self.at(e), self.at(f), r, color, if r < 0.1 { 1.8 * r } else { 0. });
    }
    pub fn sign(&self, key: Mat, u: f64, v: f64, y: f64, w: f64, h: f64) {
        self.letter(key, u, v, y, w, h, self.s * HALF);
    }
    /// Lettering turned towards the tracks.
    pub fn sign_back(&self, key: Mat, u: f64, v: f64, y: f64, w: f64, h: f64) {
        self.letter(key, u, v, y, w, h, -self.s * HALF);
    }
    fn letter(&self, key: Mat, u: f64, v: f64, y: f64, w: f64, h: f64, yaw: f64) {
        if self.turned {
            let (o, c) = (self.at([u, v, y]), &self.b.course);
            let (d, x) = cross_section(c, o.x, o.z, self.d);
            let p = c.frame(d);
            let way = js::sign(yaw) * self.s;
            let yaw = (js::atan2(self.out[0] * way, self.out[1] * way) - p.yaw) * c.layout_sign(d);
            return self.b.face(key, d, x, o.y - p.y, w, h, yaw, geometry::WHITE, 0.);
        }
        let d = self.d + self.b.course.dir * u;
        self.b.face(key, d, self.q + self.s * v, self.base - self.rail + y, w, h, yaw, geometry::WHITE, 0.);
    }
}
/// What the shared parts draw into: a site, or its mirror image.
#[allow(clippy::too_many_arguments)]
pub trait Plan {
    fn box_(&self, key: Mat, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32);
    fn quad(&self, color: u32, p: &[Spot]);
    fn rod(&self, e: Spot, f: Spot, r: f64, color: u32);
}
impl Plan for Site<'_> {
    fn box_(&self, key: Mat, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32) {
        Site::box_(self, key, u, v, y, along, deep, high, color);
    }
    fn quad(&self, color: u32, p: &[Spot]) {
        Site::quad(self, color, p);
    }
    fn rod(&self, e: Spot, f: Spot, r: f64, color: u32) {
        Site::rod(self, e, f, r, color);
    }
}
/// A plan written as seen from the square, with u to the right, for houses on
/// the side where the tracks run the other way.
pub struct FromSquare<'a>(pub &'a Site<'a>);
#[allow(clippy::too_many_arguments)]
impl Plan for FromSquare<'_> {
    fn box_(&self, key: Mat, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32) {
        self.0.box_(key, -u, v, y, along, deep, high, color);
    }
    fn quad(&self, color: u32, p: &[Spot]) {
        // Reversed, so that the faces still look outwards.
        let p: Vec<_> = p.iter().rev().map(|&[u, v, y]| [-u, v, y]).collect();
        self.0.quad(color, &p);
    }
    fn rod(&self, [u, v, y]: Spot, [w, x, z]: Spot, r: f64, color: u32) {
        self.0.rod([-u, v, y], [-w, x, z], r, color);
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Axis {
    U,
    V,
}
pub const GABLE: u32 = 0xd9a04a;
pub const RAFTER: [u32; 2] = [0x8f5c1d, 0xd8962e];
/// Rows of cover tiles across one quad of a roof.
const ROWS: f64 = 3.;
/// Fired roof tiles: a round cover tile between two hollow ones. The picture is
/// one row wide, 0.3 m (an estimate). Smaller copies of it melt into one
/// grey, so a roof far off has no stripes.
fn roof_clay(kit: &Surfaces) -> Mat {
    let key = mat("roof-clay");
    if !kit.has(key) {
        let map = Some(Arc::new(canvas_map(128., 128., |p, w, h| {
            let shade = |x: f64| {
                // Offset from the crown of the cover tile, which is half the row.
                let k = js::abs(x / w - 0.5) / 0.25;
                if k < 1. { 74. + 44. * js::sqrt(1. - k * k) } else { 46. + 24. * (k - 1.) }
            };
            for i in 0..128 {
                let v = js::round(shade(i as f64 + 0.5)) as u32;
                p.set_fill_style(hex(v << 16 | (v + 3) << 8 | (v + 8)));
                p.fill_rect(i as f64, 0., 1., h);
            }
            // Each tile laps over the one below.
            p.set_fill_style(css("#15171a70"));
            p.fill_rect(w * 0.25, 0., w * 0.5, 6.);
            p.fill_rect(0., h * 0.5, w * 0.25, 6.);
            p.fill_rect(w * 0.75, h * 0.5, w * 0.25, 6.);
        }).repeating()));
        kit.set("roof-clay", Material { map: map.clone(), bump_map: map, bump_scale: 0.03, roughness: 0.78, ..Material::standard() });
    }
    key
}
// A tiled hip-and-gable roof with lifted corners, its ridge along `axis`.
#[allow(clippy::too_many_arguments)]
pub fn tiled(s: &Site, cu: f64, cv: f64, a: f64, b: f64, eave: f64, ridge: f64, axis: Axis, gable: u32, rafter: [u32; 2]) {
    // No flat roof lies bare under the tiles.
    let (along, deep) = if axis == Axis::U { (2. * a, 2. * b) } else { (2. * b, 2. * a) };
    s.slopes.borrow_mut().push(Top { u: cu, v: cv, y: ridge, along, deep, ..Top::default() });
    let hip = 0.44;
    let clay = roof_clay(&s.b.kit);
    let put = |x: f64, y: f64, h: f64| if axis == Axis::U { [cu + x, cv + y, h] } else { [cu + y, cv + x, h] };
    let rise = |t: f64| eave + (ridge - eave) * (0.6 * t + 0.4 * t * t);
    let lift = |k: f64, t: f64| 0.62 * js::pow(js::abs(k), 5.) * js::pow(1. - t, 2.);
    let reach = |t: f64| a - b * js::min(t, hip);
    let tiles = |columns: f64, steps: &[f64], place: &dyn Fn(f64, f64) -> [f64; 3]| {
        for i in js::range(0., columns) {
            for j in js::range(1., steps.len() as f64) {
                let p = 2. * i / columns - 1.;
                let q = 2. * (i + 1.) / columns - 1.;
                let t = steps[(j - 1.) as usize];
                let v = steps[j as usize];
                let [e, f, g, h] = [place(p, t), place(q, t), place(q, v), place(p, v)].map(|c| s.at(c));
                s.b.quad(clay, e, f, g, h, 0xffffff, js::max(0.01, e.distance_to(f) / ROWS));
            }
        }
    };
    let slope = [0., 1., 2., 3., 4., 5.].map(|j| j / 5.);
    let low = [0., hip / 2., hip];
    let long = js::round(2. * a / ROWS / 0.3);
    let short = js::round(2. * b / ROWS / 0.3);
    for o in [-1., 1.] {
        tiles(long, &slope, &|k, t| put(k * reach(t), o * b * (1. - t), rise(t) + lift(k, t)));
        tiles(short, &low, &|k, t| put(o * reach(t), k * b * (1. - t), rise(t) + lift(k, t)));
        // Pediment, with its barge boards.
        let x = o * (reach(hip) - 0.45);
        let w = b * (1. - hip);
        s.quad(gable, &[put(x, -w, rise(hip) - 0.1), put(x, w, rise(hip) - 0.1), put(x, 0., ridge - 0.12)]);
        for k in [-1., 1.] {
            s.rod(put(o * reach(hip), k * w, rise(hip) + 0.08), put(o * reach(hip), 0., ridge + 0.08), 0.17, 0x4a4d52);
            s.rod(
                put(o * reach(hip), k * w, rise(hip) + 0.08),
                put(o * reach(hip / 2.), k * b * (1. - hip / 2.), rise(hip / 2.) + lift(1., hip / 2.) + 0.08),
                0.15,
                0x4a4d52,
            );
            s.rod(
                put(o * reach(hip / 2.), k * b * (1. - hip / 2.), rise(hip / 2.) + lift(1., hip / 2.) + 0.08),
                put(o * a, k * b, eave + 0.7),
                0.15,
                0x4a4d52,
            );
            s.rod(put(o * a, k * b, eave + 0.7), put(o * (a + 0.02), k * (b + 0.02), eave + 0.95), 0.16, 0xdedcd4);
        }
        // Rafters under the eaves.
        let inner = 1.45;
        let under = |columns: f64, place: &dyn Fn(f64, bool) -> [f64; 3]| {
            for i in js::range(0., columns) {
                let p = 2. * i / columns - 1.;
                let q = 2. * (i + 1.) / columns - 1.;
                s.quad(rafter[(i % 2.) as usize], &[place(p, false), place(q, false), place(q, true), place(p, true)]);
            }
        };
        under(long, &|k, near| {
            if near { put(k * (a - inner), o * (b - inner), eave - 0.42) } else { put(k * a, o * b, eave - 0.06 + lift(k, 0.)) }
        });
        under(short, &|k, near| {
            if near { put(o * (a - inner), k * (b - inner), eave - 0.42) } else { put(o * a, k * b, eave - 0.06 + lift(k, 0.)) }
        });
    }
    s.rod(put(-reach(1.), 0., ridge + 0.14), put(reach(1.), 0., ridge + 0.14), 0.24, 0x4a4d52);
}
pub const WHITE: u32 = 0xecece8;
pub const PALE: u32 = 0xdcdfdf;
pub const SLATE: u32 = 0x8fa3a8;
/// Panel joints on a wall facing away from the tracks.
pub fn joints(s: &impl Plan, u: f64, v: f64, along: f64, lo: f64, hi: f64, pitch: f64) {
    for y in js::upto(lo + pitch, hi - 0.2, pitch) {
        s.box_(Mat::BASE, u, v, y, along, 0.03, 0.035, 0xa9adad);
    }
}
/// Glazed front with white mullions, as an opaque reflective tint.
#[allow(clippy::too_many_arguments)]
pub fn glazed(s: &impl Plan, u: f64, v: f64, along: f64, lo: f64, hi: f64, pitch: f64, tint: u32) {
    s.box_(Mat::PAINT, u, v, (lo + hi) / 2., along, 0.12, hi - lo, tint);
    let n = js::max(1., js::round(along / pitch));
    for i in js::range_to(0., n) {
        s.box_(Mat::STEEL, u - along / 2. + along * i / n, v + 0.08, (lo + hi) / 2., 0.09, 0.12, hi - lo, 0xe3e8e8);
    }
    let rows = js::max(1., js::round((hi - lo) / 1.6));
    for i in js::range_to(0., rows) {
        s.box_(Mat::STEEL, u, v + 0.08, lo + (hi - lo) * i / rows, along, 0.1, 0.08, 0xe3e8e8);
    }
}
