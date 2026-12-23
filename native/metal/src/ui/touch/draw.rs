//! Drawing operations of the touch controls. A frame is a flat list, and
//! only the part of the bitmap where two lists differ is drawn again.
use super::icons;
use crate::canvas::{
    color::Color,
    ffi::{Matrix, Rect},
    font::{self, Shape, Spec},
    surface::{Paint, Path, Stroke, Surface},
    svg,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

pub const fn rgb(v: u32) -> Color {
    rgba(v << 8 | 0xff)
}
/// 0xrrggbbaa
pub const fn rgba(v: u32) -> Color {
    let [r, g, b, a] = v.to_be_bytes();
    Color([r as f32 / 255., g as f32 / 255., b as f32 / 255., a as f32 / 255.])
}
pub const INK: Color = rgb(0x050a11);
const SOFT_INK: Color = rgba(0x050a11b0);

/// A type size. `line` is the height of a line, or that of the fonts.
#[derive(Clone, Copy, Debug)]
pub struct Type {
    pub size: f32,
    pub weight: f32,
    pub spacing: f32,
    pub line: Option<f32>,
    /// Digits of one width.
    pub tabular: bool,
    /// The narrow numerals of the speedometer.
    pub narrow: bool,
}
impl Type {
    /// Letters are spaced by 0.005 of the 16 px of the page.
    pub const fn new(size: f32, weight: f32) -> Self {
        Self { size, weight, spacing: 0.08, line: None, tabular: false, narrow: false }
    }
    pub const fn tabular(self) -> Self {
        Self { tabular: true, ..self }
    }
    pub const fn line(self, line: f32) -> Self {
        Self { line: Some(line), ..self }
    }
    pub const fn spacing(self, spacing: f32) -> Self {
        Self { spacing, ..self }
    }
    fn spec(self) -> Spec {
        thread_local! {
            static FAMILIES: [std::sync::Arc<[String]>; 2] = [
                ["Inter Variable", "Apple SD Gothic Neo", "sans-serif"].map(String::from).to_vec().into(),
                ["Barlow Condensed"].map(String::from).to_vec().into(),
            ];
        }
        let families = FAMILIES.with(|f| f[usize::from(self.narrow)].clone());
        Spec::new(families, self.weight, false, self.size, self.tabular).spaced(f64::from(self.spacing))
    }
}

/// One measured line.
#[derive(Clone, Debug)]
pub struct Label {
    pub text: String,
    shape: Rc<Shape>,
    spacing: f32,
    /// Rounded up to 1/64 px, the unit of the layout.
    pub width: f32,
    pub ascent: f32,
    pub height: f32,
    /// Ascent and height of the first font alone.
    #[cfg(test)]
    pub face: (f32, f32),
}
impl PartialEq for Label {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.shape, &other.shape) && self.spacing == other.spacing
    }
}
pub fn up(v: f32) -> f32 {
    (v * 64. - 0.01).ceil() / 64.
}
pub fn label(text: &str, t: Type) -> Label {
    let spec = t.spec();
    let shape = font::shape(&spec, text);
    let first = font::primary(&spec);
    let (ascent, height) = match t.line {
        Some(line) => {
            let line = (line * 64. + 0.01).floor() / 64.;
            (first.ascent + ((line - first.ascent - first.descent) / 2.).floor(), line)
        }
        None => {
            let spaced = |f: &font::Font| {
                let half = (f.gap.round() / 2.).floor();
                (f.ascent + half, f.descent + f.gap.round() - half)
            };
            let start = spaced(&first);
            let (a, d) = shape.runs.iter().map(|r| spaced(&r.font)).fold(start, |m, f| (m.0.max(f.0), m.1.max(f.1)));
            (a, a + d)
        }
    };
    Label {
        text: text.to_owned(),
        width: up(shape.width() + t.spacing * (shape.pen.len() - 1) as f32),
        spacing: t.spacing,
        shape,
        ascent,
        height,
        #[cfg(test)]
        face: (first.ascent, first.ascent + first.descent),
    }
}
/// Lines no wider than `limit`. Words stay whole unless `anywhere`.
pub fn wrapped(text: &str, t: Type, limit: f32, anywhere: bool) -> Vec<Label> {
    let all = label(text, t);
    if all.width <= limit {
        return vec![all];
    }
    let mut lines = Vec::new();
    let mut line = String::new();
    let fits = |s: &str| label(s.trim_end(), t).width <= limit;
    for word in text.split_inclusive(' ') {
        if fits(&(line.clone() + word)) {
            line += word;
            continue;
        }
        if !line.is_empty() && !anywhere {
            lines.push(std::mem::take(&mut line));
        }
        if fits(word) && !anywhere {
            line = word.to_owned();
            continue;
        }
        if !anywhere {
            line += word;
            continue;
        }
        for c in word.chars() {
            let longer = format!("{line}{c}");
            if !line.is_empty() && !fits(&longer) {
                lines.push(std::mem::take(&mut line));
            }
            line.push(c);
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines.iter().map(|l| label(l.trim_end(), t)).collect()
}

/// Left, top, width and height in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Area {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn grow(self, x: f32, y: f32) -> Self {
        Self::new(self.x - x, self.y - y, self.w + 2. * x, self.h + 2. * y)
    }
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
    pub fn meets(self, other: Self) -> bool {
        self.x < other.right() && other.x < self.right() && self.y < other.bottom() && other.y < self.bottom()
    }
    /// A box of this size in the middle.
    pub fn middle(self, w: f32, h: f32) -> Self {
        Self::new(self.x + (self.w - w) / 2., self.y + (self.h - h) / 2., w, h)
    }
}

