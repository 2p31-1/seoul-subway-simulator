//! From placed boxes to an ordered list of drawing operations.
use super::{
    inline::Item,
    layout::{Area, Content, Field, Fit, Picture, Shape, Stroke, Tree, hull},
    style::{Overflow, Shadow, Style, Type, Wash},
};
use crate::canvas::{
    color::{Color, css},
    ffi::{Matrix, Rect},
    font::{self, Shape as Glyphs},
    surface::{Gradient, Image, Path},
};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    ops::Range,
    rc::Rc,
    sync::Arc,
};

/// Horizontal and vertical radius from the top left corner, clockwise.
pub(super) type Radii = [[f64; 2]; 4];
const SQUARE: Radii = [[0.; 2]; 4];

#[derive(Clone)]
pub(super) enum Draw {
    /// Restrict what follows, until the matching `Pop`.
    Clip(Rect, Radii),
    Fade(f32),
    Pop,
    Fill(Rect, Radii, Color),
    Gradient(Rect, Radii, Arc<Gradient>),
    /// Outer and inner outline with one colour between them.
    Ring(Rect, Radii, Rect, Radii, Color),
    Shadow(Rect, Radii, Shadow),
    Inset(Rect, Radii, Shadow),
    Text { shape: Rc<Glyphs>, range: Range<usize>, x: f64, y: f64, spacing: f64, color: Color, shadow: Shadow },
    Vector(Matrix, Rc<[Shape]>),
    Image { image: Image, version: u64, to: Rect, brightness: f32, shadow: Shadow, rough: bool },
    /// Blur everything below, in pixels of standard deviation.
    Backdrop(Rect, Radii, f32),
}
pub(super) struct Op {
    pub key: u64,
    /// What a backdrop blurs: the keys of all operations below it.
    pub below: u64,
    /// Device pixels: left, top, right, bottom.
    pub bounds: [i32; 4],
    pub matrix: Matrix,
    pub draw: Draw,
}

/// How much the interface below a veil hides of the scene. Where it covers
/// the scene, nothing of the scene may spread into the surroundings.
#[derive(Debug, PartialEq, Eq)]
pub struct Shade {
    pub size: (u32, u32),
    /// Device pixels which a value covers in each direction.
    pub step: u32,
    pub alpha: Vec<u8>,
}

/// Part of the scene behind the page which shows through blurred.
#[derive(Clone, Debug, PartialEq)]
pub struct Glass {
    /// Device pixels: x, y, width, height.
    pub rect: [f32; 4],
    pub radius: f32,
    pub sigma: f32,
    pub opacity: f32,
    /// For a panel over the whole page with something below it.
    pub shade: Option<Arc<Shade>>,
}

pub(super) struct Writer<'a, A> {
    pub tree: &'a Tree<A>,
    pub scale: f64,
    pub ops: Vec<Op>,
    pub glass: Vec<Glass>,
    pub clips: Vec<[i32; 4]>,
    pub fade: f32,
    pub limit: [i32; 4],
    /// Controls from back to front with the visible device area.
    pub order: Vec<(usize, [i32; 4])>,
}

fn device(b: Area) -> [i32; 4] {
    let whole = |v: f64| v.clamp(-1e8, 1e8) as i32;
    [
        whole(f64::from(b[0]).floor()),
        whole(f64::from(b[1]).floor()),
        whole(f64::from(b[0] + b[2]).ceil()),
        whole(f64::from(b[1] + b[3]).ceil()),
    ]
}
pub(super) fn overlap(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}
pub(super) fn empty(a: [i32; 4]) -> bool {
    a[0] >= a[2] || a[1] >= a[3]
}
fn union(a: Area, b: Area) -> Area {
    let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
    [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y]
}

