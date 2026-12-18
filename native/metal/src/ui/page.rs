//! A document with its style sheets, kept styled and laid out on demand.
use super::{
    css::{Pseudo, Selector, Sheet, Viewport},
    dom::{Change, Dom, Id, Kind},
    inline::{Item, Piece},
    layout::{Content, Natural, Styles, Tree},
    style::{self, Calc, Cascade, Length, Overflow, Position, Style, Transform},
};
use crate::canvas::{ffi::Matrix, font};
use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Instant};

pub type Box4 = [f32; 4];

/// Decoded images and the sizes of canvases.
#[derive(Default)]
pub struct Media {
    pub images: HashMap<Id, (f32, f32)>,
}
impl Natural for Media {
    fn size(&self, dom: &Dom, id: Id) -> [Option<f32>; 2] {
        let Some(e) = dom.as_element(id) else {
            return [None; 2];
        };
        let number = |n: &str| e.attr(n).and_then(|v| v.trim_end_matches("px").parse::<f32>().ok());
        let own = [number("width"), number("height")];
        match &*e.tag {
            "svg" => {
                let view: Vec<f32> = e
                    .attr("viewBox")
                    .unwrap_or("")
                    .split([' ', ','])
                    .filter_map(|v| v.parse().ok())
                    .collect();
                match (own, &view[..]) {
                    ([Some(w), Some(h)], _) => [Some(w), Some(h)],
                    (_, [_, _, w, h]) => [Some(*w), Some(*h)],
                    _ => [Some(300.), Some(150.)],
                }
            }
            "canvas" => [own[0].or(Some(300.)), own[1].or(Some(150.))],
            _ => match (own, self.images.get(&id)) {
                ([Some(w), Some(h)], _) => [Some(w), Some(h)],
                (_, Some(&(w, h))) => [Some(w), Some(h)],
                _ => [Some(0.), Some(0.)],
            },
        }
    }
}

pub struct Page {
    pub dom: Dom,
    base: Sheet,
    sheet: Sheet,
    /// Style sheets with their file names, in cascade order.
    sources: Vec<(String, String)>,
    pub view: Viewport,
    pub styles: Styles,
    pub tree: Tree,
    /// Page position and transform of every box.
    pub places: Vec<Place>,
    pub media: Media,
    /// Incremented whenever boxes may have moved.
    pub generation: u64,
    pub edit: Edit,
    /// Run transitions. Stills show the final state at once.
    pub motion: bool,
    moving: HashMap<Id, Motion>,
    selectors: RefCell<HashMap<String, Rc<Vec<Selector>>>>,
}
struct Motion {
    from: Rc<Style>,
    to: Rc<Style>,
    start: Instant,
}
/// Text input in the focused field.
#[derive(Default)]
pub struct Edit {
    /// Caret position in characters.
    pub caret: usize,
    /// Syllable under composition, shown at the caret.
    pub preedit: String,
    pub hidden: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// From the box to the page, after scrolling and transforms.
    pub matrix: Matrix,
    pub width: f32,
    pub height: f32,
}
impl Place {
    /// Bounds on the page.
    pub fn bounds(&self) -> Box4 {
        hull(self.matrix, [0., 0., self.width, self.height])
    }
}
pub fn hull(m: Matrix, [x, y, w, h]: Box4) -> Box4 {
    let p = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)].map(|(x, y)| m.apply(f64::from(x), f64::from(y)));
    let min = |f: fn(&(f64, f64)) -> f64| p.iter().map(f).fold(f64::INFINITY, f64::min);
    let max = |f: fn(&(f64, f64)) -> f64| p.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
    let (l, t) = (min(|p| p.0), min(|p| p.1));
    [l as f32, t as f32, (max(|p| p.0) - l) as f32, (max(|p| p.1) - t) as f32]
}

impl Page {
    pub fn new(view: Viewport) -> Self {
        Self {
            dom: Dom::default(),
            base: style::defaults(),
            sheet: Sheet::default(),
            sources: Vec::new(),
            view,
            styles: HashMap::new(),
            tree: Tree::default(),
            places: Vec::new(),
            media: Media::default(),
            generation: 0,
            edit: Edit::default(),
            motion: false,
            moving: HashMap::new(),
            selectors: RefCell::default(),
        }
    }

