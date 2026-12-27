//! Fronts of the ground stations of Line 1, seen from their square.
//!
//! `StreetFace` measures everything as somebody on the square does: `a` metres
//! to the right of the middle of the front, `v` metres out from its wall and
//! `y` metres above the paving. The direction of the course and the side of the
//! track stay in here, so a front is the same whichever train passes it.
use super::forecourt::street;
use crate::course::Frame;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css, hex};
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::verge::verge_land;
use std::sync::Arc;

const PLAIN: Mat = mat("street-face-ground");

pub struct StreetFace<'a> {
    pub b: &'a Batch,
    /// Middle of the front along the line, and its wall from the axis.
    d: f64,
    x: f64,
    /// Side of the axis the front looks to.
    s: f64,
    /// Direction in which `a` grows along the line.
    way: f64,
    /// Paving above the rail.
    pub level: f64,
    axis: &'a dyn Fn(f64) -> f64,
    /// Point of the line whose tangent the whole front follows, for buildings
    /// that stay straight where the track bends.
    pivot: Option<f64>,
    /// Stands at its place on the map, whichever line passes.
    mapped: bool,
}
/// Line through two points of the map, for `Batch::on_axis`. It runs from the
/// left hand to the right of somebody in front, with 0 in the middle.
pub fn chord([px, pz]: [f64; 2], [qx, qz]: [f64; 2], t: f64) -> Frame {
    let n = js::hypot(&[qx - px, qz - pz]);
    let (dx, dz) = ((qx - px) / n, (qz - pz) / n);
    Frame { x: (px + qx) / 2. + dx * t, z: (pz + qz) / 2. + dz * t, dx, dz, yaw: js::atan2(-dx, -dz), ..Frame::default() }
}
#[allow(clippy::too_many_arguments)]
impl<'a> StreetFace<'a> {
    pub fn new(b: &'a Batch, d: f64, x: f64, s: f64, axis: &'a dyn Fn(f64) -> f64) -> Self {
        let level = street(b, d, axis(d) + x + s * 4.) + 0.1;
        Self { b, d, x, s, way: s * b.layout_sign(d), level, axis, pivot: None, mapped: false }
    }
    /// A front on an axis of the map (`chord`), inside `Batch::on_axis`.
    /// Nothing where the terrain is not there.
    pub fn on_map(b: &'a Batch) -> Option<Self> {
        let p = b.coord(0., 4., 0.);
        let level = verge_land(&b.course)?.ground.as_ref().map(|ground| ground(p.x, p.z))? + 0.1;
        Some(Self { b, d: 0., x: 0., s: 1., way: 1., level, axis: &|_| 0., pivot: None, mapped: true })
    }
    /// The same on the tangent of the line at `d`.
    pub fn straight(self, d: f64) -> Self {
        Self { pivot: Some(d), ..self }
    }
    /// World position on the tangent and its frame.
    fn tangent(&self, pivot: f64, a: f64, v: f64, y: f64) -> (Vector3, Frame) {
        let frame = self.b.frame(pivot);
        let far = self.along(a) - pivot;
        let mut p = self.b.coord(pivot, (self.axis)(pivot) + self.x + self.s * v, self.level + y);
        p.x += far * frame.dx;
        p.z += far * frame.dz;
        (p, frame)
    }
    /// Distance along the line and from the track of a point of the front.
    fn on_course(&self, a: f64, v: f64) -> (f64, f64) {
        let (d, x) = (self.along(a), self.across(a, v));
        let Some(pivot) = self.pivot else {
            return (d, x);
        };
        let (p, _) = self.tangent(pivot, a, v, 0.);
        let (mut d, mut x) = (d, x);
        for _ in 0..3 {
            let (q, f) = (self.b.coord(d, x, 0.), self.b.frame(d));
            let (u, w) = (p.x - q.x, p.z - q.z);
            d += u * f.dx + w * f.dz;
            x += (w * f.dx - u * f.dz) * self.b.layout_sign(d);
        }
        (d, x)
    }
    pub fn along(&self, a: f64) -> f64 {
        self.d + self.way * a
    }
    fn across(&self, a: f64, v: f64) -> f64 {
        (self.axis)(self.along(a)) + self.x + self.s * v
    }
    pub fn at(&self, a: f64, v: f64, y: f64) -> Vector3 {
        if let Some(pivot) = self.pivot {
            return self.tangent(pivot, a, v, y).0;
        }
        self.b.coord(self.along(a), self.across(a, v), self.level + y)
    }
    /// Box around a point: `w` along the front, `h` high and `t` deep.
    pub fn box_(&self, key: Mat, a: f64, v: f64, y: f64, w: f64, h: f64, t: f64, color: u32) {
        if let Some(pivot) = self.pivot {
            let (p, frame) = self.tangent(pivot, a, v, y);
            return self.b.block(key, p.x, p.y, p.z, t, h, w, color, frame.yaw);
        }
        self.b.box_(key, self.along(a), self.across(a, v), self.level + y, t, h, w, color);
    }
    /// Box between limits.
    pub fn slab(&self, key: Mat, [a, z]: [f64; 2], [u, v]: [f64; 2], [low, high]: [f64; 2], color: u32) {
        // A long wall bends with the line, or the hall behind comes through it.
        let n = if self.pivot.is_some() { 1. } else { js::max(1., js::ceil((z - a) / 8.)) };
        let w = (z - a) / n;
        for i in js::range(0., n) {
            self.box_(key, a + (i + 0.5) * w, (u + v) / 2., (low + high) / 2., w, high - low, js::abs(v - u), color);
        }
    }
    /// Tinted glass in the colour it is given. Steel shows little but the sky
    /// in it and turns pale tints dark.
    pub fn glass(&self) -> Mat {
        street_glass(self.b)
    }
    pub fn pole(&self, key: Mat, a: f64, v: f64, [low, high]: [f64; 2], r: f64, color: u32) {
        if let Some(pivot) = self.pivot {
            let (p, frame) = self.tangent(pivot, a, v, (low + high) / 2.);
            let shape = if r > 0.16 { &UNITS.pillar } else { &UNITS.tube };
            return self.b.solid(shape, key, p.x, p.y, p.z, r * 2., high - low, r * 2., color, frame.yaw);
        }
        self.b.pole(key, self.along(a), self.across(a, v), self.level + (low + high) / 2., r, high - low, color);
    }
    pub fn rod(&self, p: [f64; 3], q: [f64; 3], r: f64, color: u32) {
        let (p, q) = (self.at(p[0], p[1], p[2]), self.at(q[0], q[1], q[2]));
        self.b.rod(Mat::PAINT, p, q, r, color, if r < 0.1 { r * 1.8 } else { 0. });
    }
    /// Four corners as `[a, v, y]`.
    pub fn quad(&self, key: Mat, p: [[f64; 3]; 4], color: u32, tile: f64) {
        let [e, f, g, h] = p.map(|[a, v, y]| self.at(a, v, y));
        self.b.quad(key, e, f, g, h, color, tile);
    }
    /// Picture facing the square.
    pub fn sign(&self, key: Mat, a: f64, v: f64, y: f64, w: f64, h: f64) {
        self.face(key, a, v, y, w, h, self.s * HALF);
    }
    /// Picture facing the right (`o` = 1) or the left hand of the reader. A face with yaw 0
    /// looks towards smaller distances.
    pub fn side_sign(&self, key: Mat, a: f64, v: f64, y: f64, w: f64, h: f64, o: f64) {
        self.face(key, a, v, y, w, h, if o * self.way > 0. { PI } else { 0. });
    }
    fn face(&self, key: Mat, a: f64, v: f64, y: f64, w: f64, h: f64, yaw: f64) {
        if let Some(pivot) = self.pivot {
            let (p, frame) = self.tangent(pivot, a, v, y);
            let turn = frame.yaw + yaw * self.b.layout_sign(pivot);
            return self.b.solid(&UNITS.plane, key, p.x, p.y, p.z, w, h, 1., WHITE, turn);
        }
        self.b.face(key, self.along(a), self.across(a, v), self.level + y, w, h, yaw, WHITE, 0.);
    }
    /// Letters cut out of sheet and stood on a frame: the picture repeated in depth.
    pub fn letters(&self, key: Mat, a: f64, v: f64, y: f64, w: f64, h: f64, deep: f64) {
        let n = js::max(2., js::ceil(deep / 0.035));
        for i in js::range_to(0., n) {
            self.sign(key, a, v - deep * i / n, y, w, h);
        }
    }
    /// Glass between posts and rails, `v` its plane.
    pub fn glazing(&self, [a, z]: [f64; 2], v: f64, [low, high]: [f64; 2], [every, rise]: [f64; 2], glass: u32, frame: u32) {
        self.slab(self.glass(), [a, z], [v - 0.05, v], [low, high], glass);
        let n = js::max(1., js::round((z - a) / every));
        for i in js::range_to(0., n) {
            self.box_(Mat::PAINT, a + (z - a) * i / n, v + 0.03, (low + high) / 2., 0.07, high - low, 0.1, frame);
        }
        let m = js::max(1., js::round((high - low) / rise));
        for j in js::range_to(0., m) {
            let y = low + (high - low) * j / m;
            self.slab(Mat::PAINT, [a, z], [v - 0.015, v + 0.075], [y - 0.03, y + 0.03], frame);
        }
    }
    /// Open way in: dark room, side walls and a pair of glass doors folded back.
    pub fn doorway(&self, [a, z]: [f64; 2], v: f64, head: f64, frame: u32) {
        self.slab(Mat::STEEL, [a, z], [v - 0.04, v + 0.02], [0., head], 0x24292c);
        self.slab(Mat::BASE, [a, z], [v, v + 0.03], [0., 0.05], 0x8a8a86);
        // Light from the hall inside.
        self.slab(Mat::DIM, [a + 0.3, z - 0.3], [v + 0.02, v + 0.03], [head - 0.32, head - 0.24], 0xf2efe2);
        for x in [a, (a + z) / 2., z] {
            self.box_(Mat::STEEL, x, v + 0.05, head / 2., 0.09, head, 0.12, frame);
        }
        self.box_(Mat::STEEL, (a + z) / 2., v + 0.05, head, z - a + 0.09, 0.1, 0.12, frame);
        for x in [(3. * a + z) / 4., (a + 3. * z) / 4.] {
            self.box_(Mat::GLASS, x, v + 0.06, head / 2., (z - a) / 2. - 0.12, head - 0.2, 0.03, 0x7f979c);
            self.box_(Mat::STEEL, x, v + 0.09, 1.02, 0.05, 0.5, 0.04, 0xc5cacb);
        }
    }
    /// Terrain at a point, above the paving of the front.
    pub fn ground(&self, a: f64, v: f64) -> f64 {
        if self.mapped {
            let p = self.at(a, v, 0.);
            let land = verge_land(&self.b.course);
            return land.and_then(|land| land.ground.as_ref().map(|ground| ground(p.x, p.z))).map_or(0., |y| y + 0.1 - p.y);
        }
        let (d, x) = self.on_course(a, v);
        street(self.b, d, x) + 0.1 - self.level
    }
    /// Whether nothing on the map runs within `gap` metres.
    pub fn free(&self, a: f64, v: f64, gap: f64) -> bool {
        let p = self.at(a, v, 0.);
        verge_land(&self.b.course).is_none_or(|land| land.rail_pier_clear.as_ref().is_none_or(|clear| clear(p.x, p.z, gap)))
    }
    /// Ground from the wall outwards. It follows the terrain and stops before
    /// a carriageway. `lift` puts painted lines over the paving.
    pub fn pave(&self, key: Mat, [a, z]: [f64; 2], [u, v]: [f64; 2], color: u32, tile: f64, lift: f64) {
        if verge_land(&self.b.course).is_none_or(|land| land.ground.is_none()) {
            return;
        }
        let step = 2.4;
        let (n, m) = (js::max(1., js::round((z - a) / step)), js::max(1., js::round((v - u) / step)));
        let point = |i: f64, j: f64| {
            let (p, q) = (a + (z - a) * i / n, u + (v - u) * j / m);
            [p, q, self.ground(p, q) + lift]
        };
        for i in js::range(0., n) {
            for j in js::range(0., m) {
                let [p, q, _] = point(i + 0.5, j + 0.5);
                if self.free(p, q, 1.9) {
                    self.quad(key, [point(i, j), point(i + 1., j), point(i + 1., j + 1.), point(i, j + 1.)], color, tile);
                }
            }
        }
    }
    /// Asphalt or concrete tinted red, worn and patched.
    pub fn worn(&self) -> Mat {
        let kit = &self.b.kit;
        if !kit.has(PLAIN) {
            let map = canvas_map(1024., 1024., |p, w, _| {
                p.set_fill_style(css("#e6e2de"));
                p.fill_rect(0., 0., w, w);
                let rng = random(161.);
                for _ in 0..9000 {
                    p.set_fill_style(css(if rng.next() > 0.5 { "#ffffff30" } else { "#30202028" }));
                    let r = 1. + rng.next() * 3.;
                    p.fill_rect(rng.next() * w, rng.next() * w, r, r);
                }
                for _ in 0..26 {
                    p.set_fill_style(css(if rng.next() > 0.4 { "#5a4a4418" } else { "#ffffff20" }));
                    p.fill_rect(rng.next() * w, rng.next() * w, 40. + rng.next() * 260., 30. + rng.next() * 160.);
                }
                p.set_stroke_style(css("#4a3c3860"));
                p.set_line_width(2.);
                for _ in 0..14 {
                    p.begin_path();
                    let (mut x, mut y) = (rng.next() * w, rng.next() * w);
                    p.move_to(x, y);
                    for _ in 0..9 {
                        x += (rng.next() - 0.5) * 120.;
                        y += rng.next() * 60.;
                        p.line_to(x, y);
                    }
                    p.stroke();
                }
            });
            kit.set("street-face-ground", Material { map: Some(Arc::new(map.repeating())), roughness: 0.95, ..Material::standard() });
        }
        PLAIN
    }
}

