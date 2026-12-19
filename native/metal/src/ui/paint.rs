//! Painting: an ordered list of drawing operations, compared with the last
//! one so that only the changed part of the bitmap is redrawn.
use super::{
    css::Pseudo,
    dom::Id,
    inline::{Item, Piece},
    layout::Content,
    page::{Box4, Page, hull, union},
    style::{Background, GradientShape, Overflow, Shadow, Style},
    svg,
};
pub use seoul_ui::core::Shade;
use crate::canvas::{
    color::Color,
    ffi::{Matrix, Rect},
    font::{self, Shape},
    surface::{Gradient, Image, Paint, Path, Stroke, Surface},
};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    rc::Rc,
    sync::Arc,
};

type Radii = [[f64; 2]; 4];

#[derive(Clone)]
enum Draw {
    /// Restrict what follows, until the matching `Pop`.
    Clip(Rect, Radii),
    Polygon(Vec<(f64, f64)>),
    Fade(f32),
    /// Shadow of everything until the matching `Pop`, in device pixels.
    Cast(Shadow),
    Pop,
    Fill(Rect, Radii, Color),
    Gradient(Rect, Radii, Arc<Gradient>),
    /// Outer and inner outline with one colour between them.
    Ring(Rect, Radii, Rect, Radii, Color),
    Shadow(Rect, Radii, Shadow),
    Inset(Rect, Radii, Shadow),
    Text {
        shape: Rc<Shape>,
        range: (usize, usize),
        x: f64,
        y: f64,
        spacing: f64,
        color: Color,
        shadows: Rc<Vec<Shadow>>,
    },
    Vector(Matrix, Rc<Vec<svg::Shape>>),
    Image { image: Image, version: u64, to: Rect, brightness: f32 },
    /// Blur everything below, in pixels of standard deviation.
    Backdrop(Rect, Radii, f32),
}
struct Op {
    key: u64,
    /// Device pixels: left, top, right, bottom.
    bounds: [i32; 4],
    matrix: Matrix,
    draw: Draw,
}

/// Part of the scene behind the page which shows through blurred.
#[derive(Clone, Debug, PartialEq)]
pub struct Glass {
    /// Device pixels: x, y, width, height.
    pub rect: [f32; 4],
    pub radius: f32,
    pub sigma: f32,
    /// Order among the glasses: later ones lie on top.
    pub opacity: f32,
    /// What the interface below a veil hides of the scene.
    pub shade: Option<std::sync::Arc<Shade>>,
}

#[derive(Default)]
pub struct Painter {
    ops: Vec<Op>,
    masks: HashMap<[i32; 8], Rc<(Vec<u8>, usize, usize, i32)>>,
    pub glass: Vec<Glass>,
    /// Boxes from back to front with the visible device area.
    order: Vec<(usize, [i32; 4])>,
    generation: u64,
    scale: f64,
}

struct Writer<'a> {
    page: &'a Page,
    pictures: &'a dyn Fn(Id) -> Option<(Image, u64)>,
    scale: f64,
    ops: Vec<Op>,
    glass: Vec<Glass>,
    clips: Vec<[i32; 4]>,
    fade: f32,
    /// Reach of the shadows cast by the surrounding elements.
    spill: f32,
    limit: [i32; 4],
    order: Vec<(usize, [i32; 4])>,
}

fn whole(v: f64) -> i32 {
    v.clamp(-1e8, 1e8) as i32
}
fn device(b: Box4) -> [i32; 4] {
    [
        whole(f64::from(b[0]).floor()),
        whole(f64::from(b[1]).floor()),
        whole(f64::from(b[0] + b[2]).ceil()),
        whole(f64::from(b[1] + b[3]).ceil()),
    ]
}
fn overlap(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}
fn empty(a: [i32; 4]) -> bool {
    a[0] >= a[2] || a[1] >= a[3]
}

struct Key(DefaultHasher);
impl Key {
    fn new(kind: u8, m: Matrix) -> Self {
        let mut k = Self(DefaultHasher::new());
        kind.hash(&mut k.0);
        k.num(&[m.a, m.b, m.c, m.d, m.e, m.f]);
        k
    }
    fn num(&mut self, v: &[f64]) {
        for x in v {
            x.to_bits().hash(&mut self.0);
        }
    }
    fn rect(&mut self, r: &Rect, radii: &Radii) {
        self.num(&[r.x, r.y, r.w, r.h]);
        self.num(radii.as_flattened());
    }
    fn color(&mut self, c: Color) {
        self.num(&c.0.map(f64::from));
    }
    fn shadow(&mut self, s: &Shadow) {
        self.num(&[s.x, s.y, s.blur, s.spread].map(f64::from));
        self.color(s.color);
    }
}