    /// The chosen option of a select element.
    pub fn selected(&self, id: Id) -> Option<Id> {
        let options = self.query(id, "option", true);
        let wanted = self.dom.as_element(id)?.value.as_deref();
        let value = |o: &Id| match self.dom.attr(*o, "value") {
            Some(v) => v.to_owned(),
            None => self.dom.content(*o),
        };
        match wanted {
            Some(w) => options.iter().find(|o| value(o) == w).copied(),
            None => options
                .iter()
                .find(|&&o| self.dom.attr(o, "selected").is_some())
                .or(options.first())
                .copied(),
        }
    }
    /// Value of a field as the page sees it.
    pub fn value(&self, id: Id) -> String {
        let Some(e) = self.dom.as_element(id) else {
            return String::new();
        };
        match &e.value {
            Some(v) => v.clone(),
            None => e.attr("value").unwrap_or("").to_owned(),
        }
    }
    pub fn composing(&self) -> Option<&str> {
        (!self.edit.preedit.is_empty()).then_some(&*self.edit.preedit)
    }
    /// What the field shows, with the syllable under composition.
    pub fn shown(&self, id: Id) -> String {
        let v = self.value(id);
        if self.dom.focus == Some(id) && !self.edit.preedit.is_empty() {
            let at = v.char_indices().nth(self.edit.caret).map_or(v.len(), |c| c.0);
            return format!("{}{}{}", &v[..at], self.edit.preedit, &v[at..]);
        }
        v
    }
    pub fn caret_on(&self) -> bool {
        !self.edit.hidden
    }
    pub fn caret_text(&self, id: Id) -> String {
        let n = self.edit.caret + self.edit.preedit.chars().count();
        self.shown(id).chars().take(n).collect()
    }
    /// The web build loads the HUD's sheets with the first trip, after all
    /// others. In one bundle the order of evaluation is different.
    pub fn add_style(&mut self, css: &str, file: &str) {
        let late = |f: &str| f.ends_with("hud.css");
        let at = if late(file) {
            self.sources.len()
        } else {
            self.sources.iter().position(|s| late(&s.1)).unwrap_or(self.sources.len())
        };
        self.sources.insert(at, (css.to_owned(), file.to_owned()));
        self.sheet = Sheet::default();
        for (css, _) in &self.sources {
            self.sheet.add(css);
        }
        self.dom.touch(Change::Style);
    }
    pub fn resize(&mut self, view: Viewport) {
        if self.view != view {
            self.view = view;
            self.dom.touch(Change::Style);
        }
    }

    /// Parse once: the page asks for the same selectors every frame.
    pub fn selector(&self, text: &str) -> Rc<Vec<Selector>> {
        self.selectors
            .borrow_mut()
            .entry(text.to_owned())
            .or_insert_with(|| {
                Rc::new(
                    super::css::split(text, ',')
                        .into_iter()
                        .filter_map(|s| Selector::parse(s, None))
                        .collect(),
                )
            })
            .clone()
    }
    pub fn query(&self, root: Id, text: &str, all: bool) -> Vec<Id> {
        let list = self.selector(text);
        let mut out = Vec::new();
        for s in list.iter() {
            s.search(&self.dom, root, all, &mut out);
        }
        if list.len() > 1 {
            // Document order across the list.
            let mut order = Vec::new();
            fn walk(dom: &Dom, id: Id, order: &mut Vec<Id>) {
                for c in dom.elements(id) {
                    order.push(c);
                    walk(dom, c, order);
                }
            }
            walk(&self.dom, root, &mut order);
            out.sort_by_key(|id| order.iter().position(|o| o == id));
            if !all {
                out.truncate(1);
            }
        }
        out
    }
    pub fn matches(&self, id: Id, text: &str) -> bool {
        self.selector(text).iter().any(|s| s.matches(&self.dom, id))
    }

    fn compute(&self, id: Id, parent: &Rc<Style>, container: Option<f32>, widths: &HashMap<Id, f32>, rem: f32, out: &mut Styles) {
        let c = Cascade {
            dom: &self.dom,
            base: &self.base,
            sheet: &self.sheet,
            view: self.view,
            rem,
        };
        let style = Rc::new(c.compute(id, Pseudo::None, parent, container).unwrap());
        let hidden = style.display == style::Display::None;
        let container = if style.container { Some(widths.get(&id).copied().unwrap_or(1e6)) } else { container };
        for pseudo in [Pseudo::Before, Pseudo::After, Pseudo::Backdrop] {
            let shown = !hidden && (pseudo != Pseudo::Backdrop || self.dom.as_element(id).is_some_and(|e| e.modal));
            match shown.then(|| c.compute(id, pseudo, &style, container)).flatten() {
                Some(s) => {
                    out.insert((id, pseudo), Rc::new(s));
                }
                None => {
                    out.remove(&(id, pseudo));
                }
            }
        }
        let rem = if id == self.dom.root { style.text.size } else { rem };
        out.insert((id, Pseudo::None), style.clone());
        if !hidden {
            for child in self.dom.elements(id) {
                self.compute(child, &style, container, widths, rem, out);
            }
        }
    }