struct Key(DefaultHasher);
impl Key {
    fn new(kind: u8, m: Matrix) -> Self {
        let mut k = Self(DefaultHasher::new());
        kind.hash(&mut k.0);
        k.matrix(m);
        k
    }
    fn num(&mut self, v: &[f64]) {
        for x in v {
            x.to_bits().hash(&mut self.0);
        }
    }
    fn matrix(&mut self, m: Matrix) {
        self.num(&[m.a, m.b, m.c, m.d, m.e, m.f]);
    }
    fn rect(&mut self, r: &Rect, radii: &Radii) {
        self.num(&[r.x, r.y, r.w, r.h]);
        self.num(radii.as_flattened());
    }
    fn color(&mut self, c: Color) {
        c.0.map(f32::to_bits).hash(&mut self.0);
    }
    fn shadow(&mut self, s: &Shadow) {
        self.num(&[s.x, s.y, s.blur, s.spread].map(f64::from));
        self.color(s.color);
    }
}

impl<A> Writer<'_, A> {
    fn push(&mut self, m: Matrix, draw: Draw) {
        let area = |r: &Rect| hull(m, [r.x as f32, r.y as f32, r.w as f32, r.h as f32]);
        let scale = m.det().abs().sqrt() as f32;
        let spread = |s: &Shadow, r: &Rect| {
            let b = area(r);
            let by = (s.spread + s.blur * 1.5) * scale + 2.;
            [b[0] - by + s.x * scale, b[1] - by + s.y * scale, b[2] + 2. * by, b[3] + 2. * by]
        };
        const ALL: Area = [-1e7, -1e7, 2e7, 2e7];
        let kind = match &draw {
            Draw::Clip(..) => 1,
            Draw::Fade(_) => 2,
            Draw::Pop => 3,
            Draw::Fill(..) => 4,
            Draw::Gradient(..) => 5,
            Draw::Ring(..) => 6,
            Draw::Shadow(..) => 7,
            Draw::Inset(..) => 8,
            Draw::Text { .. } => 9,
            Draw::Vector(..) => 10,
            Draw::Image { .. } => 11,
            Draw::Backdrop(..) => 12,
        };
        let mut key = Key::new(kind, m);
        let bounds = match &draw {
            Draw::Clip(r, q) => {
                key.rect(r, q);
                area(r)
            }
            Draw::Fade(a) => {
                key.num(&[f64::from(*a)]);
                ALL
            }
            Draw::Pop => ALL,
            Draw::Fill(r, q, c) => {
                key.rect(r, q);
                key.color(*c);
                area(r)
            }
            Draw::Gradient(r, q, g) => {
                key.rect(r, q);
                key.num(&g.from);
                key.num(&g.to);
                key.matrix(g.matrix);
                for (p, c) in &g.stops {
                    key.num(&[*p]);
                    key.color(*c);
                }
                area(r)
            }
            Draw::Ring(r, q, s, t, c) => {
                key.rect(r, q);
                key.rect(s, t);
                key.color(*c);
                area(r)
            }
            Draw::Shadow(r, q, s) => {
                key.rect(r, q);
                key.shadow(s);
                spread(s, r)
            }
            Draw::Inset(r, q, s) => {
                key.rect(r, q);
                key.shadow(s);
                area(r)
            }
            Draw::Text { shape, range, x, y, spacing, color, shadow } => {
                (Rc::as_ptr(shape) as usize, range).hash(&mut key.0);
                key.num(&[*x, *y, *spacing]);
                key.color(*color);
                key.shadow(shadow);
                let size = shape.runs.iter().map(|r| r.font.size).fold(0., f64::max);
                let w = f64::from(shape.pen[range.end] - shape.pen[range.start]) + spacing * range.len() as f64;
                let r = Rect { x: x - size * 0.4, y: y - size * 1.3, w: w + size * 0.8, h: size * 1.9 };
                if shadow.color.visible() { union(area(&r), spread(shadow, &r)) } else { area(&r) }
            }
            Draw::Vector(v, shapes) => {
                key.matrix(*v);
                let mut all: Option<Area> = None;
                for s in shapes.iter() {
                    // Paths are made once and shared.
                    (Rc::as_ptr(&s.path) as usize).hash(&mut key.0);
                    if let Some(c) = s.fill {
                        key.color(c);
                    }
                    let mut wide = 0.;
                    if let Some(p) = &s.stroke {
                        key.color(p.color);
                        wide = f64::from(p.width);
                        key.num(&[wide]);
                        key.num(&p.dash);
                    }
                    let r = s.path.bounds();
                    let q = [r.x - wide, r.y - wide, r.w + 2. * wide, r.h + 2. * wide].map(|v| v as f32);
                    let q = hull(m.then(*v), q);
                    all = Some(all.map_or(q, |b| union(b, q)));
                }
                all.unwrap_or_default()
            }
            Draw::Image { to, brightness, version, shadow, rough, .. } => {
                (version, rough).hash(&mut key.0);
                key.num(&[to.x, to.y, to.w, to.h, f64::from(*brightness)]);
                key.shadow(shadow);
                union(area(to), spread(&Shadow { blur: shadow.blur * 2., ..*shadow }, to))
            }
            Draw::Backdrop(r, q, s) => {
                key.rect(r, q);
                key.num(&[f64::from(*s)]);
                area(r)
            }
        };
        let clip = self.clips.last().copied().unwrap_or(self.limit);
        let bounds = overlap(device(bounds), clip);
        match draw {
            Draw::Clip(..) => self.clips.push(bounds),
            Draw::Fade(_) => self.clips.push(clip),
            Draw::Pop => {
                self.clips.pop();
            }
            _ if empty(bounds) => return,
            _ => (),
        }
        self.ops.push(Op { key: key.0.finish(), below: 0, bounds, matrix: m, draw });
    }

    fn matrix(&self, index: usize) -> Matrix {
        Matrix::scale(self.scale, self.scale).then(self.tree.nodes[index].matrix)
    }
    /// A box of the node on whole device pixels. No box is rotated.
    fn snap(&self, index: usize, [x, y, w, h]: Area) -> Rect {
        let m = self.matrix(index);
        let round = |v: f64| (v + 0.5).floor();
        let (a, b) = m.apply(f64::from(x), f64::from(y));
        let (c, d) = m.apply(f64::from(x + w), f64::from(y + h));
        let (a, b) = (round(a), round(b));
        Rect { x: a, y: b, w: round(c) - a, h: round(d) - b }
    }
    fn border_box(&self, index: usize) -> Rect {
        let (w, h) = self.tree.nodes[index].size();
        self.snap(index, [0., 0., w, h])
    }

    fn decorations(&mut self, index: usize) {
        let tree = self.tree;
        let n = &tree.nodes[index];
        if n.action.is_some() {
            let clip = self.clips.last().copied().unwrap_or(self.limit);
            self.order.push((index, clip));
        }
        let style = &n.style;
        let one = Matrix::ONE;
        let outer = self.border_box(index);
        let k = self.matrix(index).a.abs();
        let radii = corners(style.radius, k, &outer);
        for s in style.shadow.iter().rev().filter(|s| !s.inset && s.color.visible()) {
            self.push(one, Draw::Shadow(outer, radii, scaled(s, k)));
        }
        let border = edges(style, k);
        let inner = inside(outer, border);
        if style.background.visible() {
            // Keep the background from showing around an opaque, round border.
            let covered = radii != SQUARE && border.iter().all(|&b| b > 0.) && style.border_color.0[3] == 1.;
            let half = if covered { border.map(|b| b / 2.) } else { [0.; 4] };
            self.push(one, Draw::Fill(inside(outer, half), shrunk(radii, half), style.background));
        }
        for g in washes(style.wash, inner, k) {
            self.push(one, Draw::Gradient(outer, radii, Arc::new(g)));
        }
        for s in style.shadow.iter().rev().filter(|s| s.inset && s.color.visible()) {
            self.push(one, Draw::Inset(inner, shrunk(radii, border), scaled(s, k)));
        }
        if border != [0.; 4] && style.border_color.visible() {
            self.push(one, Draw::Ring(outer, radii, inner, shrunk(radii, border), style.border_color));
        }
        if let Some((w, gap, c)) = style.outline {
            let (gap, w) = (f64::from(gap) * k, (f64::from(w) * k).floor().max(1.));
            let near = inside(outer, [-gap; 4]);
            let far = inside(near, [-w; 4]);
            let grow = |by: f64| radii.map(|r| r.map(|v| if v > 0. { v + by } else { 0. }));
            self.push(one, Draw::Ring(far, grow(gap + w), near, grow(gap), c));
        }
    }

    fn content(&mut self, index: usize) {
        let n = &self.tree.nodes[index];
        match &n.content {
            Content::Boxes => (),
            Content::Text(items) => self.lines(index, items),
            Content::Field(f) => self.field(index, f),
            Content::Picture(Picture::Drawing { shapes, size: [w, h] }) => {
                // Drawings start on a whole pixel, like images.
                let r = self.snap(index, n.content_area());
                let k = (r.w / f64::from(*w)).min(r.h / f64::from(*h));
                let at = [(r.w - f64::from(*w) * k) / 2., (r.h - f64::from(*h) * k) / 2.];
                let v = Matrix::new(k, 0., 0., k, r.x + at[0], r.y + at[1]);
                self.push(Matrix::ONE, Draw::Vector(v, shapes.clone()));
            }
            Content::Picture(Picture::Image { image, version, fit, brightness, shadow }) => {
                let r = self.snap(index, n.content_area());
                let (w, h) = (image.width() as f64, image.height() as f64);
                let k = (r.w / w).min(r.h / h);
                let to = match fit {
                    Fit::Fill | Fit::Rough => r,
                    Fit::Contain => Rect { x: r.x + (r.w - w * k) / 2., y: r.y + (r.h - h * k) / 2., w: w * k, h: h * k },
                };
                let shadow = scaled(shadow, self.matrix(index).a.abs());
                self.push(Matrix::ONE, Draw::Image { image: image.clone(), version: *version, to, brightness: *brightness, shadow, rough: *fit == Fit::Rough });
            }
        }
    }

    fn lines(&mut self, index: usize, items: &[Item]) {
        let tree = self.tree;
        let n = &tree.nodes[index];
        let [cx, cy, width, _] = n.content_area();
        let m = self.matrix(index);
        for line in &n.lines {
            let cut = n.style.ellipsis && line.width > width + 0.5;
            let dots = cut.then(|| font::shape(&n.style.text.spec(), "…"));
            let limit = dots.as_ref().map_or(f32::INFINITY, |d| (width - d.width()).max(0.));
            let mut end = 0.;
            for f in &line.fragments {
                let item = &items[f.item];
                let reach = |stop: usize| f.x + item.shape.pen[stop] - item.shape.pen[f.range.start] + item.style.spacing * (stop - f.range.start) as f32;
                let mut stop = f.range.end;
                while stop > f.range.start && reach(stop) > limit {
                    stop -= 1;
                }
                end = reach(stop);
                self.text(m, &item.shape, f.range.start..stop, cx + f.x, cy + line.baseline, &item.style);
                if stop < f.range.end {
                    break;
                }
            }
            if let Some(dots) = dots {
                self.text(m, &dots, 0..1, cx + end, cy + line.baseline, &n.style.text);
            }
        }
    }
    fn text(&mut self, m: Matrix, shape: &Rc<Glyphs>, range: Range<usize>, x: f32, y: f32, t: &Type) {
        if range.is_empty() || !t.color.visible() {
            return;
        }
        let wide = shape.pen[range.end] - shape.pen[range.start] + t.spacing * range.len() as f32;
        let (x, y) = (f64::from(x), f64::from(y));
        self.push(m, Draw::Text { shape: shape.clone(), range, x, y, spacing: f64::from(t.spacing), color: t.color, shadow: t.shadow });
        if t.underline {
            let thick = f64::from((t.size / 14.).max(1.).round());
            let r = Rect { x, y: (y + 1.5 + thick).round(), w: f64::from(wide), h: thick };
            self.push(m, Draw::Fill(r, SQUARE, t.color));
        }
    }

    /// Form controls in the dark scheme of the browser.
    fn field(&mut self, index: usize, field: &Field) {
        let n = &self.tree.nodes[index];
        let t = &n.style.text;
        let [x, y, w, h] = n.content_area();
        let m = self.matrix(index);
        let spec = t.spec();
        let rect = |x: f32, y: f32, w: f32, h: f32| Rect { x: f64::from(x), y: f64::from(y), w: f64::from(w), h: f64::from(h) };
        // Baseline, ascent and descent of a line in the middle.
        let middle = |shape: &Glyphs| {
            let (a, d) = super::inline::metrics(t, Some((shape, 0..shape.pen.len())), self.tree.grid);
            (y + (h - a - d) / 2. + a, a, d)
        };
        match field {
            Field::Select(label) => {
                let shape = font::shape(&spec, label);
                self.push(m, Draw::Clip(rect(x, y, w - 8., h), SQUARE));
                // The browser centres a line of the first font, even when the
                // letters of another one would make it taller.
                let (a, d) = super::inline::metrics(t, None, self.tree.grid);
                self.text(m, &shape, 0..shape.pen.len() - 1, x + 4., y + (h - a - d) / 2. + a, t);
                self.push(m, Draw::Pop);
                // The chevron of Chromium's menu button hangs on whole pixels.
                let b = self.border_box(index);
                let k = m.a.abs();
                let at = Matrix::translate(b.x + b.w - CHEVRON_INSET * k, b.y + (b.h / 2.).floor()).then(Matrix::scale(k, k));
                thread_local!(static CHEVRON: Rc<Path> = Rc::new(crate::canvas::svg::path("M-8.6-2L-4.5 2.1L-.4-2")));
                let stroke = Stroke { color: t.color, width: 2., dash: Vec::new(), butt: true };
                self.push(Matrix::ONE, Draw::Vector(at, [Shape { path: CHEVRON.with(Rc::clone), fill: None, stroke: Some(stroke) }].into()));
            }
            Field::Range { value, accent } => {
                let mid = y + h / 2.;
                let at = x + 8. + (w - 16.) * value.clamp(0., 1.);
                let mut bar = |x: f32, w: f32, t: f32, c: Color| {
                    self.push(m, Draw::Fill(rect(x, mid - t / 2., w, t), [[f64::from(t / 2.); 2]; 4], c));
                };
                bar(x, w, 8., css("#858585"));
                bar(x + 1., w - 2., 6., css("#3b3b3b"));
                bar(x + 0.5, at - x, 7., *accent);
                bar(at - 7.75, 15.5, 15.5, *accent);
            }
            Field::Text { value, placeholder, caret, marked } => {
                let tint = if value.is_empty() { t.color(css("#757575")) } else { *t };
                let shape = font::shape(&spec, if value.is_empty() { placeholder } else { value });
                let (base, a, d) = middle(&shape);
                let place = |at: usize| {
                    let before: String = value.chars().take(at).collect();
                    let s = font::shape(&spec, &before);
                    s.width() + t.spacing * (s.pen.len() - 1) as f32
                };
                // Keep the caret in sight, also while it is dark.
                let caret = caret.map(|(at, lit)| (place(at), lit));
                let shift = caret.map_or(0., |(c, _)| (c + 1. - w).max(0.));
                self.push(m, Draw::Clip(rect(x, y, w, h), SQUARE));
                if let Some(r) = marked {
                    // Chromium's colour over that of the field, on whole pixels.
                    let (from, to) = (place(r.start), place(r.end));
                    let area = self.snap(index, [x + from - shift, base - a, to - from, a + d]);
                    self.push(Matrix::ONE, Draw::Fill(area, SQUARE, css("#375679")));
                }
                self.text(m, &shape, 0..shape.pen.len() - 1, x - shift, base, &tint);
                if let Some((c, true)) = caret {
                    self.push(m, Draw::Fill(rect(x + c - shift, base - a, 1., a + d), SQUARE, t.color));
                }
                self.push(m, Draw::Pop);
            }
            Field::Time(value, typed) => {
                self.push(m, Draw::Clip(rect(x, y, w, h), SQUARE));
                let mut at = x;
                // All parts stand on the line of the Korean one, if it is
                // there, and have the height of the digits.
                let (a, d) = super::inline::metrics(t, Some((&font::shape(&spec, "0"), 0..1)), self.tree.grid);
                let base = middle(&font::shape(&spec, if clock(value)[0].0.starts_with('오') { "오" } else { "0" })).0;
                // Every part which can be edited has a padding of one point.
                for (i, (part, pad)) in clock(value).into_iter().enumerate() {
                    let shape = font::shape(&spec, &part);
                    let count = shape.pen.len() - 1;
                    let wide = shape.width() + t.spacing * count as f32 + 2. * pad;
                    // Noon, space, hour, colon and minute.
                    let chosen = pad > 0. && *typed == Some(i / 2);
                    if chosen {
                        let area = self.snap(index, [at, base - a - 1., wide, a + d + 2.]);
                        self.push(Matrix::ONE, Draw::Fill(area, SQUARE, css("#99c8ff")));
                    }
                    let ink = if chosen { t.color(Color::BLACK) } else { *t };
                    self.text(m, &shape, 0..count, at + pad, base, &ink);
                    at += wide;
                }
                self.push(m, Draw::Pop);
                // The picker button: a 24 unit clock at 1 em.
                let size = f64::from(t.size);
                let k = size * 1.03 / 24.;
                let v = Matrix::new(k, 0., 0., k, f64::from(x + w) - size - 3.25, f64::from(y + h / 2.) - size / 2.);
                thread_local!(static CLOCK: Rc<Path> = Rc::new(crate::canvas::svg::path("M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0ZM11.8 7v5.6l4.6 2.7")));
                let stroke = Stroke { color: t.color, width: 2., dash: Vec::new(), butt: true };
                self.push(m, Draw::Vector(v, [Shape { path: CLOCK.with(Rc::clone), fill: None, stroke: Some(stroke) }].into()));
            }
        }
    }

    /// Painted as a whole, above the plain boxes around it.
    fn layered(&self, index: usize) -> bool {
        let n = &self.tree.nodes[index];
        let s = &n.style;
        s.positioned() || s.opacity < 1. || s.shift != [0.; 2] || s.scale != 1. || s.blur > 0. || s.overflow != Overflow::Visible && matches!(n.content, Content::Boxes)
    }
    fn gather(&self, index: usize, out: &mut Vec<(i32, usize)>) {
        for &c in &self.tree.nodes[index].children {
            if self.layered(c) {
                out.push((self.tree.nodes[c].style.z, c));
            } else {
                self.gather(c, out);
            }
        }
    }
    fn flow(&mut self, index: usize) {
        self.content(index);
        let tree = self.tree;
        for &c in &tree.nodes[index].children {
            if !self.layered(c) {
                self.decorations(c);
                self.flow(c);
            }
        }
    }
    /// A box and everything inside.
    pub fn layer(&mut self, index: usize) {
        let tree = self.tree;
        let style = &tree.nodes[index].style;
        if style.opacity <= 0. {
            return;
        }
        let one = Matrix::ONE;
        let outer = self.border_box(index);
        let k = self.matrix(index).a.abs();
        let radii = corners(style.radius, k, &outer);
        let fade = self.fade;
        let mut pops = 0;
        if style.opacity < 1. {
            self.push(one, Draw::Fade(style.opacity));
            self.fade *= style.opacity;
            pops += 1;
        }
        if style.blur > 0. {
            let sigma = style.blur * k as f32;
            self.push(one, Draw::Backdrop(outer, radii, sigma));
            let rect = [outer.x, outer.y, outer.w, outer.h].map(|v| v as f32);
            self.glass.push(Glass { rect, radius: radii[0][0] as f32, sigma, opacity: self.fade, shade: None });
        }
        self.decorations(index);
        if style.overflow != Overflow::Visible {
            let border = edges(style, k);
            self.push(one, Draw::Clip(inside(outer, border), shrunk(radii, border)));
            pops += 1;
        }
        let mut layers = Vec::new();
        self.gather(index, &mut layers);
        layers.sort_by_key(|l| l.0);
        let below = layers.partition_point(|l| l.0 < 0);
        for &(_, i) in &layers[..below] {
            self.layer(i);
        }
        self.flow(index);
        for &(_, i) in &layers[below..] {
            self.layer(i);
        }
        for _ in 0..pops {
            self.push(one, Draw::Pop);
        }
        self.fade = fade;
    }
}

