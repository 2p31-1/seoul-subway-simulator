//! src/scene/stations/exit-form.ts
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::{Arc, LazyLock};

// Street furniture read from photographs of each exit. Exits that are not
// listed keep the plain shape. Sources in docs/seoul-exit-form.md.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lists<'a> {
    #[serde(borrow)]
    teal: HashSet<&'a str>,
    black: HashSet<&'a str>,
    blue: HashSet<&'a str>,
    slope: HashSet<&'a str>,
    stone: HashSet<&'a str>,
    iron: HashSet<&'a str>,
}
static LISTS: LazyLock<Lists<'static>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../src/seoul/exit-form.json")).unwrap());

#[derive(Clone, Copy, PartialEq)]
pub enum Pole {
    Teal,
    Black,
    /// Korail stations of the Ilsan, Gwacheon and Ansan lines.
    Blue,
}
pub struct ExitForm {
    pub pole: Option<Pole>,
    pub slope: bool,
    pub stone: bool,
    pub iron: bool,
}
pub fn exit_form(e: &Entrance) -> ExitForm {
    let id = &*format!("{}/{}", e.station, e.exit);
    let lists = &*LISTS;
    ExitForm {
        pole: if lists.teal.contains(id) {
            Some(Pole::Teal)
        } else if lists.black.contains(id) {
            Some(Pole::Black)
        } else {
            lists.blue.contains(id).then_some(Pole::Blue)
        },
        slope: lists.slope.contains(id),
        stone: lists.stone.contains(id),
        iron: lists.iron.contains(id),
    }
}
/// `block(mat, u, h, v, width, height, depth, color)`
pub type Block<'a> = &'a dyn Fn(Mat, f64, f64, f64, f64, f64, f64, u32);
/// The entrance's own axes: `u` across the mouth, `v` into the stairs.
pub struct Site<'a> {
    pub point: &'a dyn Fn(f64, f64, f64) -> Vector3,
    pub block: Block<'a>,
    pub ground: &'a dyn Fn(f64, f64) -> f64,
}

/// Canopy that follows the stairs down from the mouth.
pub fn sloped_roof(b: &Batch, e: &Entrance, s: &Site) {
    let (point, block) = (s.point, s.block);
    let (w, l, tint) = (e.width, e.length, e.tint);
    let edge = w / 2. - 0.13;
    let front = -l / 2.;
    let n = 5.;
    let h = |t: f64| 2.9 - 1.42 * js::pow(js::max(0., (t - 0.12) / 0.88), 1.35);
    let at = |u: f64, i: f64, k: f64| point(u, h(i / n) + k, front + l * i / n);
    for i in js::upto(0., n, 1.) {
        b.quad(
            Mat::GLASS,
            at(-w / 2., i, 0.05),
            at(-w / 2., i + 1., 0.05),
            at(w / 2., i + 1., 0.05),
            at(w / 2., i, 0.05),
            tint,
            1.,
        );
        for side in [-1., 1.] {
            let u = side * edge;
            b.rod(Mat::STEEL, at(u, i, 0.), at(u, i + 1., 0.), 0.075, tint, 0.16);
            let (from, to) = (point(u, 1.07, front + l * i / n), point(u, 1.07, front + l * (i + 1.) / n));
            b.quad(Mat::GLASS, from, to, at(u, i + 1., 0.), at(u, i, 0.), 0x87bfc7, 1.);
        }
    }
    for i in js::through(0., n, 1.) {
        let v = js::min(l / 2. - 0.07, js::max(front + 0.07, front + l * i / n));
        let top = h(i / n);
        for side in [-1., 1.] {
            block(Mat::STEEL, side * edge, (1.03 + top) / 2., v, 0.11, top - 1.03, 0.11, tint);
        }
        block(Mat::STEEL, 0., top - 0.02, v, w, 0.1, 0.1, tint);
    }
}

const FACE: [&str; 3] = ["Seoul", "Malgun Gothic", "sans-serif"];
/// Engraved granite posts on both sides of an uncovered stair.
pub fn stone_posts(b: &Batch, e: &Entrance, s: &Site) {
    let key = mat("Seoul exit stone");
    if !b.kit.has(key) {
        let map = canvas_map(64., 192., |c, w, h| {
            c.set_fill_style(css("#b3b0a9"));
            c.fill_rect(0., 0., w, h);
            c.set_fill_style(css("#34332f"));
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_font(Font::new(&FACE, 700, 27.));
            for (i, t) in ["지", "하", "철", "입", "구"].into_iter().enumerate() {
                c.fill_text(t, w / 2., 34. + i as f64 * 31., w);
            }
        });
        b.kit.set("Seoul exit stone", Material { map: Some(Arc::new(map)), roughness: 0.9, ..Material::standard() });
    }
    for side in [-1., 1.] {
        let u = side * (e.width / 2. - 0.17);
        let v = -e.length / 2. + 0.2;
        (s.block)(Mat::BASE, u, 0.72, v, 0.4, 1.44, 0.46, 0xb3b0a9);
        (s.block)(Mat::BASE, u, 1.47, v, 0.31, 0.07, 0.36, 0xa9a69f);
        (s.block)(key, u, 0.83, v - 0.235, 0.33, 1., 0.012, 0xffffff);
    }
}