impl Writer<'_> {
    fn push(&mut self, m: Matrix, draw: Draw) {
        let area = |r: &Rect| hull(m, [r.x as f32, r.y as f32, r.w as f32, r.h as f32]);
        let grow = |b: Box4, by: f32| [b[0] - by, b[1] - by, b[2] + 2. * by, b[3] + 2. * by];
        let scale = m.det().abs().sqrt() as f32;
        let spread = |s: &Shadow, r: &Rect| {
            let mut b = grow(area(r), (s.spread + s.blur * 1.5) * scale + 2.);
            b[0] += s.x * scale;
            b[1] += s.y * scale;
            b
        };
        let mut key = Key::new(0, m);
        let bounds = match &draw {
            Draw::Clip(r, q) => {
                1.hash(&mut key.0);
                key.rect(r, q);
                area(r)
            }
            Draw::Polygon(p) => {
                2.hash(&mut key.0);
                let mut b: Option<Box4> = None;
                for &(x, y) in p {
                    key.num(&[x, y]);
                    let q = area(&Rect { x, y, w: 0., h: 0. });
                    b = Some(b.map_or(q, |b| union(b, q)));
                }
                b.unwrap_or_default()
            }
            Draw::Fade(a) => {
                3.hash(&mut key.0);
                key.num(&[f64::from(*a)]);
                [-1e7, -1e7, 2e7, 2e7]
            }
            Draw::Cast(s) => {
                13.hash(&mut key.0);
                key.shadow(s);
                [-1e7, -1e7, 2e7, 2e7]
            }
            Draw::Pop => [-1e7, -1e7, 2e7, 2e7],
            Draw::Fill(r, q, c) => {
                4.hash(&mut key.0);
                key.rect(r, q);
                key.color(*c);
                area(r)
            }
            Draw::Gradient(r, q, g) => {
                5.hash(&mut key.0);
                key.rect(r, q);
                key.num(&g.from);
                key.num(&g.to);
                let m = g.matrix;
                key.num(&[m.a, m.b, m.c, m.d, m.e, m.f]);
                for (p, c) in &g.stops {
                    key.num(&[*p]);
                    key.color(*c);
                }
                area(r)
            }
            Draw::Ring(r, q, s, t, c) => {
                6.hash(&mut key.0);
                key.rect(r, q);
                key.rect(s, t);
                key.color(*c);
                area(r)
            }
            Draw::Shadow(r, q, s) => {
                7.hash(&mut key.0);
                key.rect(r, q);
                key.shadow(s);
                spread(s, r)
            }
            Draw::Inset(r, q, s) => {
                8.hash(&mut key.0);
                key.rect(r, q);
                key.shadow(s);
                area(r)
            }
            Draw::Text { shape, range, x, y, spacing, color, shadows } => {
                9.hash(&mut key.0);
                (Rc::as_ptr(shape) as usize, range).hash(&mut key.0);
                key.num(&[*x, *y, *spacing]);
                key.color(*color);
                let size = shape.runs.iter().map(|r| r.font.size).fold(0., f64::max);
                let w = f64::from(shape.pen[range.1] - shape.pen[range.0]) + spacing * (range.1 - range.0) as f64;
                let r = Rect { x: x - size * 0.4, y: y - size * 1.3, w: w + size * 0.8, h: size * 1.9 };
                let mut b = area(&r);
                for s in shadows.iter() {
                    key.shadow(s);
                    b = union(b, spread(s, &r));
                }
                b
            }
            Draw::Vector(v, shapes) => {
                10.hash(&mut key.0);
                key.num(&[v.a, v.b, v.c, v.d, v.e, v.f]);
                let mut b: Option<Box4> = None;
                for s in shapes.iter() {
                    let r = s.path.bounds();
                    key.num(&[r.x, r.y, r.w, r.h]);
                    if let Some(c) = s.fill {
                        key.color(c);
                    }
                    let mut wide = 0.;
                    if let Some((c, w, cap, join, dash, phase)) = &s.stroke {
                        key.color(*c);
                        key.num(&[*w, f64::from(*cap), f64::from(*join), *phase]);
                        key.num(dash);
                        wide = *w;
                    }
                    let q = hull(
                        m.then(*v),
                        [(r.x - wide) as f32, (r.y - wide) as f32, (r.w + 2. * wide) as f32, (r.h + 2. * wide) as f32],
                    );
                    b = Some(b.map_or(q, |b| union(b, q)));
                }
                b.unwrap_or_default()
            }
            Draw::Image { to, brightness, version, image } => {
                11.hash(&mut key.0);
                (version, image.width()).hash(&mut key.0);
                key.num(&[to.x, to.y, to.w, to.h, f64::from(*brightness)]);
                area(to)
            }
            Draw::Backdrop(r, q, s) => {
                12.hash(&mut key.0);
                key.rect(r, q);
                key.num(&[f64::from(*s)]);
                area(r)
            }
        };
        let clip = self.clips.last().copied().unwrap_or(self.limit);
        let bounds = overlap(device(grow(bounds, self.spill)), clip);
        match draw {
            Draw::Clip(..) | Draw::Polygon(_) => self.clips.push(bounds),
            Draw::Fade(_) | Draw::Cast(_) => self.clips.push(clip),
            Draw::Pop => {
                self.clips.pop();
            }
            _ if empty(bounds) => return,
            _ => (),
        }
        self.ops.push(Op {
            key: key.0.finish(),
            bounds,
            matrix: m,
            draw,
        });
    }

    fn page_matrix(&self, index: usize) -> Matrix {
        Matrix::scale(self.scale, self.scale).then(self.page.places[index].matrix)
    }
    /// Border box snapped to whole device pixels, with its own transform.
    fn snapped(&self, index: usize) -> (Matrix, Rect) {
        let p = &self.page.places[index];
        self.snap(index, [0., 0., p.width, p.height])
    }
    fn snap(&self, index: usize, [x, y, w, h]: Box4) -> (Matrix, Rect) {
        let m = self.page_matrix(index);
        let r = [x, y, w, h].map(f64::from);
        if m.b == 0. && m.c == 0. {
            let (a, b) = m.apply(r[0], r[1]);
            let (c, d) = m.apply(r[0] + r[2], r[1] + r[3]);
            let (a, b, c, d) = (round(a), round(b), round(c), round(d));
            return (Matrix::ONE, Rect { x: a, y: b, w: c - a, h: d - b });
        }
        (m, Rect { x: r[0], y: r[1], w: r[2], h: r[3] })
    }
    /// Scale from CSS lengths to the space of a snapped box.
    fn unit(&self, index: usize, m: Matrix) -> f64 {
        if m == Matrix::ONE { self.page_matrix(index).a.abs() } else { 1. }
    }
    fn radii(&self, index: usize, style: &Style, k: f64) -> Radii {
        let (w, h) = self.page.tree.boxes[index].size();
        [0, 1, 2, 3].map(|i| {
            [f64::from(style.radius[i].resolve(w)) * k, f64::from(style.radius[i].resolve(h)) * k]
        })
    }

    fn decorations(&mut self, index: usize) {
        let clip = self.clips.last().copied().unwrap_or(self.limit);
        self.order.push((index, clip));
        let style = self.page.tree.boxes[index].style.clone();
        // A slider keeps the look of the system and ignores author boxes.
        let slider = self.page.tree.boxes[index].source.is_some_and(|(id, _)| self.page.dom.attr(id, "type") == Some("range"));
        if !style.text.visible || slider {
            return;
        }
        let (m, outer) = self.snapped(index);
        let k = self.unit(index, m);
        let radii = fitted(self.radii(index, &style, k), &outer);
        for s in style.shadow.iter().rev().filter(|s| !s.inset) {
            self.push(m, Draw::Shadow(outer, radii, scaled(s, k)));
        }
        let border = style.border.map(|b| if b > 0. { (f64::from(b) * k).floor().max(1.) } else { 0. });
        let inner = inside(outer, border);
        let inner_radii = shrunk(radii, border);
        if style.background.visible() {
            // Keep the background from showing around an opaque, round border.
            let covered = radii != Radii::default() && (0..4).all(|i| border[i] > 0. && style.border_color[i].0[3] == 1.);
            let half = if covered { border.map(|b| b / 2.) } else { [0.; 4] };
            self.push(m, Draw::Fill(inside(outer, half), shrunk(radii, half), style.background));
        }
        for layer in style.layers.iter().rev() {
            if let Some(g) = gradient(layer, inner, k) {
                self.push(m, Draw::Gradient(outer, radii, Arc::new(g)));
            }
        }
        for s in style.shadow.iter().rev().filter(|s| s.inset) {
            self.push(m, Draw::Inset(inner, inner_radii, scaled(s, k)));
        }
        if border.iter().any(|&b| b > 0.) {
            let mut tints: Vec<Color> = Vec::new();
            for i in 0..4 {
                if border[i] > 0. && !tints.contains(&style.border_color[i]) {
                    tints.push(style.border_color[i]);
                }
            }
            for c in tints {
                if c.visible() {
                    let own = [0, 1, 2, 3].map(|i| if style.border_color[i] == c { border[i] } else { 0. });
                    let hole = inside(outer, own);
                    self.push(m, Draw::Ring(outer, radii, hole, shrunk(radii, own), c));
                }
            }
        }
        if let Some((w, c)) = style.outline {
            let gap = f64::from(style.outline_offset) * k;
            let w = (f64::from(w) * k).floor().max(1.);
            let near = inside(outer, [-gap; 4]);
            let far = inside(near, [-w; 4]);
            let grow = |by: f64| radii.map(|r| r.map(|v| if v > 0. { v + by } else { 0. }));
            self.push(m, Draw::Ring(far, grow(gap + w), near, grow(gap), c));
        }
    }

    fn content(&mut self, index: usize) {
        let b = &self.page.tree.boxes[index];
        if !b.style.text.visible {
            return;
        }
        match &b.content {
            Content::Inline(items) => self.lines(index, items),
            Content::Replaced(_) => {
                let id = b.source.unwrap().0;
                let area = b.content_box();
                if self.page.dom.tag(id) == "svg" {
                    let styles = &self.page.styles;
                    // Drawings start on a whole pixel, like images.
                    let (m, r) = self.snap(index, area);
                    let area = [r.x as f32, r.y as f32, r.w as f32, r.h as f32];
                    let (v, shapes) = svg::shapes(&self.page.dom, id, &|i| styles.get(&(i, Pseudo::None)).cloned(), area);
                    self.push(m, Draw::Vector(v, Rc::new(shapes)));
                } else if let Some((image, version)) = (self.pictures)(id) {
                    let style = b.style.clone();
                    let (m, r) = self.snap(index, area);
                    let (iw, ih) = (image.width() as f64, image.height() as f64);
                    let mut to = r;
                    if style.fit_contain || style.fit_cover {
                        let (a, b) = (r.w / iw, r.h / ih);
                        let k = if style.fit_contain { a.min(b) } else { a.max(b) };
                        to = Rect { x: r.x + (r.w - iw * k) / 2., y: r.y + (r.h - ih * k) / 2., w: iw * k, h: ih * k };
                    }
                    if style.fit_cover {
                        self.push(m, Draw::Clip(r, Default::default()));
                    }
                    self.push(
                        m,
                        Draw::Image { image, version: version << 32 | u64::from(id), to, brightness: style.brightness },
                    );
                    if style.fit_cover {
                        self.push(m, Draw::Pop);
                    }
                }
            }
            Content::Control(_) => self.control(index),
            _ => (),
        }
    }

    fn lines(&mut self, index: usize, items: &[Item]) {
        let b = &self.page.tree.boxes[index];
        let [cx, cy, width, _] = b.content_box();
        let m = self.page_matrix(index);
        let nowrap = b.style.ellipsis;
        for line in &b.lines {
            let cut = nowrap && line.width > width + 0.5;
            let mut limit = f32::INFINITY;
            if cut {
                let dots = font::shape(&b.style.spec(), "…");
                limit = (width - dots.width()).max(0.);
            }
            let mut end = 0.;
            for f in &line.fragments {
                match f.piece {
                    Piece::Text { item, start, end: stop } => {
                        let Item::Text { style, shape, .. } = &items[item] else { continue };
                        if !style.text.visible {
                            continue;
                        }
                        let gap = style.text.spacing;
                        let mut stop = stop;
                        while stop > start && f.x + shape.pen[stop] - shape.pen[start] + gap * (stop - start) as f32 > limit {
                            stop -= 1;
                        }
                        end = f.x + shape.pen[stop] - shape.pen[start] + gap * (stop - start) as f32;
                        self.text(m, shape, (start, stop), cx + f.x, cy + line.baseline, style);
                    }
                    Piece::Span(item) => {
                        let Item::Open { style, .. } = &items[item] else { continue };
                        if !style.background.visible() && style.border == [0.; 4] {
                            continue;
                        }
                        let face = font::primary(&style.spec());
                        let top = face.ascent + style.padding[0].resolve(0.) + style.border[0];
                        let tall = top + face.descent + style.padding[2].resolve(0.) + style.border[2];
                        let (sm, r) = self.snap(index, [cx + f.x, cy + line.baseline - top, f.width, tall]);
                        let k = self.unit(index, sm);
                        let q = fitted([0, 1, 2, 3].map(|i| [f64::from(style.radius[i].resolve(f.width)) * k; 2]), &r);
                        if style.background.visible() {
                            self.push(sm, Draw::Fill(r, q, style.background));
                        }
                        let border = style.border.map(|b| if b > 0. { (f64::from(b) * k).floor().max(1.) } else { 0. });
                        if border != [0.; 4] {
                            self.push(sm, Draw::Ring(r, q, inside(r, border), shrunk(q, border), style.border_color[0]));
                        }
                    }
                    Piece::Atomic(_) => (),
                }
            }
            if cut {
                let style = b.style.clone();
                let dots = font::shape(&style.spec(), "…");
                self.text(m, &dots, (0, 1), cx + end, cy + line.baseline, &style);
            }
        }
    }
    fn text(&mut self, m: Matrix, shape: &Rc<Shape>, range: (usize, usize), x: f32, y: f32, style: &Style) {
        if range.0 >= range.1 {
            return;
        }
        let t = &style.text;
        self.push(
            m,
            Draw::Text {
                shape: shape.clone(),
                range,
                x: f64::from(x),
                y: f64::from(y),
                spacing: f64::from(t.spacing),
                color: t.color,
                shadows: t.shadow.clone(),
            },
        );
        if style.underline {
            let w = shape.pen[range.1] - shape.pen[range.0] + t.spacing * (range.1 - range.0) as f32;
            let thick = (t.size / 14.).max(1.).round();
            let r = Rect { x: f64::from(x), y: f64::from((y + 1.5 + thick).round()), w: f64::from(w), h: f64::from(thick) };
            self.push(m, Draw::Fill(r, Default::default(), t.color));
        }
    }

    /// Form controls in the dark scheme of the browser.
    fn control(&mut self, index: usize) {
        let b = &self.page.tree.boxes[index];
        let id = b.source.unwrap().0;
        let dom = &self.page.dom;
        let e = dom.as_element(id).unwrap();
        let style = b.style.clone();
        let [x, y, w, h] = b.content_box();
        let m = self.page_matrix(index);
        let spec = style.spec();
        let baseline = |shape: &Shape| {
            let (a, d) = super::inline::metrics(&style, Some((shape, 0..shape.pen.len())));
            (y + (h - a - d) / 2. + a, a, d)
        };
        match (&*e.tag, e.attr("type").unwrap_or("text")) {
            ("select", _) => {
                let label = self.page.selected(id).map(|o| dom.content(o)).unwrap_or_default();
                let shape = font::shape(&spec, label.trim_matches(|c: char| c.is_ascii_whitespace()));
                let n = shape.pen.len() - 1;
                self.push(m, Draw::Clip(Rect { x: f64::from(x), y: f64::from(y), w: f64::from(w - 8.), h: f64::from(h) }, Default::default()));
                self.text(m, &shape, (0, n), x + 4., baseline(&shape).0, &style);
                self.push(m, Draw::Pop);
                // The chevron of Chromium's menu button.
                let (full, tall) = b.size();
                let right = f64::from(full - style.border[1]) - 3.2;
                let mid = f64::from(tall) / 2. - 0.3;
                let mut p = Path::default();
                p.move_to(Matrix::ONE, right - 8.6, mid - 2.);
                p.line_to(Matrix::ONE, right - 4.5, mid + 2.1);
                p.line_to(Matrix::ONE, right - 0.4, mid - 2.);
                let stroke = (style.text.color, 2., 0, 0, Vec::new(), 0.);
                self.push(m, Draw::Vector(Matrix::ONE, Rc::new(vec![svg::Shape { path: Rc::new(p), fill: None, stroke: Some(stroke) }])));
            }
            ("input", "range") => {
                let value = self.page.value(id).parse::<f32>().unwrap_or(0.);
                let n = |k: &str, v: f32| e.attr(k).and_then(|v| v.parse().ok()).unwrap_or(v);
                let (lo, hi) = (n("min", 0.), n("max", 100.));
                let t = ((value - lo) / (hi - lo)).clamp(0., 1.);
                let mid = y + h / 2.;
                let at = x + 8. + (w - 16.) * t;
                let bar = |x: f32, w: f32, t: f32| Rect { x: f64::from(x), y: f64::from(mid - t / 2.), w: f64::from(w), h: f64::from(t) };
                let round = |r: f64| [[r, r]; 4];
                self.push(m, Draw::Fill(bar(x, w, 8.), round(4.), Color::parse("#858585").unwrap()));
                self.push(m, Draw::Fill(bar(x + 1., w - 2., 6.), round(3.), Color::parse("#3b3b3b").unwrap()));
                self.push(m, Draw::Fill(bar(x + 0.5, at - x, 7.), round(3.5), style.accent));
                self.push(m, Draw::Fill(bar(at - 7.75, 15.5, 15.5), round(7.75), style.accent));
            }
            ("input", "checkbox") => {
                let on = e.checked.unwrap_or(e.attr("checked").is_some());
                let r = Rect { x: f64::from(x), y: f64::from(y), w: f64::from(w), h: f64::from(h) };
                let fill = if on { style.accent } else { Color::parse("#3b3b3b").unwrap() };
                self.push(m, Draw::Fill(r, [[2.5; 2]; 4], fill));
            }
            ("input", kind) => {
                let value = self.page.shown(id);
                let mut tint = style.clone();
                let shown = if kind == "time" {
                    clock_label(&value)
                } else if value.is_empty() {
                    let mut s = (*style).clone();
                    s.text.color = Color::parse("#757575").unwrap();
                    tint = Rc::new(s);
                    e.attr("placeholder").unwrap_or("").to_owned()
                } else {
                    value
                };
                self.push(m, Draw::Clip(Rect { x: f64::from(x), y: f64::from(y), w: f64::from(w), h: f64::from(h) }, Default::default()));
                let shape = font::shape(&spec, &shown);
                let (base, a, d) = baseline(&shape);
                if kind == "time" {
                    self.clock_fields(m, &shown, x, base, &tint);
                } else {
                    let n = shape.pen.len() - 1;
                    self.text(m, &shape, (0, n), x, base, &tint);
                    if dom.focus == Some(id) && self.page.caret_on() {
                        let before = self.page.caret_text(id);
                        let at = font::shape(&spec, &before);
                        let cx = x + at.width() + style.text.spacing * (at.pen.len() - 1) as f32;
                        let r = Rect { x: f64::from(cx), y: f64::from(base - a), w: 1., h: f64::from(a + d) };
                        self.push(m, Draw::Fill(r, Default::default(), style.text.color));
                    }
                }
                self.push(m, Draw::Pop);
                if kind == "time" {
                    // The picker button: a 24 unit clock at 1 em.
                    let size = f64::from(style.text.size);
                    let k = size * 1.03 / 24.;
                    let v = Matrix::new(k, 0., 0., k, f64::from(x + w) - size - 3.25, f64::from(y + h / 2.) - size / 2.);
                    let shape = |d: &str| svg::Shape {
                        path: Rc::new(svg::path(d)),
                        fill: None,
                        stroke: Some((style.text.color, 2., 0, 0, Vec::new(), 0.)),
                    };
                    self.push(m, Draw::Vector(v, Rc::new(vec![shape("M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0Z"), shape("M11.8 7v5.6l4.6 2.7")])));
                }
            }
            _ => (),
        }
    }
    fn clock_fields(&mut self, m: Matrix, label: &str, x: f32, base: f32, style: &Style) {
        // "오전|12|:|00": every field has a padding of one pixel.
        let spec = style.spec();
        let mut x = x;
        for (i, part) in label.split('|').enumerate() {
            let shape = font::shape(&spec, part);
            let n = shape.pen.len() - 1;
            let field = i != 1 && part != ":";
            let pad = if field { 1. } else { 0. };
            self.text(m, &shape, (0, n), x + pad, base, style);
            x += shape.width() + style.text.spacing * n as f32 + 2. * pad;
        }
    }

    fn special(&self, index: usize) -> bool {
        let s = &self.page.tree.boxes[index].style;
        s.positioned() || s.opacity < 1. || !s.transform.is_empty() || s.isolate || s.backdrop_blur > 0. || !s.drop_shadows.is_empty()
            || s.overflow[0] != Overflow::Visible && !matches!(self.page.tree.boxes[index].content, Content::Replaced(_))
    }
    fn modal(&self, index: usize) -> bool {
        self.page.tree.boxes[index]
            .source
            .is_some_and(|(id, _)| self.page.dom.as_element(id).is_some_and(|e| e.modal && e.attr("open").is_some()))
    }
    fn offspring(&self, index: usize) -> Vec<usize> {
        let b = &self.page.tree.boxes[index];
        let mut out = b.children.clone();
        if let Content::Inline(items) = &b.content {
            out.extend(items.iter().filter_map(|i| match i {
                Item::Atomic(i) => Some(*i),
                _ => None,
            }));
        }
        out
    }
    fn gather(&self, index: usize, out: &mut Vec<usize>) {
        for c in self.offspring(index) {
            if self.modal(c) {
                continue;
            }
            if self.special(c) {
                out.push(c);
            } else {
                self.gather(c, out);
            }
        }
    }
    fn flow(&mut self, index: usize) {
        self.content(index);
        for c in self.offspring(index) {
            if !self.special(c) && !self.modal(c) {
                self.decorations(c);
                self.flow(c);
            }
        }
    }

    /// A stacking context and everything inside.
    fn context(&mut self, index: usize) {
        let style = self.page.tree.boxes[index].style.clone();
        if style.opacity <= 0. {
            return;
        }
        let (m, outer) = self.snapped(index);
        let k = self.unit(index, m);
        let radii = fitted(self.radii(index, &style, k), &outer);
        let fade = self.fade;
        if style.opacity < 1. {
            self.push(m, Draw::Fade(style.opacity));
            self.fade *= style.opacity;
        }
        if style.backdrop_blur > 0. && style.text.visible {
            self.push(m, Draw::Backdrop(outer, radii, style.backdrop_blur * k as f32));
            let [x, y, w, h] = hull(m, [outer.x as f32, outer.y as f32, outer.w as f32, outer.h as f32]);
            self.glass.push(Glass {
                rect: [x, y, w, h],
                radius: radii[0][0] as f32,
                sigma: style.backdrop_blur * k as f32,
                opacity: self.fade,
                shade: None,
            });
        }
        let mut pops = usize::from(style.opacity < 1.);
        let spill = self.spill;
        // Filters apply from the first to the last, so the last is outermost.
        for s in style.drop_shadows.iter().rev() {
            let k = self.page_matrix(index).det().abs().sqrt();
            let s = scaled(s, k);
            // The length is a standard deviation here.
            self.spill += s.blur * 3. + s.x.abs().max(s.y.abs()) + 1.;
            self.push(Matrix::ONE, Draw::Cast(s));
            pops += 1;
        }
        if let Some(points) = &style.clip {
            let (w, h) = self.page.tree.boxes[index].size();
            let list = points.iter().map(|p| (f64::from(p[0].resolve(w)), f64::from(p[1].resolve(h)))).collect();
            self.push(self.page_matrix(index), Draw::Polygon(list));
            pops += 1;
        }
        self.decorations(index);
        let replaced = matches!(self.page.tree.boxes[index].content, Content::Replaced(_) | Content::Control(_));
        if style.overflow[0] != Overflow::Visible && !replaced {
            let border = style.border.map(|b| (f64::from(b) * k).floor());
            self.push(m, Draw::Clip(inside(outer, border), shrunk(radii, border)));
            pops += 1;
        }
        let mut layers = Vec::new();
        self.gather(index, &mut layers);
        let z = |i: &usize| self.page.tree.boxes[*i].style.z.unwrap_or(0);
        let mut order: Vec<(i32, usize)> = layers.iter().map(|i| (z(i), *i)).collect();
        order.sort_by_key(|o| o.0);
        for &(z, i) in order.iter().filter(|o| o.0 < 0) {
            let _ = z;
            self.context(i);
        }
        self.flow(index);
        for &(_, i) in order.iter().filter(|o| o.0 >= 0) {
            self.context(i);
        }
        for _ in 0..pops {
            self.push(m, Draw::Pop);
        }
        self.fade = fade;
        self.spill = spill;
    }
}