    /// A transition is running, so the next frame will differ.
    pub fn animating(&self) -> bool {
        !self.moving.is_empty()
    }
    /// Start transitions for elements whose style has just changed.
    fn begin(&mut self, old: &Styles) {
        if !self.motion {
            return;
        }
        for (&(id, pseudo), to) in &self.styles {
            if pseudo != Pseudo::None || to.transition <= 0. {
                continue;
            }
            let Some(from) = old.get(&(id, pseudo)) else { continue };
            match self.moving.get(&id) {
                Some(m) if *m.to == **to => continue,
                None if !from.moves(to) => continue,
                _ => (),
            }
            self.moving.insert(id, Motion { from: from.clone(), to: to.clone(), start: Instant::now() });
        }
        let styles = &self.styles;
        self.moving.retain(|id, _| styles.contains_key(&(*id, Pseudo::None)));
    }
    /// Replace the styles of moving elements by their present state.
    fn advance(&mut self) {
        let mut styles = std::mem::take(&mut self.styles);
        let rem = styles.get(&(self.dom.root, Pseudo::None)).map_or(16., |s| s.text.size);
        let widths = self.container_widths();
        let mut done = Vec::new();
        for (&id, m) in &self.moving {
            let t = (m.start.elapsed().as_secs_f32() / m.to.transition).min(1.);
            if t >= 1. {
                done.push(id);
            }
            // The "ease" curve within one percent.
            let eased = 1. - (1. - t).powi(3) * (1. + 1.2 * t);
            let now = if t >= 1. { m.to.clone() } else { Rc::new(m.from.between(&m.to, eased)) };
            styles.insert((id, Pseudo::None), now.clone());
            if m.from.text.color != m.to.text.color {
                for child in self.dom.elements(id) {
                    self.compute(child, &now, None, &widths, rem, &mut styles);
                }
            }
        }
        self.styles = styles;
        for id in done {
            self.moving.remove(&id);
        }
    }

    /// Bring styles and layout up to date. Returns whether anything changed.
    pub fn update(&mut self) -> bool {
        let mut change = self.dom.change.replace(Change::None);
        let restyle = std::mem::take(&mut self.dom.restyle);
        if change < Change::Style && !restyle.is_empty() {
            change = Change::Layout;
            for id in restyle {
                if !self.dom.attached(id) || !self.styles.contains_key(&(id, Pseudo::None)) {
                    continue;
                }
                let parent = self.dom.parent(id).and_then(|p| self.styles.get(&(p, Pseudo::None)).cloned());
                let widths = self.container_widths();
                let mut at = self.dom.parent(id);
                let mut container = None;
                while let Some(p) = at {
                    if let Some(w) = widths.get(&p) {
                        container = Some(*w);
                        break;
                    }
                    at = self.dom.parent(p);
                }
                let mut styles = std::mem::take(&mut self.styles);
                let rem = styles.get(&(self.dom.root, Pseudo::None)).map_or(16., |s| s.text.size);
                if let Some(parent) = parent {
                    self.compute(id, &parent, container, &widths, rem, &mut styles);
                }
                self.styles = styles;
            }
        }
        if change < Change::Style && self.animating() {
            self.advance();
            change = Change::Layout;
        }
        match change {
            Change::None => return false,
            Change::Paint => {
                self.locate();
                self.generation += 1;
                return true;
            }
            Change::Layout => self.arrange(),
            Change::Style => {
                let old = std::mem::take(&mut self.styles);
                let mut widths = self.container_widths();
                // A container query can change the width it depends on.
                for _ in 0..3 {
                    let mut styles = Styles::new();
                    self.compute(self.dom.root, &Rc::new(Style::root()), None, &widths, 16., &mut styles);
                    self.styles = styles;
                    self.arrange();
                    let next = self.container_widths();
                    let settled = next.iter().all(|(id, w)| widths.get(id).is_some_and(|v| (v - w).abs() < 0.02));
                    if settled {
                        break;
                    }
                    widths = next;
                }
                self.begin(&old);
                if self.animating() {
                    self.advance();
                    self.arrange();
                }
            }
        }
        self.generation += 1;
        true
    }
    fn container_widths(&self) -> HashMap<Id, f32> {
        self.tree
            .boxes
            .iter()
            .filter(|b| b.style.container)
            .filter_map(|b| Some((b.source?.0, b.content_box()[2])))
            .collect()
    }

