//! Lines of text.
use super::style::{Align, LineHeight, Type, Wrap};
use crate::canvas::font::{self, Shape};
use std::{ops::Range, rc::Rc};

#[derive(Debug)]
pub struct Item {
    pub chars: Vec<char>,
    pub shape: Rc<Shape>,
    pub style: Type,
    /// The line ends after this text.
    pub breaks: bool,
}
/// One style may contain line breaks.
pub fn push(items: &mut Vec<Item>, text: &str, style: Type) {
    let mut rest = Some(text);
    while let Some(text) = rest {
        let (line, after) = text.split_once('\n').map_or((text, None), |(a, b)| (a, Some(b)));
        rest = after;
        if !line.is_empty() || after.is_some() {
            items.push(Item { chars: line.chars().collect(), shape: font::shape(&style.spec(), line), style, breaks: after.is_some() });
        }
    }
}

/// Characters of one item on one line.
#[derive(Clone, Debug)]
pub struct Fragment {
    pub item: usize,
    pub range: Range<usize>,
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
    match a {
        '\u{3000}' => true,
        '-' => b.is_alphabetic(),
        '–' | '—' => true,
        _ => !keep && (wide(a) || wide(b)) && a != '\u{a0}' && b != '\u{a0}',
    }
}

/// Text which stays on one line.
struct Cluster {
    item: usize,
    range: Range<usize>,
    width: f32,
    /// Width of the space at the end, which may hang over.
    space: f32,
    /// A line may start here.
    free: bool,
    /// A line has to start here.
    starts: bool,
}

/// Width of a range with its letter spacing.
fn size(item: &Item, r: Range<usize>) -> f32 {
    item.shape.pen[r.end] - item.shape.pen[r.start] + item.style.spacing * r.len() as f32
}

fn clusters(items: &[Item], wrap: Wrap) -> Vec<Cluster> {
    let (wraps, keep) = (wrap != Wrap::None, wrap.keeps_words());
    let mut out = Vec::new();
    let mut last: Option<char> = None;
    let mut starts = false;
    for (index, item) in items.iter().enumerate() {
        let chars = &item.chars;
        let mut i = 0;
        while i < chars.len() {
            let start = i;
            let free = wraps
                && match last {
                    None => false,
                    Some(' ') => chars[i] != ' ',
                    Some(a) => chars[i] != ' ' && breakable(a, chars[i], keep),
                };
            while i < chars.len() && chars[i] != ' ' {
                i += 1;
                if i < chars.len() && chars[i] != ' ' && wraps && breakable(chars[i - 1], chars[i], keep) {
                    break;
                }
            }
            let ink = i;
            while i < chars.len() && chars[i] == ' ' {
                i += 1;
            }
            out.push(Cluster {
                item: index,
                range: start..i,
                width: size(item, start..i),
                space: size(item, ink..i),
                free,
                starts: std::mem::take(&mut starts),
            });
            last = Some(chars[i - 1]);
        }
        if item.breaks {
            starts = true;
            last = None;
        }
    }
    out
}