fn round(v: f64) -> f64 {
    (v + 0.5).floor()
}
fn inside(r: Rect, [t, rt, b, l]: [f64; 4]) -> Rect {
    Rect { x: r.x + l, y: r.y + t, w: (r.w - l - rt).max(0.), h: (r.h - t - b).max(0.) }
}
fn fitted(mut q: Radii, r: &Rect) -> Radii {
    let mut k: f64 = 1.;
    for (side, a, b, axis) in [(r.w, 0, 1, 0), (r.h, 1, 2, 1), (r.w, 2, 3, 0), (r.h, 3, 0, 1)] {
        let sum = q[a][axis] + q[b][axis];
        if sum > side {
            k = k.min(side / sum);
        }
    }
    q.as_flattened_mut().iter_mut().for_each(|v| *v *= k);
    q
}
fn shrunk(q: Radii, [t, r, b, l]: [f64; 4]) -> Radii {
    let cut = |v: [f64; 2], x: f64, y: f64| [(v[0] - x).max(0.), (v[1] - y).max(0.)];
    [cut(q[0], l, t), cut(q[1], r, t), cut(q[2], r, b), cut(q[3], l, b)]
}
fn scaled(s: &Shadow, k: f64) -> Shadow {
    let k = k as f32;
    Shadow { x: s.x * k, y: s.y * k, blur: s.blur * k, spread: s.spread * k, ..s.clone() }
}
/// "14:05" in the order of the Korean date field.
fn clock_label(value: &str) -> String {
    let Some((h, m)) = value.split_once(':') else {
        return "--|--|:|--".into();
    };
    let h: u32 = h.parse().unwrap_or(0);
    format!("{}| |{:02}|:|{}", if h < 12 { "오전" } else { "오후" }, (h + 11) % 12 + 1, &m[..m.len().min(2)])
}

