//! Lines of text and inline boxes.
use super::{
    dom::Id,
    style::{Align, LineHeight, Style},
};
use crate::canvas::font::{self, Shape};
use std::rc::Rc;

#[derive(Debug)]
pub enum Item {
    Text {
        node: Id,
        style: Rc<Style>,
        chars: Vec<char>,
        shape: Rc<Shape>,
    },
    Open {
        node: Id,
        style: Rc<Style>,
    },
    Close,
    /// Index of a box in the layout tree.
    Atomic(usize),
    Break,
}

/// Collects inline content and collapses white space across its elements.
#[derive(Default)]
pub struct Builder {
    pub items: Vec<Item>,
    space: bool,
    started: bool,
}
impl Builder {
    pub fn text(&mut self, node: Id, style: &Rc<Style>, text: &str) {
        // pre, pre-wrap and pre-line keep the line breaks of the text.
        if style.text.preserve
            && let Some((line, rest)) = text.split_once('\n')
        {
            self.text(node, style, line);
            self.line_break();
            return self.text(node, style, rest);
        }
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            if style.text.preserve {
                out.push(c);
                self.started = true;
                self.space = false;
            } else if matches!(c, ' ' | '\n' | '\t' | '\r') {
                if self.started && !self.space {
                    out.push(' ');
                }
                self.space = true;
            } else {
                out.push(c);
                self.space = false;
                self.started = true;
            }
        }
        if !out.is_empty() {
            self.items.push(Item::Text {
                node,
                style: style.clone(),
                chars: out.chars().collect(),
                shape: font::shape(&style.spec(), &out),
            });
        }
    }
    pub fn atomic(&mut self, index: usize) {
        self.items.push(Item::Atomic(index));
        self.space = false;
        self.started = true;
    }
    pub fn line_break(&mut self) {
        self.items.push(Item::Break);
        self.space = false;
        self.started = false;
    }
    pub fn blank(&self) -> bool {
        !self.items.iter().any(|i| match i {
            Item::Text { chars, .. } => chars.iter().any(|&c| c != ' '),
            Item::Atomic(_) | Item::Break => true,
            _ => false,
        })
    }
}

/// Size of an atomic box with its margins, and its baseline from the top.
#[derive(Clone, Copy, Debug, Default)]
pub struct Atom {
    pub width: f32,
    pub height: f32,
    pub baseline: f32,
}

#[derive(Clone, Debug)]
pub enum Piece {
    Text { item: usize, start: usize, end: usize },
    Atomic(usize),
    /// Background area of an inline element on this line.
    Span(usize),
}
#[derive(Clone, Debug)]
pub struct Fragment {
    pub piece: Piece,
    pub x: f32,
    pub width: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub top: f32,
    pub height: f32,
    /// From the top of the content area.
    pub baseline: f32,
    pub width: f32,
    pub fragments: Vec<Fragment>,
}

fn wide(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x11ff | 0x2e80..=0x9fff | 0xac00..=0xd7af | 0xf900..=0xfaff | 0xff00..=0xffef)
}
/// Whether a line may end between two characters without a space.
fn breakable(a: char, b: char, keep: bool) -> bool {
    if ")]}」』】〉》,.!?:;…、。，．·%‰℃°'\"’”›»~～ー".contains(b) || "([{「『【〈《'\"‘“‹«".contains(a) {
        return false;
    }
    if matches!(a, '\u{3000}') {
        return true;
    }
    if a == '-' {
        return b.is_alphabetic();
    }
    if matches!(a, '–' | '—') {
        return true;
    }
    !keep && (wide(a) || wide(b)) && a != '\u{a0}' && b != '\u{a0}'
}

struct Cluster {
    item: usize,
    start: usize,
    end: usize,
    width: f32,
    /// Width of collapsible space at the end, which may hang.
    space: f32,
    /// A line may start here.
    free: bool,
}

pub struct Flow<'a> {
    pub items: &'a [Item],
    pub atoms: &'a dyn Fn(usize) -> Atom,
    pub style: &'a Style,
}

/// Content edges of an inline element: start and end.
fn edges(style: &Style, basis: f32) -> (f32, f32) {
    let side = |i: usize| style.margin[i].resolve(basis) + style.padding[i].resolve(basis) + style.border[i];
    (side(3), side(1))
}