    fn arrange(&mut self) {
        self.lay_out();
        // Anchored insets need the position of another element.
        let mut moved = false;
        let anchored: Vec<(Id, usize)> = self
            .tree
            .boxes
            .iter()
            .filter_map(|b| {
                let i = b.style.inset.iter().position(|l| matches!(l, Length::Calc(c) if c.anchor().is_some()))?;
                Some((b.source?.0, i))
            })
            .collect();
        for (id, side) in anchored {
            let key = (id, Pseudo::None);
            let style = self.styles[&key].clone();
            let Length::Calc(c) = &style.inset[side] else { continue };
            let (name, edge) = c.anchor().unwrap();
            let Some(target) = self.tree.boxes.iter().position(|b| b.style.anchor_name.as_deref() == Some(name)) else {
                // Without the anchor the declaration is invalid at used value.
                let mut s = (*style).clone();
                s.inset[side] = Length::Auto;
                self.styles.insert(key, Rc::new(s));
                moved = true;
                continue;
            };
            let [x, y, w, h] = self.places[target].bounds();
            let at = [y, x + w, y + h, x][usize::from(edge)];
            let mut s = (*style).clone();
            s.inset[side] = match c.with_anchor(at) {
                Calc::Value(a, b) => Length::Value(a, b),
                other => Length::px(other.resolve(0.)),
            };
            self.styles.insert(key, Rc::new(s));
            moved = true;
        }
        if moved {
            self.lay_out();
        }
    }
    fn lay_out(&mut self) {
        self.tree = Tree::build(&self.dom, &self.styles, &self.media);
        self.tree.place(self.view.width, self.view.height);
        self.locate();
    }

    /// Maximum scroll offset of a box.
    pub fn scroll_range(&self, index: usize) -> (f32, f32) {
        let l = &self.tree.boxes[index].layout;
        let inner = (
            l.size.width - l.border.left - l.border.right,
            l.size.height - l.border.top - l.border.bottom,
        );
        let content = l.scrollable_overflow_rect;
        ((content.right() - inner.0).max(0.), (content.bottom() - inner.1).max(0.))
    }

    fn locate(&mut self) {
        let n = self.tree.boxes.len();
        let blank = Place {
            matrix: Matrix::ONE,
            width: 0.,
            height: 0.,
        };
        self.places = vec![blank; n];
        if n > 0 {
            let mut seen = vec![false; n];
            self.locate_box(self.tree.root(), Matrix::ONE, None, &mut seen);
        }
    }
    fn locate_box(&mut self, index: usize, outer: Matrix, scroller: Option<(Box4, f32)>, seen: &mut [bool]) {
        if std::mem::replace(&mut seen[index], true) {
            return;
        }
        let b = &self.tree.boxes[index];
        let l = b.layout;
        let (w, h) = b.size();
        let (x, mut y) = (l.location.x, l.location.y);
        if b.style.position == Position::Sticky
            && let Some((view, top)) = scroller
        {
            // Keep the box inside the visible part of its scroll container.
            if let Length::Value(px, _) = b.style.inset[2] {
                y = y.min(view[1] + top + view[3] - px - h);
            }
            if let Length::Value(px, _) = b.style.inset[0] {
                y = y.max(view[1] + top + px);
            }
        }
        let mut m = outer.then(Matrix::translate(f64::from(x), f64::from(y)));
        if !b.style.transform.is_empty() {
            let (cx, cy) = (f64::from(w) / 2., f64::from(h) / 2.);
            let mut t = Matrix::translate(cx, cy);
            for f in b.style.transform.iter() {
                t = t.then(match f {
                    Transform::Translate(x, y) => Matrix::translate(f64::from(x.resolve(w)), f64::from(y.resolve(h))),
                    Transform::Scale(x, y) => Matrix::scale(f64::from(*x), f64::from(*y)),
                    Transform::Rotate(a) => Matrix::rotate(f64::from(*a)),
                });
            }
            m = m.then(t).then(Matrix::translate(-cx, -cy));
        }
        self.places[index] = Place { matrix: m, width: w, height: h };
        let mut inner = m;
        let mut scroller = scroller;
        if b.style.overflow[1] == Overflow::Scroll || b.style.overflow[0] == Overflow::Scroll {
            let (mx, my) = self.scroll_range(index);
            let b = &self.tree.boxes[index];
            let mut top = 0.;
            if let Some((id, Pseudo::None)) = b.source
                && let Some(e) = self.dom.element_mut(id)
            {
                e.scroll = (e.scroll.0.clamp(0., mx), e.scroll.1.clamp(0., my));
                top = e.scroll.1;
                inner = inner.then(Matrix::translate(f64::from(-e.scroll.0), f64::from(-e.scroll.1)));
            }
            // Sticky boxes keep clear of the container's own padding.
            let (a, z) = (l.border.top + l.padding.top, l.border.bottom + l.padding.bottom);
            scroller = Some(([0., a, w, h - a - z], top));
        }
        // Out-of-flow boxes are placed from their containing block.
        let b = &self.tree.boxes[index];
        let hoisted: Vec<usize> = b.hoisted.iter().map(|&n| n.into()).collect();
        let mut children = b.children.clone();
        if let Content::Inline(items) = &b.content {
            children.extend(items.iter().filter_map(|i| match i {
                Item::Atomic(i) => Some(*i),
                _ => None,
            }));
        }
        for c in hoisted {
            self.locate_box(c, inner, scroller, seen);
        }
        for c in children {
            if !self.tree.boxes[c].style.absolute() {
                self.locate_box(c, inner, scroller, seen);
            }
        }
    }