fn gradient(b: &Background, r: Rect, k: f64) -> Option<Gradient> {
    let (w, h) = (r.w * f64::from(b.width), r.h);
    let (from, to, matrix, length);
    match &b.shape {
        GradientShape::Linear(angle) => {
            let a = f64::from(*angle).to_radians();
            let (s, c) = a.sin_cos();
            length = (w * s).abs() + (h * c).abs();
            let (x, y) = (r.x + w / 2., r.y + h / 2.);
            from = [x - s * length / 2., y + c * length / 2., -1.];
            to = [x + s * length / 2., y - c * length / 2., -1.];
            matrix = Matrix::ONE;
        }
        GradientShape::Radial(size, center) => {
            let at = |l: &super::style::Length, side: f64| f64::from(l.resolve((side / k) as f32)) * k;
            let (x, y) = (at(&center[0], w), at(&center[1], h));
            let (rx, ry) = match size {
                Some([a, b]) => (at(a, w), at(b, h)),
                None => (x.max(w - x) * std::f64::consts::SQRT_2, y.max(h - y) * std::f64::consts::SQRT_2),
            };
            from = [0., 0., 0.];
            to = [0., 0., 1.];
            length = rx;
            matrix = Matrix::new(rx, 0., 0., ry, r.x + x, r.y + y);
        }
    }
    if length <= 0. {
        return None;
    }
    let n = b.stops.len();
    let mut at: Vec<Option<f64>> = b
        .stops
        .iter()
        .map(|s| s.0.as_ref().map(|l| f64::from(l.resolve((length / k) as f32)) * k / length))
        .collect();
    at[0] = at[0].or(Some(0.));
    at[n - 1] = at[n - 1].or(Some(1.));
    let mut high = f64::NEG_INFINITY;
    for v in at.iter_mut().flatten() {
        high = high.max(*v);
        *v = high;
    }
    for i in 0..n {
        if at[i].is_none() {
            let j = (i..n).find(|&j| at[j].is_some()).unwrap();
            let (a, b) = (at[i - 1].unwrap(), at[j].unwrap());
            at[i] = Some(a + (b - a) / (j - i + 1) as f64);
        }
    }
    let mut stops: Vec<(f64, Color)> = at.iter().zip(&b.stops).map(|(p, s)| (p.unwrap(), s.1)).collect();
    if b.oklab {
        // Short sRGB steps along the curve.
        stops = stops
            .windows(2)
            .flat_map(|p| {
                let (p, q) = (p[0], p[1]);
                (0..16).map(move |i| {
                    let t = i as f32 / 16.;
                    (p.0 + (q.0 - p.0) * f64::from(t), p.1.mix_oklab(q.1, t))
                })
            })
            .chain(stops.last().copied())
            .collect();
    }
    if b.repeating {
        let period = stops[stops.len() - 1].0 - stops[0].0;
        if period <= 0. {
            return None;
        }
        let one = stops.clone();
        let mut shift = period;
        while stops.last().unwrap().0 < 1. && stops.len() < 4096 {
            stops.extend(one.iter().map(|s| (s.0 + shift, s.1)));
            shift += period;
        }
        cut(&mut stops);
    } else if stops[0].0 < 0. || stops[stops.len() - 1].0 > 1. {
        cut(&mut stops);
    }
    Some(Gradient { from, to, stops, premultiplied: true, matrix })
}
/// Interpolate at both ends where stops lie outside the gradient line.
fn cut(stops: &mut Vec<(f64, Color)>) {
    let sample = |s: &[(f64, Color)], t: f64| {
        for p in s.windows(2) {
            if t >= p[0].0 && t <= p[1].0 && p[1].0 > p[0].0 {
                return p[0].1.mix(p[1].1, ((t - p[0].0) / (p[1].0 - p[0].0)) as f32);
            }
        }
        if t < s[0].0 { s[0].1 } else { s[s.len() - 1].1 }
    };
    let (a, b) = (sample(stops, 0.), sample(stops, 1.));
    stops.retain(|s| s.0 > 0. && s.0 < 1.);
    stops.insert(0, (0., a));
    stops.push((1., b));
}