/// Which part of a field of time a point in the window is on: noon, the hour
/// or the minute. None beside and between them. Chromium finds them a little
/// before they begin and end; measured on fields of three sizes with steps of a
/// quarter of a point, which this follows to half a point.
pub(crate) fn time_part<A: Copy + PartialEq>(tree: &Tree<A>, index: usize, value: &str, [x, y]: [f32; 2]) -> Option<usize> {
    const EARLY: f32 = 0.9;
    let [from, tall] = time_line(tree, index, value);
    if !(from - EARLY..from + tall - 0.2).contains(&y) {
        return None;
    }
    let n = &tree.nodes[index];
    let t = &n.style.text;
    let (spec, mut at) = (t.spec(), n.area()[0] + n.content_area()[0] - EARLY);
    for (i, (part, pad)) in clock(value).into_iter().enumerate() {
        let shape = font::shape(&spec, &part);
        let count = shape.pen.len() - 1;
        let wide = shape.width() + t.spacing * count as f32 + 2. * pad;
        if pad > 0. && (at..at + wide).contains(&x) {
            return Some(i / 2);
        }
        at += wide;
    }
    None
}
/// Top and height of these parts in the window.
pub(crate) fn time_line<A: Copy + PartialEq>(tree: &Tree<A>, index: usize, value: &str) -> [f32; 2] {
    let n = &tree.nodes[index];
    let ([_, top, ..], [_, dy, _, h], t) = (n.area(), n.content_area(), &n.style.text);
    let spec = t.spec();
    let tall = |text| {
        let (a, d) = super::inline::metrics(t, Some((&font::shape(&spec, text), 0..1)), tree.grid);
        (a + d, a)
    };
    let ((digits, up), (line, base)) = (tall("0"), tall(if clock(value)[0].0.starts_with('오') { "오" } else { "0" }));
    [top + dy + (h - line) / 2. + base - up - 1., digits + 2.]
}
/// "14:05" in the order of the Korean field, with the padding of each part.
fn clock(value: &str) -> [(String, f32); 5] {
    if let Some([noon, h, m]) = crate::edit::parts(value) {
        return [(noon.into(), 1.), (" ".into(), 0.), (h.into(), 1.), (":".into(), 0.), (m.into(), 1.)];
    }
    let (h, m) = value.split_once(':').unwrap_or_default();
    let (noon, hour) = match h.parse::<u32>() {
        Ok(h) => (if h < 12 { "오전" } else { "오후" }, format!("{:02}", (h + 11) % 12 + 1)),
        Err(_) => ("--", "--".into()),
    };
    let minute = if m.is_empty() { "--" } else { m };
    [(noon.into(), 1.), (" ".into(), 0.), (hour, 1.), (":".into(), 0.), (minute.into(), 1.)]
}