/// Outline which keeps a drawing readable over a bright scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    None,
    Icon,
    Bar,
    Ticks,
}
impl Edge {
    /// Standard deviation and colour, innermost first.
    fn casts(self) -> &'static [(f32, Color)] {
        match self {
            Self::None => &[],
            Self::Icon => &[(1.5, INK), (2., SOFT_INK)],
            Self::Bar => &[(1., INK)],
            Self::Ticks => &[(1., INK), (1., INK)],
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    Fill(Area, f32, Color),
    /// A border inside the box.
    Ring(Area, f32, f32, Color),
    /// Offset down, blur and spread of a shadow around, not below, a box.
    Shadow(Area, f32, [f32; 3], Color),
    /// Boxes which share one edge shadow.
    Bars(Vec<(Area, Color)>, Edge),
    /// Pen at the left end of the base line.
    Text { label: Label, x: f32, y: f32, color: Color, ink: bool },
    Icon { name: &'static str, area: Area, color: Color, edge: Edge },
    Clip(Area, f32),
    /// Composite what follows as one, this opaque.
    Fade(f32),
    /// Scale what follows about a point.
    Zoom(f32, f32, f32),
    Pop,
}
impl Draw {
    /// The line box of a text.
    pub fn line(&self) -> Option<Area> {
        match self {
            Self::Text { label: l, x, y, .. } => Some(Area::new(*x, y - l.ascent, l.width, l.height)),
            _ => None,
        }
    }
}
impl Draw {
    fn nests(&self) -> bool {
        matches!(self, Self::Clip(..) | Self::Fade(_) | Self::Zoom(..))
    }
    /// Everything it can touch, in points.
    fn reach(&self) -> Option<Area> {
        Some(match self {
            Self::Fill(a, ..) | Self::Ring(a, ..) | Self::Clip(a, _) => a.grow(1., 1.),
            Self::Shadow(a, _, [y, blur, spread], _) => a.grow(blur * 1.5 + spread + 1., blur * 1.5 + spread + y + 1.),
            Self::Bars(list, _) => {
                let one = list.iter().map(|b| b.0).reduce(join).unwrap_or_default();
                one.grow(8., 8.)
            }
            Self::Text { label, x, y, .. } => {
                Area::new(*x, y - label.height, label.width, label.height * 1.5).grow(10., 10.)
            }
            Self::Icon { area, .. } => area.grow(12., 12.),
            Self::Fade(_) | Self::Zoom(..) | Self::Pop => return None,
        })
    }
}
fn join(a: Area, b: Area) -> Area {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Area::new(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y)
}

fn pixels(a: Area, k: f32, full: [i32; 4]) -> [i32; 4] {
    [
        ((a.x * k).floor() as i32).max(0),
        ((a.y * k).floor() as i32).max(0),
        ((a.right() * k).ceil() as i32).min(full[2]),
        ((a.bottom() * k).ceil() as i32).min(full[3]),
    ]
}
fn meets(a: [i32; 4], b: [i32; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}
/// The group which an operation opens or closes.
fn group(list: &[Draw], i: usize) -> std::ops::Range<usize> {
    let mut depth = 0;
    if matches!(list[i], Draw::Pop) {
        for k in (0..=i).rev() {
            depth += i32::from(matches!(list[k], Draw::Pop)) - i32::from(list[k].nests());
            if depth == 0 {
                return k..i + 1;
            }
        }
        return 0..i + 1;
    }
    for (k, d) in list.iter().enumerate().skip(i) {
        depth += i32::from(d.nests()) - i32::from(matches!(d, Draw::Pop));
        if depth == 0 {
            return i..k + 1;
        }
    }
    i..list.len()
}

fn outline(r: Rect, radius: f64) -> Path {
    let mut p = Path::default();
    if radius <= 0. {
        p.rect(Matrix::ONE, r);
    } else {
        let q = radius.min(r.w / 2.).min(r.h / 2.);
        p.round_rect(Matrix::ONE, r, [[q, q]; 4]);
    }
    p
}
fn inside(r: Rect, by: f64) -> Rect {
    Rect { x: r.x + by, y: r.y + by, w: (r.w - 2. * by).max(0.), h: (r.h - 2. * by).max(0.) }
}

/// The bitmap side: remembers the last list.
#[derive(Default)]
pub struct Painter {
    last: Vec<Draw>,
    scale: f64,
    /// Steps per point to which edges are rounded.
    grid: f64,
    /// Where the clips and groups which are open now began.
    open: Vec<Matrix>,
    matrix: Option<Matrix>,
}
impl Painter {
    /// Paint everything next time.
    pub fn reset(&mut self) {
        self.scale = 0.;
    }
    /// Bring the bitmap up to date. Returns the changed parts in pixels:
    /// left, top, right, bottom.
    pub fn paint(&mut self, next: &[Draw], (scale, grid): (f32, f32), s: &mut Surface) -> Vec<[i32; 4]> {
        let full = [0, 0, s.width as i32, s.height as i32];
        let fresh = self.scale != f64::from(scale);
        (self.scale, self.grid) = (f64::from(scale), f64::from(grid));
        let dirty = if fresh { vec![full] } else { self.changes(next, full) };
        if dirty.is_empty() {
            return dirty;
        }
        self.last = next.to_vec();
        for d in &dirty {
            let area = Rect {
                x: f64::from(d[0]),
                y: f64::from(d[1]),
                w: f64::from(d[2] - d[0]),
                h: f64::from(d[3] - d[1]),
            };
            s.save();
            s.clip_rect(area);
            s.clear(area);
            self.matrix = None;
            self.open.clear();
            for op in next {
                // A press shrinks by less than the margins of a reach.
                if op.reach().is_none_or(|r| meets(pixels(r, scale, full), *d)) || op.nests() {
                    self.draw(op, s);
                }
            }
            s.restore();
        }
        dirty
    }
    fn changes(&self, next: &[Draw], full: [i32; 4]) -> Vec<[i32; 4]> {
        let last = &self.last;
        let mut spans = Vec::new();
        if last.len() == next.len() {
            spans.extend((0..next.len()).filter(|&i| last[i] != next[i]).map(|i| (i..i + 1, i..i + 1)));
        } else {
            let same = last.iter().zip(next).take_while(|(a, b)| a == b).count();
            let left = last.len().min(next.len()) - same;
            let tail = last.iter().rev().zip(next.iter().rev()).take(left).take_while(|(a, b)| a == b).count();
            spans.push((same..last.len() - tail, same..next.len() - tail));
        }
        let mut dirty: Vec<[i32; 4]> = Vec::new();
        for (old, new) in spans {
            for (list, span) in [(last.as_slice(), old), (next, new)] {
                for i in span {
                    // A group shows its content as one, so all of it changes.
                    let part = if list[i].reach().is_none() || list[i].nests() { group(list, i) } else { i..i + 1 };
                    let areas = list[part].iter().filter_map(Draw::reach);
                    dirty.extend(areas.map(|a| pixels(a, self.scale as f32, full)));
                }
            }
        }
        dirty.retain(|d| d[0] < d[2] && d[1] < d[3]);
        // Neighbours are painted together.
        let mut i = 0;
        while i < dirty.len() {
            match (i + 1..dirty.len()).find(|&k| meets(dirty[i], dirty[k])) {
                Some(k) => {
                    let other = dirty.swap_remove(k);
                    let d = &mut dirty[i];
                    *d = [d[0].min(other[0]), d[1].min(other[1]), d[2].max(other[2]), d[3].max(other[3])];
                    i = 0;
                }
                None => i += 1,
            }
        }
        dirty
    }

    /// Edges on whole pixels.
    fn snap(&self, a: Area) -> Rect {
        let e = |v: f32| (f64::from(v) * self.grid + 0.5).floor() * self.scale / self.grid;
        let (x, y) = (e(a.x), e(a.y));
        Rect { x, y, w: e(a.right()) - x, h: e(a.bottom()) - y }
    }
    fn base(&self) -> Matrix {
        self.matrix.unwrap_or(Matrix::ONE)
    }
    fn draw(&mut self, d: &Draw, s: &mut Surface) {
        let k = self.scale;
        let wide = |v: f32| f64::from(v) * k;
        let base = self.base();
        match d {
            Draw::Fill(a, radius, color) => {
                s.set_matrix(base);
                s.fill(&outline(self.snap(*a), wide(*radius)), &Paint::Solid(*color), false);
            }
            Draw::Ring(a, radius, width, color) => {
                s.set_matrix(base);
                let (r, w) = (self.snap(*a), wide(*width).round());
                let radius = wide(*radius).min(r.w / 2.).min(r.h / 2.);
                let mut p = outline(r, radius);
                p.add(&outline(inside(r, w), (radius - w).max(0.)), Matrix::ONE);
                s.fill(&p, &Paint::Solid(*color), true);
            }
            Draw::Shadow(a, radius, [y, blur, spread], color) => {
                s.save();
                s.set_matrix(base);
                let r = self.snap(*a);
                let mut p = Path::default();
                p.rect(Matrix::ONE, inside(r, -wide(blur * 2. + spread + y + 8.)));
                p.add(&outline(r, wide(*radius)), Matrix::ONE);
                s.clip(&p, true);
                let around = inside(r, -wide(*spread));
                let radius = if *radius > 0. { wide(radius + spread) } else { 0. };
                if *blur == 0. {
                    s.fill(&outline(Rect { y: around.y + wide(*y), ..around }, radius), &Paint::Solid(*color), false);
                } else {
                    // Only the shadow is wanted: its caster stays outside.
                    let away = s.width as f64 * 4.;
                    s.shadow(away, wide(*y), wide(*blur), *color);
                    s.set_matrix(Matrix::translate(-away, 0.).then(base));
                    s.fill(&outline(around, radius), &Paint::Solid(Color::BLACK), false);
                }
                s.restore();
            }
            Draw::Bars(list, edge) => {
                let casts = self.cast(*edge, s);
                s.set_matrix(base);
                for (a, color) in list {
                    // Not snapped: the lines lie at fractions of a pixel.
                    let r = Rect { x: wide(a.x), y: wide(a.y), w: wide(a.w), h: wide(a.h) };
                    s.fill(&outline(r, 0.), &Paint::Solid(*color), false);
                }
                (0..casts).for_each(|_| s.restore_layer());
            }
            Draw::Text { label, x, y, color, ink } => {
                let m = base.then(Matrix::scale(k, k));
                let y = (f64::from(*y) * self.grid + 0.5).floor() / self.grid;
                let paint = |s: &mut Surface| {
                    s.text(&label.shape, f64::from(*x), y, f64::from(label.spacing), &Paint::Solid(*color));
                };
                if *ink {
                    let away = s.width as f64 * 4.;
                    for (y, blur, color) in [(1., 5., SOFT_INK), (0., 3., INK), (0., 2., INK)] {
                        s.save();
                        s.shadow(away, y * k, blur * k, color);
                        s.set_matrix(Matrix::translate(-away, 0.).then(m));
                        paint(s);
                        s.restore();
                    }
                }
                s.set_matrix(m);
                paint(s);
            }
            Draw::Icon { name, area, color, edge } => {
                let casts = self.cast(*edge, s);
                let r = self.snap(*area);
                let z = r.w.min(r.h) / 24.;
                s.set_matrix(base.then(Matrix::new(z, 0., 0., z, r.x + (r.w - 24. * z) / 2., r.y + (r.h - 24. * z) / 2.)));
                let pen = Stroke { width: 1.85, cap: 1, join: 1, miter: 4., ..Default::default() };
                for path in drawing(name).iter() {
                    s.stroke(path, &Paint::Solid(*color), &pen);
                }
                (0..casts).for_each(|_| s.restore_layer());
            }
            Draw::Clip(a, radius) => {
                self.open.push(base);
                s.save();
                s.set_matrix(base);
                s.clip(&outline(self.snap(*a), wide(*radius)), false);
            }
            Draw::Fade(alpha) => {
                self.open.push(base);
                s.save();
                s.begin_layer(f64::from(*alpha));
            }
            Draw::Zoom(x, y, z) => {
                self.open.push(base);
                s.save();
                let (x, y, z) = (wide(*x), wide(*y), f64::from(*z));
                self.matrix = Some(base.then(Matrix::new(z, 0., 0., z, x * (1. - z), y * (1. - z))));
            }
            Draw::Pop => {
                self.matrix = self.open.pop();
                s.restore_layer();
            }
        }
    }
    /// Filters apply from the first to the last, so the last is outermost.
    fn cast(&self, edge: Edge, s: &mut Surface) -> usize {
        for (sigma, color) in edge.casts().iter().rev() {
            s.save();
            s.shadow(0., 0., f64::from(*sigma) * self.scale * 2., *color);
            s.begin_layer(1.);
        }
        edge.casts().len()
    }
}

fn drawing(name: &'static str) -> Rc<Vec<Path>> {
    thread_local! {
        static PATHS: RefCell<HashMap<&'static str, Rc<Vec<Path>>>> = RefCell::default();
    }
    PATHS.with_borrow_mut(|all| {
        all.entry(name)
            .or_insert_with(|| Rc::new(icons::paths(name).iter().map(|d| svg::path(d)).collect()))
            .clone()
    })
}