impl Painter {
    pub fn reset(&mut self) {
        self.ops.clear();
    }
    /// The bitmap shows this state of the page.
    pub fn current(&self, page: &Page) -> bool {
        !self.ops.is_empty() && self.generation == page.generation
    }
    /// Topmost element under a point in CSS pixels.
    pub fn hit(&self, page: &Page, x: f32, y: f32) -> Option<Id> {
        let at = [f64::from(x) * self.scale, f64::from(y) * self.scale];
        for &(index, clip) in self.order.iter().rev() {
            let Some(b) = page.tree.boxes.get(index) else { continue };
            if at[0] < f64::from(clip[0]) || at[1] < f64::from(clip[1]) || at[0] >= f64::from(clip[2]) || at[1] >= f64::from(clip[3]) {
                continue;
            }
            let Some(back) = page.places[index].matrix.inverse() else { continue };
            let (u, v) = back.apply(f64::from(x), f64::from(y));
            let (w, h) = b.size();
            let Some((id, _)) = b.source else { continue };
            if u < 0. || v < 0. || u >= f64::from(w) || v >= f64::from(h) {
                continue;
            }
            if !b.style.text.events || !b.style.text.visible {
                continue;
            }
            return Some(self.inline(page, index, u as f32, v as f32).unwrap_or(id));
        }
        None
    }
    /// The innermost inline element under a point of its container.
    fn inline(&self, page: &Page, index: usize, x: f32, y: f32) -> Option<Id> {
        let mut boxes = vec![index];
        boxes.extend(page.tree.boxes[index].children.iter().filter(|&&c| page.tree.boxes[c].source.is_none()));
        for i in boxes {
            let b = &page.tree.boxes[i];
            let Content::Inline(items) = &b.content else { continue };
            let [mut cx, mut cy, ..] = b.content_box();
            if i != index {
                cx += b.layout.location.x;
                cy += b.layout.location.y;
            }
            for line in &b.lines {
                if y < cy + line.top || y >= cy + line.top + line.height {
                    continue;
                }
                let inner = line.fragments.iter().rev().find_map(|f| match f.piece {
                    Piece::Span(item) if x >= cx + f.x && x < cx + f.x + f.width => match &items[item] {
                        Item::Open { node, .. } => Some(*node),
                        _ => None,
                    },
                    _ => None,
                });
                if inner.is_some() {
                    return inner;
                }
            }
        }
        None
    }
    /// Redraw what changed. Returns the touched device rectangle.
    pub fn paint(&mut self, page: &Page, scale: f64, pictures: &dyn Fn(Id) -> Option<(Image, u64)>, surface: &mut Surface) -> Option<[i32; 4]> {
        let full = [0, 0, surface.width as i32, surface.height as i32];
        let mut w = Writer { page, pictures, scale, ops: Vec::new(), glass: Vec::new(), clips: Vec::new(), fade: 1., spill: 0., limit: full, order: Vec::new() };
        if !page.tree.boxes.is_empty() {
            w.context(page.tree.root());
            // The top layer: modal dialogs in their own order.
            for i in (0..page.tree.boxes.len()).filter(|&i| w.modal(i)).collect::<Vec<_>>() {
                let id = page.tree.boxes[i].source.unwrap().0;
                if let Some(s) = page.styles.get(&(id, Pseudo::Backdrop)) {
                    let all = Rect { x: 0., y: 0., w: f64::from(full[2]), h: f64::from(full[3]) };
                    if s.backdrop_blur > 0. {
                        let sigma = s.backdrop_blur * scale as f32;
                        w.push(Matrix::ONE, Draw::Backdrop(all, Default::default(), sigma));
                        w.glass.push(Glass { rect: [0., 0., all.w as f32, all.h as f32], radius: 0., sigma, opacity: 1., shade: None });
                    }
                    w.push(Matrix::ONE, Draw::Fill(all, Default::default(), s.background));
                }
                w.context(i);
            }
        }
        self.glass = w.glass;
        self.order = w.order;
        self.scale = scale;
        self.generation = page.generation;
        let next = w.ops;
        let fresh = self.ops.is_empty();
        let mut dirty = if fresh { vec![full] } else { difference(&self.ops, &next) };
        self.ops = next;
        // A blur spreads changes below it over its whole area.
        for d in &mut dirty {
            for op in &self.ops {
                if matches!(op.draw, Draw::Backdrop(..)) && !empty(overlap(*d, op.bounds)) {
                    *d = hull4(*d, op.bounds);
                }
            }
            *d = overlap(*d, full);
        }
        dirty.retain(|d| !empty(*d));
        let dirty = joined(dirty);
        for d in &dirty {
            self.redraw(*d, surface);
        }
        dirty.into_iter().reduce(hull4)
    }
    fn redraw(&mut self, dirty: [i32; 4], surface: &mut Surface) {
        surface.save();
        let area = Rect { x: f64::from(dirty[0]), y: f64::from(dirty[1]), w: f64::from(dirty[2] - dirty[0]), h: f64::from(dirty[3] - dirty[1]) };
        surface.clip_rect(area);
        surface.clear(area);
        let mut hidden = 0;
        for i in 0..self.ops.len() {
            let op = &self.ops[i];
            let nests = matches!(op.draw, Draw::Clip(..) | Draw::Polygon(_) | Draw::Fade(_) | Draw::Cast(_));
            if hidden > 0 {
                hidden += i32::from(nests) - i32::from(matches!(op.draw, Draw::Pop));
                continue;
            }
            if empty(overlap(op.bounds, dirty)) && !matches!(op.draw, Draw::Pop) {
                hidden = i32::from(nests);
                continue;
            }
            let op = Op { key: 0, bounds: op.bounds, matrix: op.matrix, draw: op.draw.clone() };
            self.draw(&op, surface);
        }
        surface.restore();
    }