    /// Padding box without scroll bars, as clientWidth and clientHeight.
    pub fn client_size(&self, id: Id) -> [f32; 2] {
        self.tree.by_node.get(&(id, Pseudo::None)).map_or([0.; 2], |&i| {
            let l = &self.tree.boxes[i].layout;
            [l.size.width - l.border.left - l.border.right, l.size.height - l.border.top - l.border.bottom]
        })
    }
    pub fn scroll_to(&mut self, id: Id, x: Option<f32>, y: Option<f32>) {
        let Some(&i) = self.tree.by_node.get(&(id, Pseudo::None)) else { return };
        let (mx, my) = self.scroll_range(i);
        if let Some(e) = self.dom.element_mut(id) {
            let next = (x.unwrap_or(e.scroll.0).clamp(0., mx), y.unwrap_or(e.scroll.1).clamp(0., my));
            if next != e.scroll {
                e.scroll = next;
                self.dom.touch(Change::Paint);
            }
        }
    }
    /// Nearest ancestor which can scroll vertically in a direction.
    pub fn scroller(&self, id: Id, dy: f32) -> Option<Id> {
        let mut at = Some(id);
        while let Some(n) = at {
            if let Some(&i) = self.tree.by_node.get(&(n, Pseudo::None))
                && self.tree.boxes[i].style.overflow[1] == Overflow::Scroll
            {
                let (_, range) = self.scroll_range(i);
                let now = self.dom.as_element(n).map_or(0., |e| e.scroll.1);
                if range > 0.5 && (dy == 0. || if dy > 0. { now < range } else { now > 0. }) {
                    return Some(n);
                }
            }
            at = self.dom.parent(n);
        }
        None
    }
    pub fn reveal(&mut self, id: Id, block: &str) {
        let (Some(r), Some(outer)) = (self.rect(id), self.dom.parent(id).and_then(|p| self.scroller(p, 0.))) else {
            return;
        };
        let o = self.rect(outer).unwrap_or_default();
        let now = self.dom.as_element(outer).map_or(0., |e| e.scroll.1);
        let at = now + r[1] - o[1];
        let y = match block {
            "center" => at - (o[3] - r[3]) / 2.,
            "nearest" if at >= now && at + r[3] <= now + o[3] => now,
            "nearest" if at > now => at + r[3] - o[3],
            _ => at,
        };
        self.scroll_to(outer, None, Some(y));
    }
    /// Put the caret at the character under a horizontal position.
    pub fn place_caret(&mut self, id: Id, x: f32) {
        let Some(&i) = self.tree.by_node.get(&(id, Pseudo::None)) else { return };
        let b = &self.tree.boxes[i];
        let shape = font::shape(&b.style.spec(), &self.value(id));
        let x = x - self.places[i].bounds()[0] - b.content_box()[0];
        let gap = b.style.text.spacing;
        let at = |k: usize| shape.pen[k] + gap * k as f32;
        let n = shape.pen.len() - 1;
        self.edit.caret = (0..n).find(|&k| x < (at(k) + at(k + 1)) / 2.).unwrap_or(n);
        self.edit.hidden = false;
        self.dom.touch(Change::Paint);
    }
    /// `value` of a field. A select answers with its chosen option.
    pub fn field_value(&self, id: Id) -> String {
        if self.dom.tag(id) == "select" {
            return self
                .selected(id)
                .map(|o| self.dom.attr(o, "value").map_or_else(|| self.dom.content(o), str::to_owned))
                .unwrap_or_default();
        }
        self.value(id)
    }
    pub fn set_value(&mut self, id: Id, value: &str) {
        let Some(e) = self.dom.element_mut(id) else { return };
        if e.value.as_deref() == Some(value) {
            return;
        }
        e.value = Some(value.to_owned());
        if self.dom.focus == Some(id) {
            self.edit.caret = self.edit.caret.min(value.chars().count());
        }
        self.dom.touch(Change::Paint);
    }