/// From the right edge of a list to its chevron.
const CHEVRON_INSET: f64 = 2.2;

/// Borders cover whole pixels, but at least one.
fn edges(style: &Style, k: f64) -> [f64; 4] {
    style.border.map(|b| if b > 0. { (f64::from(b) * k).floor().max(1.) } else { 0. })
}
pub(super) fn inside(r: Rect, [t, rt, b, l]: [f64; 4]) -> Rect {
    Rect { x: r.x + l, y: r.y + t, w: (r.w - l - rt).max(0.), h: (r.h - t - b).max(0.) }
}
fn corners(radius: f32, k: f64, r: &Rect) -> Radii {
    [[(f64::from(radius) * k).min(r.w / 2.).min(r.h / 2.); 2]; 4]
}
pub(super) fn shrunk(q: Radii, [t, r, b, l]: [f64; 4]) -> Radii {
    let cut = |v: [f64; 2], x: f64, y: f64| [(v[0] - x).max(0.), (v[1] - y).max(0.)];
    [cut(q[0], l, t), cut(q[1], r, t), cut(q[2], r, b), cut(q[3], l, b)]
}
fn scaled(s: &Shadow, k: f64) -> Shadow {
    let k = k as f32;
    Shadow { x: s.x * k, y: s.y * k, blur: s.blur * k, spread: s.spread * k, ..*s }
}