    fn draw(&mut self, op: &Op, s: &mut Surface) {
        let m = op.matrix;
        let outline = |r: &Rect, q: &Radii| {
            let mut p = Path::default();
            if q.as_flattened().iter().all(|&v| v == 0.) {
                p.rect(Matrix::ONE, *r);
            } else {
                p.round_rect(Matrix::ONE, *r, *q);
            }
            p
        };
        match &op.draw {
            Draw::Clip(r, q) => {
                s.save();
                s.set_matrix(m);
                s.clip(&outline(r, q), false);
            }
            Draw::Polygon(points) => {
                s.save();
                s.set_matrix(m);
                let mut p = Path::default();
                for &(x, y) in points {
                    p.line_to(Matrix::ONE, x, y);
                }
                p.close();
                s.clip(&p, false);
            }
            Draw::Fade(a) => {
                s.save();
                s.begin_layer(f64::from(*a));
            }
            Draw::Cast(sh) => {
                s.save();
                s.shadow(f64::from(sh.x), f64::from(sh.y), f64::from(sh.blur) * 2., sh.color);
                s.begin_layer(1.);
            }
            Draw::Pop => s.restore_layer(),
            Draw::Fill(r, q, c) => {
                s.set_matrix(m);
                s.fill(&outline(r, q), &Paint::Solid(*c), false);
            }
            Draw::Gradient(r, q, g) => {
                s.set_matrix(m);
                s.fill(&outline(r, q), &Paint::Gradient(g.clone()), false);
            }
            Draw::Ring(r, q, r2, q2, c) => {
                s.set_matrix(m);
                let mut p = outline(r, q);
                if r2.w > 0. && r2.h > 0. {
                    p.add(&outline(r2, q2), Matrix::ONE);
                }
                s.fill(&p, &Paint::Solid(*c), true);
            }
            Draw::Shadow(r, q, sh) => {
                s.save();
                s.set_matrix(m);
                // Shadows are not drawn below their own box.
                let mut p = Path::default();
                let far = f64::from(sh.blur + sh.spread.abs() + sh.x.abs() + sh.y.abs()) * 2. + 8.;
                p.rect(Matrix::ONE, inside(*r, [-far; 4]));
                p.add(&outline(r, q), Matrix::ONE);
                s.clip(&p, true);
                let g = f64::from(sh.spread);
                let mut b = inside(*r, [-g; 4]);
                let q = q.map(|v| v.map(|v| if v > 0. { (v + g).max(0.) } else { 0. }));
                b.x += f64::from(sh.x);
                b.y += f64::from(sh.y);
                if sh.blur == 0. {
                    s.fill(&outline(&b, &q), &Paint::Solid(sh.color), false);
                } else {
                    self.soft(s, b, q, f64::from(sh.blur) / 2., sh.color, false);
                }
                s.restore();
            }
            Draw::Inset(r, q, sh) => {
                s.save();
                s.set_matrix(m);
                s.clip(&outline(r, q), false);
                let g = f64::from(sh.spread);
                let mut hole = inside(*r, [g; 4]);
                hole.x += f64::from(sh.x);
                hole.y += f64::from(sh.y);
                let q = shrunk(*q, [g; 4]);
                if sh.blur == 0. {
                    let mut p = Path::default();
                    p.rect(Matrix::ONE, inside(*r, [-100.; 4]));
                    p.add(&outline(&hole, &q), Matrix::ONE);
                    s.fill(&p, &Paint::Solid(sh.color), true);
                } else {
                    self.soft(s, hole, q, f64::from(sh.blur) / 2., sh.color, true);
                }
                s.restore();
            }
            Draw::Text { shape, range, x, y, spacing, color, shadows } => {
                s.set_matrix(m);
                let k = m.det().abs().sqrt() as f32;
                let paint = |s: &mut Surface| {
                    for run in &shape.runs {
                        let a = run.source.partition_point(|&i| i < range.0);
                        let b = run.source.partition_point(|&i| i < range.1);
                        s.glyphs(run, a..b, x - f64::from(shape.pen[range.0]), *y, |i| spacing * (i - range.0) as f64, *color);
                    }
                };
                // Draw each shadow alone, by moving the text out of sight.
                for sh in shadows.iter().rev() {
                    let away = f64::from(s.width as u32) * 4.;
                    s.save();
                    s.shadow(f64::from(sh.x * k) + away, f64::from(sh.y * k), f64::from(sh.blur * k), sh.color);
                    s.set_matrix(Matrix::translate(-away, 0.).then(m));
                    paint(s);
                    s.restore();
                }
                paint(s);
            }
            Draw::Vector(v, shapes) => {
                s.set_matrix(m.then(*v));
                for shape in shapes.iter() {
                    if let Some(c) = shape.fill {
                        s.fill(&shape.path, &Paint::Solid(c), false);
                    }
                    if let Some((c, width, cap, join, dash, phase)) = &shape.stroke {
                        // A dash of length zero still shows its round caps.
                        let stroke = Stroke { width: *width, cap: *cap, join: *join, miter: 4., dash: dash.clone(), phase: *phase };
                        s.stroke(&shape.path, &Paint::Solid(*c), &stroke);
                    }
                }
            }
            Draw::Image { image, to, brightness, .. } => {
                s.save();
                s.set_matrix(m);
                if *brightness != 1. {
                    let (w, h) = (to.w.round().max(1.) as usize, to.h.round().max(1.) as usize);
                    let mut t = Surface::new(w, h);
                    t.image_in(image, Rect { x: 0., y: 0., w: w as f64, h: h as f64 }, 3);
                    for p in t.pixels_mut().chunks_exact_mut(4) {
                        for i in 0..3 {
                            p[i] = (f32::from(p[i]) * brightness).round().min(f32::from(p[3])) as u8;
                        }
                    }
                    s.image_in(&t.image(), *to, 3);
                } else {
                    s.image_in(image, *to, 3);
                }
                s.restore();
            }
            Draw::Backdrop(r, q, sigma) => {
                let b = overlap(op.bounds, [0, 0, s.width as i32, s.height as i32]);
                if empty(b) {
                    return;
                }
                let (w, h) = ((b[2] - b[0]) as usize, (b[3] - b[1]) as usize);
                let width = s.width;
                let px = s.pixels();
                let at = |x: usize, y: usize| {
                    let i = ((b[1] as usize + y) * width + b[0] as usize + x) * 4;
                    &px[i..i + 4]
                };
                let first = at(0, 0);
                let row = |y: usize| &px[((b[1] as usize + y) * width + b[0] as usize) * 4..][..w * 4];
                if (0..h).all(|y| row(y).chunks_exact(4).all(|p| p == first)) {
                    return;
                }
                // A wide blur leaves nothing that a smaller picture would lose.
                let f = ((*sigma / 3.) as usize).clamp(1, 8);
                let (sw, sh) = (w.div_ceil(f), h.div_ceil(f));
                let mut tile = vec![0u8; sw * sh * 4];
                for y in 0..sh {
                    let rows = y * f..((y + 1) * f).min(h);
                    let mut sums = vec![[0u32; 4]; sw];
                    for j in rows.clone() {
                        for (x, cells) in row(j).chunks(f * 4).enumerate() {
                            for p in cells.chunks_exact(4) {
                                for k in 0..4 {
                                    sums[x][k] += u32::from(p[k]);
                                }
                            }
                        }
                    }
                    for (x, sum) in sums.iter().enumerate() {
                        let n = (rows.len() * (((x + 1) * f).min(w) - x * f)) as u32;
                        for k in 0..4 {
                            tile[(y * sw + x) * 4 + k] = ((sum[k] + n / 2) / n) as u8;
                        }
                    }
                }
                blur(&mut tile, sw, sh, *sigma / f as f32);
                let mut t = Surface::new(sw, sh);
                t.pixels_mut().copy_from_slice(&tile);
                s.save();
                s.set_matrix(m);
                s.clip(&outline(r, q), false);
                s.set_matrix(Matrix::ONE);
                let area = Rect { x: f64::from(b[0]), y: f64::from(b[1]), w: (sw * f) as f64, h: (sh * f) as f64 };
                s.blend("copy");
                s.image_in(&t.image(), area, if f > 1 { 2 } else { 0 });
                s.restore();
            }
        }
    }