    /// Border box of an element on the page, also for inline elements.
    pub fn rect(&self, id: Id) -> Option<Box4> {
        if let Some(&i) = self.tree.by_node.get(&(id, Pseudo::None)) {
            return Some(self.places[i].bounds());
        }
        self.fragments(id).into_iter().reduce(union)
    }
    /// Rectangles of an inline element or a text node, one per line.
    pub fn fragments(&self, id: Id) -> Vec<Box4> {
        let mut out = Vec::new();
        for (index, b) in self.tree.boxes.iter().enumerate() {
            let Content::Inline(items) = &b.content else {
                continue;
            };
            let [cx, cy, ..] = b.content_box();
            for line in &b.lines {
                for f in &line.fragments {
                    let (item, span) = match f.piece {
                        Piece::Text { item, .. } => (item, false),
                        Piece::Span(item) => (item, true),
                        Piece::Atomic(_) => continue,
                    };
                    let (node, style) = match &items[item] {
                        Item::Text { node, style, .. } | Item::Open { node, style } => (*node, style),
                        _ => continue,
                    };
                    if node != id {
                        continue;
                    }
                    let font = font::primary(&style.spec());
                    let mut top = font.ascent;
                    let mut height = font.ascent + font.descent;
                    if span {
                        top += style.padding[0].resolve(0.) + style.border[0];
                        height = top + font.descent + style.padding[2].resolve(0.) + style.border[2];
                    }
                    out.push(hull(
                        self.places[index].matrix,
                        [cx + f.x, cy + line.baseline - top, f.width, height],
                    ));
                }
            }
        }
        out
    }

    /// The structure written by __measure() in states.js.
    pub fn measure(&self) -> serde_json::Value {
        let mut out = Vec::new();
        self.measure_node(self.dom.body, 0, &mut out);
        serde_json::Value::Array(out)
    }
    fn measure_node(&self, id: Id, depth: usize, out: &mut Vec<serde_json::Value>) {
        let round = |b: Box4| b.map(|v| (f64::from(v) * 100.).round() / 100.);
        match &self.dom.node(id).kind {
            Kind::Text(t) => {
                let label: String = t.trim().chars().take(24).collect();
                if label.is_empty() {
                    return;
                }
                let lines: Vec<_> = self.fragments(id).into_iter().filter(|b| b[2] > 0.).collect();
                if let Some(all) = lines.iter().copied().reduce(union) {
                    out.push(serde_json::json!({"d": depth, "n": format!("\"{label}\""), "b": round(all),
                        "l": lines.into_iter().map(round).collect::<Vec<_>>()}));
                }
            }
            Kind::Element(e) => {
                let Some(b) = self.rect(id) else { return };
                let mut name = e.tag.to_string();
                if let Some(v) = e.attr("id") {
                    name += &format!("#{v}");
                }
                for c in e.classes() {
                    name += &format!(".{c}");
                }
                out.push(serde_json::json!({"d": depth, "n": name, "b": round(b)}));
                if !matches!(&*e.tag, "svg" | "select") {
                    for &c in self.dom.children(id) {
                        self.measure_node(c, depth + 1, out);
                    }
                }
            }
        }
    }
}
pub fn union(a: Box4, b: Box4) -> Box4 {
    let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
    [
        x,
        y,
        (a[0] + a[2]).max(b[0] + b[2]) - x,
        (a[1] + a[3]).max(b[1] + b[3]) - y,
    ]
}