/// Break into lines. `limit` is zero for the narrowest, infinite for the
/// widest arrangement. `strut` is the type of an empty line, `grid` as in
/// `metrics`.
pub fn lines(items: &[Item], strut: &Type, wrap: Wrap, limit: f32, grid: f32) -> Vec<Line> {
    let mut rows: Vec<Vec<Cluster>> = vec![Vec::new()];
    let mut x = 0.;
    // Tolerate rounding between measuring and placing the same text.
    let fits = |w: f32| w <= limit + 0.02;
    let mut rest = clusters(items, wrap).into_iter().peekable();
    while let Some(first) = rest.next() {
        let mut group = vec![first];
        while let Some(c) = rest.next_if(|c| !c.free && !c.starts) {
            group.push(c);
        }
        let full: f32 = group.iter().map(|c| c.width).sum();
        let ink = full - group.last().unwrap().space;
        if group[0].starts || !fits(x + ink) && !rows.last().unwrap().is_empty() {
            rows.push(Vec::new());
            x = 0.;
        }
        if !wrap.anywhere() || fits(ink) {
            x += full;
            rows.last_mut().unwrap().extend(group);
            continue;
        }
        for c in group {
            let item = &items[c.item];
            let mut start = c.range.start;
            for i in c.range.clone() {
                if !fits(x + size(item, start..i + 1)) && i > start {
                    rows.last_mut().unwrap().push(Cluster { range: start..i, width: size(item, start..i), space: 0., ..c });
                    rows.push(Vec::new());
                    (start, x) = (i, 0.);
                }
            }
            let range = start..c.range.end;
            let width = size(item, range.clone());
            x += width;
            rows.last_mut().unwrap().push(Cluster { range, width, ..c });
        }
    }
    let mut top = 0.;
    rows.into_iter()
        .map(|row| {
            let (mut ascent, mut descent) = metrics(strut, None, grid);
            let mut line = Line { top, ..Line::default() };
            let mut x = 0.;
            let space = row.last().map_or(0., |c| c.space);
            for c in row {
                let item = &items[c.item];
                let (a, d) = metrics(&item.style, Some((&item.shape, c.range.clone())), grid);
                (ascent, descent) = (ascent.max(a), descent.max(d));
                match line.fragments.last_mut() {
                    Some(f) if f.item == c.item && f.range.end == c.range.start => {
                        f.range.end = c.range.end;
                        f.width += c.width;
                    }
                    _ => line.fragments.push(Fragment { item: c.item, range: c.range, x, width: c.width }),
                }
                x += c.width;
            }
            if let Some(f) = line.fragments.last_mut() {
                f.width -= space;
            }
            line.width = x - space;
            line.height = ascent + descent;
            line.baseline = top + ascent;
            top += line.height;
            line
        })
        .collect()
}

/// Shift the lines for the alignment of their box.
pub fn aligned(lines: &mut [Line], align: Align, width: f32) {
    let share = match align {
        Align::Center => 0.5,
        Align::End => 1.,
        _ => return,
    };
    for line in lines {
        let dx = (width - line.width).max(0.) * share;
        line.fragments.iter_mut().for_each(|f| f.x += dx);
    }
}

/// Whether a point is on the letters of the lines whose content area begins at
/// `corner`. Their boxes are as high as the first font, not as the line, and
/// end at pixels.
pub fn on_letters(items: &[Item], lines: &[Line], corner: [f32; 2], [x, y]: [f32; 2], grid: f32) -> bool {
    let pixel = |v: f32| (v * grid + 0.5).floor() / grid;
    let within = |v: f32, from: f32, to: f32| (pixel(from)..=pixel(to)).contains(&v);
    lines.iter().any(|l| {
        l.fragments.iter().any(|f| {
            let [ascent, descent, _] = font::primary(&items[f.item].style.spec()).enlarged(grid);
            let (left, base) = (corner[0] + f.x, corner[1] + l.baseline);
            within(x, left, left + f.width) && within(y, base - ascent / grid, base + descent / grid)
        })
    })
}

/// Space a type claims above and below the baseline. Browsers round it to
/// pixels of the screen, of which `grid` make a point.
pub fn metrics(t: &Type, text: Option<(&Shape, Range<usize>)>, grid: f32) -> (f32, f32) {
    let f = font::primary(&t.spec());
    let height = match t.line {
        LineHeight::Normal => {
            let spaced = |f: &font::Font| {
                let [ascent, descent, gap] = f.enlarged(grid);
                let gap = gap.round();
                let half = (gap / 2.).floor();
                ((ascent + half) / grid, (descent + gap - half) / grid)
            };
            let first = spaced(&f);
            let Some((shape, range)) = text else { return first };
            return shape
                .runs
                .iter()
                .filter(|r| r.source.iter().any(|s| range.contains(s)))
                .map(|r| spaced(&r.font))
                .fold(first, |m, f| (m.0.max(f.0), m.1.max(f.1)));
        }
        LineHeight::Number(n) => n * t.size,
        LineHeight::Px(v) => v,
    };
    let [ascent, descent, _] = f.enlarged(grid);
    // Layout positions are multiples of 1/64 px.
    let height = (height * grid * 64. + 0.01).floor() / 64.;
    let ascent = ascent + ((height - ascent - descent) / 2.).floor();
    (ascent / grid, (height - ascent) / grid)
}