/// Black cast railing over the low side walls and across the far end.
pub fn iron_rail(b: &Batch, e: &Entrance, s: &Site) {
    let edge = e.width / 2. - 0.13;
    let z = e.length / 2. - 0.11;
    let a = -e.length / 2. + 0.42;
    let black = 0x25282a;
    let run = |p: &dyn Fn(f64) -> (f64, f64), length: f64| {
        let at = |t: f64, h: f64| {
            let (u, v) = p(t);
            (s.point)(u, h, v)
        };
        let n = js::max(2., js::round(length / 0.62));
        for (h, r) in [(1.12, 0.05), (1.53, 0.075)] {
            b.rod(Mat::STEEL, at(0., h), at(1., h), r / 2., black, r);
        }
        for i in js::upto(0., n, 1.) {
            for (from, to) in [(1.13, 1.51), (1.51, 1.13)] {
                b.rod(Mat::STEEL, at(i / n, from), at((i + 1.) / n, to), 0.013, black, 0.026);
            }
        }
        for i in js::through(0., n, 2.) {
            b.rod(Mat::STEEL, at(i / n, 1.), at(i / n, 1.53), 0.022, black, 0.044);
        }
    };
    for side in [-1., 1.] {
        run(&|t| (side * edge, a + (z - a) * t), z - a);
    }
    run(&|t| (-edge + 2. * edge * t, z), 2. * edge);
}

/// Free-standing exit pillar with a yellow head beside the mouth. False
/// where the map leaves no room for it.
pub fn exit_pole(b: &Batch, e: &Entrance, s: &Site, pole: Pole, name: &str) -> bool {
    let [left, right, ahead, _] = e.apron;
    let front = -e.length / 2.;
    let mut v = front + 0.45;
    let u = if right >= 0.95 {
        e.width / 2. + 0.55
    } else if left >= 0.95 {
        -e.width / 2. - 0.55
    } else if ahead >= 1.6 {
        v = front - js::min(ahead - 0.4, 2.8);
        e.width / 2. - 0.24
    } else {
        return false;
    };
    let black = pole == Pole::Black;
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(128., if black { 1024. } else { 640. }, |c, w, h| {
            let text = |t: &str, y: f64, size: f64, color: &str| {
                c.set_fill_style(css(color));
                c.set_font(Font::new(&FACE, 700, size));
                c.fill_text(t, w / 2., y, w - 16.);
            };
            c.set_fill_style(css(match pole {
                Pole::Black => "#25242b",
                Pole::Blue => "#2456a8",
                Pole::Teal => "#1f5a60",
            }));
            c.fill_rect(0., 0., w, h);
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_fill_style(css("#f0b51e"));
            c.fill_rect(0., 0., w, if black { 128. } else { 190. });
            // A plain front view of a train.
            c.set_fill_style(css("#26272a"));
            c.fill_rect(36., 24., 56., 60.);
            c.fill_rect(30., 94., 68., 7.);
            c.set_fill_style(css("#f0b51e"));
            c.fill_rect(44., 36., 40., 20.);
            c.fill_rect(44., 67., 9., 8.);
            c.fill_rect(75., 67., 9., 8.);
            if black {
                text(e.exit, 188., 84., "#f0b51e");
                text("EXIT", 252., 25., "#f0eee8");
            } else {
                text(e.exit, 146., 72., "#26272a");
            }
            let count = e.station.chars().count() as f64;
            let (top, room) = if black { (320., 330.) } else { (222., 300.) };
            let pitch = js::min(74., room / count);
            for (i, t) in e.station.chars().enumerate() {
                text(t.encode_utf8(&mut [0; 4]), top + pitch * (i as f64 + 0.5), js::min(64., pitch * 0.92), "#f5f4ee");
            }
            text(e.en, top + pitch * count + 30., 20., "#f5f4ee");
        });
        b.kit.sign(name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    let y = (s.ground)(u, v);
    let block = s.block;
    if black {
        block(Mat::RUBBER, u, y + 1.86, v, 0.44, 3.72, 0.44, 0x25242b);
        block(key, u, y + 1.9, v, 0.455, 3.6, 0.455, 0xffffff);
        block(Mat::RUBBER, u, y + 3.73, v, 0.47, 0.06, 0.47, 0x25242b);
    } else {
        b.rod(Mat::STEEL, (s.point)(u, y - 0.1, v), (s.point)(u, y + 2., v), 0.075, 0x8f9794, 0.);
        block(key, u, y + 2.98, v, 0.42, 2.1, 0.42, 0xffffff);
        block(Mat::STEEL, u, y + 4.045, v, 0.44, 0.03, 0.44, 0xc9a02c);
        block(Mat::RUBBER, u, y + 1.92, v, 0.44, 0.03, 0.44, 0x1c3c40);
    }
    true
}