    /// A rounded rectangle blurred by a Gaussian.
    fn soft(&mut self, s: &mut Surface, r: Rect, q: Radii, sigma: f64, c: Color, inverse: bool) {
        let pad = (sigma * 3.).ceil() as i32 + 1;
        let (x, y) = (r.x.floor(), r.y.floor());
        let key = [r.x - x, r.y - y, r.w, r.h, q[0][0], q[2][0], q[1][0], sigma].map(|v| (v * 64.).round() as i32);
        if self.masks.len() > 256 {
            self.masks.clear();
        }
        let mask = self
            .masks
            .entry(key)
            .or_insert_with(|| {
                let (w, h) = (r.w.ceil().max(0.) as usize + 2 * pad as usize + 1, r.h.ceil().max(0.) as usize + 2 * pad as usize + 1);
                let mut t = Surface::new(w, h);
                let mut p = Path::default();
                let at = Rect { x: r.x - x + f64::from(pad), y: r.y - y + f64::from(pad), ..r };
                p.round_rect(Matrix::ONE, at, q);
                t.fill(&p, &Paint::Solid(Color::BLACK), false);
                let alpha: Vec<f32> = t.pixels().chunks_exact(4).map(|p| f32::from(p[3])).collect();
                Rc::new((gaussian(&alpha, w, h, sigma as f32), w, h, pad))
            })
            .clone();
        let (px, py) = (x as i32 - mask.3, y as i32 - mask.3);
        if inverse {
            let flipped: Vec<u8> = mask.0.iter().map(|v| 255 - v).collect();
            s.mask(px, py, mask.1, mask.2, &flipped, c);
        } else {
            s.mask(px, py, mask.1, mask.2, &mask.0, c);
        }
    }
}