impl Flow<'_> {
    fn clusters(&self) -> Vec<Cluster> {
        let mut out: Vec<Cluster> = Vec::new();
        let mut last: Option<char> = None;
        let mut open: Vec<&Rc<Style>> = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            let solid = |width: f32, free: bool| Cluster {
                item: index,
                start: 0,
                end: 0,
                width,
                space: 0.,
                free,
            };
            match item {
                Item::Open { style, .. } => {
                    open.push(style);
                    out.push(solid(edges(style, 0.).0, last == Some(' ')));
                    // A break before the element belongs in front of its edge.
                    if last == Some(' ') {
                        last = Some('\u{2060}');
                    }
                }
                Item::Close => {
                    let style = open.pop();
                    out.push(solid(style.map_or(0., |s| edges(s, 0.).1), false));
                }
                Item::Break => {
                    out.push(solid(0., false));
                    last = None;
                }
                Item::Atomic(i) => {
                    out.push(solid((self.atoms)(*i).width, last.is_some() && last != Some('\u{2060}')));
                    last = Some('\u{fffc}');
                }
                Item::Text { style, chars, shape, .. } => {
                    let t = &style.text;
                    let spacing = if t.size > 0. { t.spacing } else { 0. };
                    let mut i = 0;
                    while i < chars.len() {
                        let start = i;
                        let free = match last {
                            None | Some('\u{2060}') => false,
                            Some(' ') => !t.nowrap,
                            Some('\u{fffc}') => !t.nowrap,
                            Some(a) => !t.nowrap && chars[i] != ' ' && breakable(a, chars[i], t.keep_words),
                        };
                        while i < chars.len() && chars[i] != ' ' {
                            i += 1;
                            if i < chars.len() && chars[i] != ' ' && !t.nowrap && breakable(chars[i - 1], chars[i], t.keep_words) {
                                break;
                            }
                        }
                        let ink = i;
                        while i < chars.len() && chars[i] == ' ' && !t.preserve {
                            i += 1;
                        }
                        if t.preserve {
                            while i < chars.len() && chars[i] == ' ' {
                                i += 1;
                            }
                        }
                        let size = |a: usize, b: usize| shape.pen[b] - shape.pen[a] + spacing * (b - a) as f32;
                        out.push(Cluster {
                            item: index,
                            start,
                            end: i,
                            width: size(start, i),
                            space: if t.preserve { 0. } else { size(ink, i) },
                            free: free && ink > start,
                        });
                        last = Some(if i > ink { ' ' } else { chars[i - 1] });
                    }
                }
            }
        }
        out
    }

    /// Break into lines. `limit` is zero for the narrowest, infinite for the
    /// widest arrangement.
    pub fn lines(&self, limit: f32) -> Vec<Line> {
        let clusters = self.clusters();
        let mut groups: Vec<Vec<Cluster>> = Vec::new();
        let anywhere = self.style.text.break_anywhere;
        for c in clusters {
            let hard = matches!(self.items[c.item], Item::Break);
            let after_break = groups
                .last()
                .is_some_and(|g| g.last().is_some_and(|c| matches!(self.items[c.item], Item::Break)));
            if c.free || groups.is_empty() || after_break {
                groups.push(vec![c]);
            } else {
                groups.last_mut().unwrap().push(c);
            }
            let _ = hard;
        }
        let mut rows: Vec<Vec<Cluster>> = vec![Vec::new()];
        let mut x = 0.;
        // Tolerate rounding between measuring and placing the same text.
        let fits = |w: f32| w <= limit + 0.02;
        for group in groups {
            let full: f32 = group.iter().map(|c| c.width).sum();
            let space = group.iter().rev().find(|c| c.end > c.start || c.width > 0.).map_or(0., |c| c.space);
            let ends = group.last().is_some_and(|c| matches!(self.items[c.item], Item::Break));
            if !fits(x + full - space) && !rows.last().unwrap().is_empty() {
                rows.push(Vec::new());
                x = 0.;
            }
            if anywhere && !fits(full - space) {
                for c in group {
                    let Item::Text { style, shape, .. } = &self.items[c.item] else {
                        x += c.width;
                        rows.last_mut().unwrap().push(c);
                        continue;
                    };
                    let mut start = c.start;
                    for i in c.start..c.end {
                        let w = shape.pen[i + 1] - shape.pen[start] + style.text.spacing * (i + 1 - start) as f32;
                        if !fits(x + w) && i > start {
                            let width = shape.pen[i] - shape.pen[start] + style.text.spacing * (i - start) as f32;
                            rows.last_mut().unwrap().push(Cluster { item: c.item, start, end: i, width, space: 0., free: false });
                            rows.push(Vec::new());
                            (start, x) = (i, 0.);
                        }
                    }
                    let width = shape.pen[c.end] - shape.pen[start] + style.text.spacing * (c.end - start) as f32;
                    x += width;
                    rows.last_mut().unwrap().push(Cluster { start, width, ..c });
                }
            } else {
                x += full;
                rows.last_mut().unwrap().extend(group);
            }
            if ends {
                rows.push(Vec::new());
                x = 0.;
            }
        }
        if rows.last().is_some_and(Vec::is_empty) {
            rows.pop();
        }
        self.place(rows)
    }

    fn place(&self, rows: Vec<Vec<Cluster>>) -> Vec<Line> {
        let mut top = 0.;
        let mut lines = Vec::new();
        // Elements open at the end of a line continue on the next.
        let mut open: Vec<usize> = Vec::new();
        let mut styles: Vec<&Style> = vec![self.style];
        for row in rows {
            let mut line = Line { top, ..Default::default() };
            let (mut ascent, mut descent) = metrics(self.style, None);
            let mut spans: Vec<(usize, f32)> = open.iter().map(|&i| (i, 0.)).collect();
            let mut done: Vec<Fragment> = Vec::new();
            let mut x = 0.;
            let last_space = row
                .iter()
                .rev()
                .find(|c| c.end > c.start || c.width > 0.)
                .map_or(0., |c| c.space);
            for c in &row {
                match &self.items[c.item] {
                    Item::Open { style, .. } => {
                        open.push(c.item);
                        styles.push(style);
                        let (a, d) = metrics(style, None);
                        (ascent, descent) = (f32::max(ascent, a), f32::max(descent, d));
                        spans.push((c.item, x + style.margin[3].resolve(0.)));
                        x += c.width;
                    }
                    Item::Close => {
                        x += c.width;
                        open.pop();
                        let style = styles.pop().unwrap();
                        if let Some((item, start)) = spans.pop() {
                            done.push(Fragment {
                                piece: Piece::Span(item),
                                x: start,
                                width: x - style.margin[1].resolve(0.) - start,
                            });
                        }
                    }
                    Item::Break => (),
                    Item::Atomic(i) => {
                        let atom = (self.atoms)(*i);
                        ascent = ascent.max(atom.baseline);
                        descent = descent.max(atom.height - atom.baseline);
                        line.fragments.push(Fragment { piece: Piece::Atomic(*i), x, width: c.width });
                        x += c.width;
                    }
                    Item::Text { style, shape, .. } => {
                        let (a, d) = metrics(style, Some((shape, c.start..c.end)));
                        (ascent, descent) = (f32::max(ascent, a), f32::max(descent, d));
                        // Join with the previous cluster of the same text.
                        if let Some(Fragment { piece: Piece::Text { item, end, .. }, width, .. }) = line.fragments.last_mut()
                            && *item == c.item
                            && *end == c.start
                        {
                            *end = c.end;
                            *width += c.width;
                        } else {
                            line.fragments.push(Fragment {
                                piece: Piece::Text { item: c.item, start: c.start, end: c.end },
                                x,
                                width: c.width,
                            });
                        }
                        x += c.width;
                    }
                }
            }
            for (item, start) in spans.into_iter().rev() {
                done.push(Fragment { piece: Piece::Span(item), x: start, width: x - start });
            }
            done.reverse();
            done.append(&mut line.fragments);
            line.fragments = done;
            line.width = x - last_space;
            if last_space > 0.
                && let Some(f) = line.fragments.iter_mut().rev().find(|f| matches!(f.piece, Piece::Text { .. }))
            {
                f.width -= last_space;
            }
            line.height = ascent + descent;
            line.baseline = top + ascent;
            top += line.height;
            lines.push(line);
        }
        lines
    }
}