/// See `StreetFace::glass`.
pub fn street_glass(b: &Batch) -> Mat {
    const GLASS: Mat = mat("street-face-glass");
    if !b.kit.has(GLASS) {
        b.kit.set("street-face-glass", Material { roughness: 0.18, metalness: 0.2, ..Material::standard() });
    }
    GLASS
}

/// Letters without a ground, for `StreetFace::letters`. Each line: text,
/// middle and height as parts of the picture, letter spacing in em, colour.
pub fn cut_letters(b: &Batch, id: &str, [w, h]: [f64; 2], lines: &[(&str, f64, f64, f64, u32)]) -> Mat {
    let key = mat(id);
    if !b.kit.has(key) {
        let map = canvas_map(w, h, |p, w, h| {
            p.clear_rect(0., 0., w, h);
            for &(text, y, tall, gap, color) in lines {
                p.set_fill_style(hex(color));
                spaced(p, text, [w / 2., h * y], h * tall, gap, w * 0.98);
            }
        });
        b.kit.set(id, Material { map: Some(Arc::new(map)), alpha_test: 0.5, roughness: 0.55, ..Material::standard() });
    }
    b.own_sign(key);
    key
}
/// Bold text of a height around a point, squeezed to fit `room`.
pub fn spaced(p: &Pen, text: &str, [x, y]: [f64; 2], tall: f64, gap: f64, room: f64) {
    p.set_text_align(Align::Left);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(true, text), 700, tall));
    let list: Vec<String> = text.chars().map(String::from).collect();
    let wide: Vec<f64> = list.iter().map(|t| p.measure_text(t).width).collect();
    let full = wide.iter().sum::<f64>() + gap * tall * (list.len() as f64 - 1.);
    let k = js::min(1., room / js::max(1., full));
    p.save();
    p.translate(x - full * k / 2., y);
    p.scale(k, 1.);
    let mut at = 0.;
    for (t, w) in list.iter().zip(wide) {
        p.fill_text(t, at, 0., None);
        at += w + gap * tall;
    }
    p.restore();
}
/// Painted board with whatever `draw` puts on it.
pub fn board(b: &Batch, id: &str, [w, h]: [f64; 2], glow: f64, draw: impl FnOnce(&Pen, f64, f64)) -> Mat {
    let key = mat(id);
    if !b.kit.has(key) {
        b.kit.sign(id, &Arc::new(canvas_map(w, h, draw)), glow);
    }
    b.own_sign(key);
    key
}
/// Text from its left edge, at most `room` wide.
pub fn write(p: &Pen, text: &str, [x, y]: [f64; 2], tall: f64, color: &str, room: f64) {
    p.set_text_align(Align::Left);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(true, text), 700, tall));
    p.set_fill_style(css(color));
    p.fill_text(text, x, y, Some(room));
}
/// Korail board over a way in: badge, name in three scripts, number of the exit.
pub fn entrance_board(b: &Batch, id: &str, badges: &[(&str, &str)], [ko, en, han]: [&str; 3], exit: &str) -> Mat {
    board(b, id, [1536., 176.], 0.8, |p, w, h| {
        p.set_fill_style(css("#1d4f9e"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#2a62b8"));
        p.fill_rect(0., 0., w, h * 0.06);
        let mut x = 70.;
        for (text, color) in badges {
            p.set_fill_style(css(color));
            p.begin_path();
            p.arc(x + 46., h / 2., 50., 0., 2. * PI);
            p.fill();
            p.set_fill_style(css("#fff"));
            spaced(p, text, [x + 46., h / 2.], 42., 0., 88.);
            x += 118.;
        }
        write(p, ko, [x + 22., h * 0.53], h * 0.62, "#fff", 420.);
        let next = x + 22. + js::min(420., p.measure_text(ko).width) + 34.;
        write(p, en, [next, h * 0.33], h * 0.27, "#fff", 420.);
        write(p, han, [next, h * 0.7], h * 0.23, "#dbe6f7", 420.);
        if !exit.is_empty() {
            write(p, "출입구", [w - 300., h * 0.33], h * 0.27, "#fff", 170.);
            write(p, "Entrance", [w - 300., h * 0.7], h * 0.21, "#dbe6f7", 170.);
            write(p, exit, [w - 112., h * 0.54], h * 0.8, "#fff", 100.);
        }
    })
}

/// Wall standing on a curve of the plan: `out` gives its distance from the
/// front for every `a`. Bands of `[low, high, colour, offset]`.
pub fn bent(f: &StreetFace, key: Mat, [a, z]: [f64; 2], step: f64, out: &dyn Fn(f64) -> f64, bands: &[(f64, f64, u32, f64)]) {
    let n = js::max(1., js::round((z - a) / step));
    for i in js::range(0., n) {
        let (p, q) = (a + (z - a) * i / n, a + (z - a) * (i + 1.) / n);
        let (u, v) = (out(p), out(q));
        for &(low, high, color, o) in bands {
            f.quad(key, [[p, u + o, low], [q, v + o, low], [q, v + o, high], [p, u + o, high]], color, 2.4);
        }
    }
}
/// Pale panels with dark open joints: rows of `rise`, plates `wide` long.
pub fn panels(f: &StreetFace, [a, z]: [f64; 2], v: f64, [low, high]: [f64; 2], [wide, rise]: [f64; 2], color: u32, joint: u32) {
    f.slab(mat("front-panel"), [a, z], [v - 0.4, v], [low, high], color);
    for y in js::upto(low + rise, high - 0.1, rise) {
        f.slab(Mat::BASE, [a, z], [v, v + 0.012], [y - 0.02, y + 0.02], joint);
    }
    for x in js::upto(a + wide, z - 0.1, wide) {
        f.slab(Mat::BASE, [x - 0.015, x + 0.015], [v, v + 0.012], [low, high], joint);
    }
}
/// Round column with rings, clad in steel.
pub fn drum_post(f: &StreetFace, a: f64, v: f64, [low, high]: [f64; 2], r: f64, color: u32) {
    f.pole(Mat::STEEL, a, v, [low, high], r, color);
    for y in js::upto(low + 1.4, high, 1.5) {
        f.pole(Mat::BASE, a, v, [y - 0.02, y + 0.02], r + 0.01, 0x7d8385);
    }
}
/// Picture of plain colour with lines of text, as `poster` boards of shops.
pub fn poster(b: &Batch, id: &str, size: [f64; 2], ground: &str, ink: &str, lines: &[(&str, f64, f64)]) -> Mat {
    board(b, id, size, 0.85, |p: &Pen, w, h| {
        p.set_fill_style(css(ground));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css(ink));
        for &(text, y, tall) in lines {
            spaced(p, text, [w / 2., h * y], h * tall, 0.02, w * 0.9);
        }
    })
}
/// Long hanging banner whose text runs downwards.
pub fn banner(f: &StreetFace, id: &str, [a, v]: [f64; 2], [low, high]: [f64; 2], w: f64, ground: &str, ink: &str, text: &str) {
    let h = high - low;
    let tall = js::round(js::min(2048., 192. * h / w));
    let key = board(f.b, id, [192., tall], 0.6, |p, w, h| {
        p.set_fill_style(css(ground));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#ffffffd0"));
        p.fill_rect(0., 0., w, h * 0.1);
        p.set_fill_style(css(ink));
        let list: Vec<String> = text.chars().map(String::from).collect();
        let step = js::min(h * 0.82 / list.len() as f64, w * 0.95);
        for (i, t) in list.iter().enumerate() {
            spaced(p, t, [w / 2., h * 0.14 + step * (i as f64 + 0.5)], step * 0.78, 0., w * 0.84);
        }
    });
    f.box_(Mat::STEEL, a, v + 0.03, (low + high) / 2., w + 0.08, h + 0.08, 0.06, 0xc6c9c9);
    f.sign(key, a, v + 0.07, (low + high) / 2., w, h);
}