/// Wide kernels are three running averages, whose cost does not depend on
/// the width. They stay within one step of 255 of the exact result.
fn gaussian(src: &[f32], w: usize, h: usize, sigma: f32) -> Vec<u8> {
    if sigma >= 4. {
        let mut v = src.to_vec();
        // Two sizes whose combined variance is the wanted one.
        let ideal = (4. * sigma * sigma + 1.).sqrt();
        let low = ((ideal as usize - 1) | 1).max(1);
        let m = ((12. * sigma * sigma - (3 * low * low + 12 * low + 9) as f32) / -((4 * low + 4) as f32)).round().clamp(0., 3.) as usize;
        for i in 0..3 {
            let r = (if i < m { low } else { low + 2 }) / 2;
            average(&mut v, w, h, r);
        }
        return v.iter().map(|v| v.round().clamp(0., 255.) as u8).collect();
    }
    let n = (sigma * 3.).ceil() as usize;
    let kernel: Vec<f32> = (0..=n).map(|i| (-0.5 * (i as f32 / sigma).powi(2)).exp()).collect();
    let total = kernel[0] + 2. * kernel[1..].iter().sum::<f32>();
    let mut mid = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut v = src[y * w + x] * kernel[0];
            for (i, k) in kernel.iter().enumerate().skip(1) {
                if x >= i {
                    v += src[y * w + x - i] * k;
                }
                if x + i < w {
                    v += src[y * w + x + i] * k;
                }
            }
            mid[y * w + x] = v / total;
        }
    }
    let mut out = vec![0u8; w * h];
    let mut sum = vec![0f32; w];
    for y in 0..h {
        for (s, v) in sum.iter_mut().zip(&mid[y * w..]) {
            *s = v * kernel[0];
        }
        for (i, k) in kernel.iter().enumerate().skip(1) {
            for row in [y.checked_sub(i), Some(y + i).filter(|&r| r < h)].into_iter().flatten() {
                for (s, v) in sum.iter_mut().zip(&mid[row * w..]) {
                    *s += v * k;
                }
            }
        }
        for (o, s) in out[y * w..].iter_mut().zip(&sum) {
            *o = (s / total).round() as u8;
        }
    }
    out
}

/// Mean over 2r + 1 samples in both directions. Outside is empty.
fn average(v: &mut Vec<f32>, w: usize, h: usize, r: usize) {
    let k = 1. / (2 * r + 1) as f32;
    let mut out = vec![0f32; w * h];
    for y in 0..h {
        let row = &v[y * w..(y + 1) * w];
        let mut sum: f64 = row[..r.min(w)].iter().map(|&v| f64::from(v)).sum();
        for x in 0..w {
            if x + r < w {
                sum += f64::from(row[x + r]);
            }
            if x > r {
                sum -= f64::from(row[x - r - 1]);
            }
            out[y * w + x] = sum as f32 * k;
        }
    }
    let mut sum = vec![0f64; w];
    for row in out.chunks_exact(w).take(r) {
        sum.iter_mut().zip(row).for_each(|(s, v)| *s += f64::from(*v));
    }
    for y in 0..h {
        if y + r < h {
            sum.iter_mut().zip(&out[(y + r) * w..]).for_each(|(s, v)| *s += f64::from(*v));
        }
        if y > r {
            sum.iter_mut().zip(&out[(y - r - 1) * w..]).for_each(|(s, v)| *s -= f64::from(*v));
        }
        v[y * w..(y + 1) * w].iter_mut().zip(&sum).for_each(|(o, s)| *o = *s as f32 * k);
    }
}

/// Three box blurs of premultiplied pixels, with mirrored edges.
pub fn blur(px: &mut [u8], w: usize, h: usize, sigma: f32) {
    let ideal = ((12. * sigma * sigma / 3.) + 1.).sqrt();
    let r = ((ideal - 1.) / 2.).round().max(0.) as usize;
    if r == 0 {
        return;
    }
    let mut line = Vec::new();
    let mut pass = |px: &mut [u8], n: usize, start: usize, step: usize| {
        let mirror = |i: isize| {
            let n = n as isize;
            let m = i.rem_euclid(2 * n);
            (if m >= n { 2 * n - 1 - m } else { m }) as usize
        };
        let div = (2 * r + 1) as u32;
        line.clear();
        line.extend((0..n).map(|i| <[u8; 4]>::try_from(&px[start + i * step..start + i * step + 4]).unwrap()));
        let mut sum = [0u32; 4];
        for i in -(r as isize)..=r as isize {
            for k in 0..4 {
                sum[k] += u32::from(line[mirror(i)][k]);
            }
        }
        for i in 0..n {
            for k in 0..4 {
                px[start + i * step + k] = ((sum[k] + div / 2) / div) as u8;
            }
            let (a, b) = (line[mirror(i as isize - r as isize)], line[mirror((i + r + 1) as isize)]);
            for k in 0..4 {
                sum[k] = sum[k] + u32::from(b[k]) - u32::from(a[k]);
            }
        }
    };
    for _ in 0..3 {
        for y in 0..h {
            pass(px, w, y * w * 4, 4);
        }
        for x in 0..w {
            pass(px, h, x * 4, w * 4);
        }
    }
}

fn hull4(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}
/// Merge rectangles while that costs little more than drawing them apart.
fn joined(mut list: Vec<[i32; 4]>) -> Vec<[i32; 4]> {
    let area = |r: [i32; 4]| i64::from(r[2] - r[0]) * i64::from(r[3] - r[1]);
    let mut i = 0;
    while i < list.len() {
        let close = (i + 1..list.len()).find(|&j| {
            let (a, b) = (list[i], list[j]);
            area(hull4(a, b)) <= (area(a) + area(b)) * 5 / 4 + 4096
        });
        match close {
            Some(j) => {
                let other = list.swap_remove(j);
                list[i] = hull4(list[i], other);
                // The larger one may now reach an earlier rectangle.
                i = 0;
            }
            None => i += 1,
        }
    }
    list
}
/// Bounds of everything which appears in only one of two lists.
fn difference(a: &[Op], b: &[Op]) -> Vec<[i32; 4]> {
    let head = a.iter().zip(b).take_while(|(x, y)| x.key == y.key).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|(x, y)| x.key == y.key).count();
    let (a, b) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    let mut count: HashMap<u64, i32> = HashMap::new();
    for op in a {
        *count.entry(op.key).or_default() += 1;
    }
    for op in b {
        *count.entry(op.key).or_default() -= 1;
    }
    let list = a.iter().chain(b).filter(|op| count[&op.key] != 0 && !empty(op.bounds));
    joined(list.map(|op| op.bounds).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distant_changes_are_drawn_apart() {
        let (left, right) = ([0, 900, 200, 1000], [2600, 900, 2800, 1000]);
        assert_eq!(joined(vec![left, right, [10, 910, 60, 950]]), [left, right]);
        assert_eq!(joined(vec![[0, 0, 100, 100], [90, 0, 200, 100]]), [[0, 0, 200, 100]]);
    }

    #[test]
    fn fast_shadows_match_the_exact_kernel() {
        let (w, h) = (90, 70);
        let src: Vec<f32> = (0..w * h)
            .map(|i| if (30..60).contains(&(i % w)) && (25..45).contains(&(i / w)) { 255. } else { 0. })
            .collect();
        for sigma in [4f32, 6.5, 9.] {
            let fast = gaussian(&src, w, h, sigma);
            for (x, y) in [(45, 35), (30, 35), (45, 20), (24, 24), (60, 46)] {
                let mut exact = (0., 0.);
                for j in 0..h {
                    for i in 0..w {
                        let d = ((i as f32 - x as f32).powi(2) + (j as f32 - y as f32).powi(2)) / (2. * sigma * sigma);
                        exact.0 += src[j * w + i] * (-d).exp();
                        exact.1 += (-d).exp();
                    }
                }
                let exact = exact.0 / (2. * std::f32::consts::PI * sigma * sigma);
                let got = f32::from(fast[y * w + x]);
                assert!((got - exact).abs() < 4., "{sigma} {x},{y}: {got} for {exact}");
            }
        }
    }
}