/// Shift the lines for the alignment of the container.
pub fn aligned(lines: &mut [Line], align: Align, width: f32) {
    for line in lines {
        let room = (width - line.width).max(0.);
        let dx = match align {
            Align::Center => room / 2.,
            Align::End => room,
            _ => continue,
        };
        for f in &mut line.fragments {
            f.x += dx;
        }
    }
}

/// Space a style claims above and below the baseline.
pub fn metrics(style: &Style, text: Option<(&Shape, std::ops::Range<usize>)>) -> (f32, f32) {
    let f = font::primary(&style.spec());
    let height = match style.text.line {
        LineHeight::Normal => {
            let spaced = |f: &font::Font| {
                let half = (f.gap.round() / 2.).floor();
                (f.ascent + half, f.descent + f.gap.round() - half)
            };
            let (mut a, mut d) = spaced(&f);
            if let Some((shape, range)) = text {
                for run in &shape.runs {
                    if run.source.iter().any(|s| range.contains(s)) {
                        let (x, y) = spaced(&run.font);
                        (a, d) = (a.max(x), d.max(y));
                    }
                }
            }
            return (a, d);
        }
        LineHeight::Number(n) => n * style.text.size,
        LineHeight::Px(v) => v,
    };
    // Layout positions are multiples of 1/64 px.
    let height = (height * 64. + 0.01).floor() / 64.;
    let ascent = f.ascent + ((height - f.ascent - f.descent) / 2.).floor();
    (ascent, height - ascent)
}