/// Stops along a line across the box, which runs at a CSS angle.
fn linear(r: Rect, degrees: f64, stops: Vec<(f64, Color)>) -> Gradient {
    let (s, c) = degrees.to_radians().sin_cos();
    let half = ((r.w * s).abs() + (r.h * c).abs()) / 2.;
    let (x, y) = (r.x + r.w / 2., r.y + r.h / 2.);
    Gradient {
        from: [x - s * half, y + c * half, -1.],
        to: [x + s * half, y - c * half, -1.],
        stops,
        premultiplied: true,
        matrix: Matrix::ONE,
    }
}
/// From the lowest to the highest.
fn washes(wash: Wash, r: Rect, k: f64) -> Vec<Gradient> {
    match wash {
        Wash::None => Vec::new(),
        _ if r.w <= 0. || r.h <= 0. => Vec::new(),
        Wash::Instruments => {
            let stops = vec![(0., css("#01071152")), (0.24, Color::CLEAR), (0.75, Color::CLEAR), (1., css("#0306126b"))];
            vec![linear(r, 180., stops)]
        }
        Wash::Bar(at, a, b) => {
            let at = f64::from(at.clamp(0., 1.));
            vec![linear(r, 90., vec![(0., a), (at, a), (at, b), (1., b)])]
        }
        Wash::Right(at, c) => vec![linear(r, 90., vec![(0., c.alpha(0.)), (f64::from(at), c.alpha(0.)), (1., c)])],
        Wash::Low(at, c) => vec![linear(r, 180., vec![(0., c.alpha(0.)), (f64::from(at), c.alpha(0.)), (1., c)])],
        Wash::Down(c) => vec![linear(r, 180., vec![(0., Color::CLEAR), (1., c)])],
        Wash::Train(tint) => {
            // Mixed colours blend in Oklab: short steps along that curve.
            let (from, to) = (css("#15263f").mix(tint, 0.9), css("#142335"));
            let steps = (0..=16).map(|i| (0.95 * f64::from(i) / 16., from.mix_oklab(to, i as f32 / 16.)));
            let ground = linear(r, 135., steps.chain([(1., to)]).collect());
            let mut light = linear(r, 0., vec![(0., css("#ddefff9e")), (0.65, Color::CLEAR), (1., Color::CLEAR)]);
            let (x, y) = (r.w * 0.67, r.h * 0.52);
            let (rx, ry) = (x.max(r.w - x) * std::f64::consts::SQRT_2, y.max(r.h - y) * std::f64::consts::SQRT_2);
            (light.from, light.to) = ([0.; 3], [0., 0., 1.]);
            light.matrix = Matrix::new(rx, 0., 0., ry, r.x + x, r.y + y);
            // Thin stripes, 26 points apart.
            let mut stripes = linear(r, -43., Vec::new());
            let long = (stripes.to[0] - stripes.from[0]).hypot(stripes.to[1] - stripes.from[1]) / k;
            let (faint, clear) = (css("#ffffff0a"), css("#ffffff00"));
            let mut at = 0.;
            while at < long {
                stripes.stops.extend([(at, clear), (at + 24., clear), (at + 25., faint), (at + 26., faint)]);
                at += 26.;
            }
            let last = stripes.stops.partition_point(|s| s.0 < long);
            stripes.stops.truncate(last);
            stripes.stops.iter_mut().for_each(|s| s.0 /= long);
            vec![ground, light, stripes]
        }
    }
}
