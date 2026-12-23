//! The tree of boxes of one frame. Flex and grid formatting come from taffy,
//! lines of text from inline.rs. A box is a grid when it declares columns or
//! rows, and flexible otherwise.
use super::{
    inline::{self, Item, Line},
    style::{Align, Length, Overflow, Place, Position, Shadow, Style, Track, Type},
};
use crate::canvas::{
    color::Color,
    ffi::Matrix,
    surface::{Image, Path},
};
use std::rc::Rc;
use taffy::{
    AvailableSpace, CacheTree, Layout, LayoutContainingBlock, LayoutFlexboxContainer, LayoutGridContainer, LayoutInput, LayoutOutput,
    LayoutPartialTree, NodeId, RunMode, TraversePartialTree, TraverseTree,
    geometry::{Line as Pair, MinMax, Point, Rect as Sides, Size},
    prelude::{FromFr, TaffyAuto, TaffyMaxContent, TaffyMinContent},
    style::{self as ts, Dimension, GridPlacement, LengthPercentage, LengthPercentageAuto},
};

/// Left, top, width and height in points.
pub type Area = [f32; 4];

/// Text in one style. A line feed starts a new line.
#[derive(Clone, Copy)]
pub struct Span<'a>(pub &'a str, pub Type);

/// Round caps and joins.
#[derive(Clone)]
pub struct Stroke {
    pub color: Color,
    pub width: f32,
    /// Drawn and empty length along the path. Empty for a solid line.
    pub dash: Vec<f64>,
    pub butt: bool,
}
#[derive(Clone)]
pub struct Shape {
    pub path: Rc<Path>,
    pub fill: Option<Color>,
    pub stroke: Option<Stroke>,
}
#[derive(Clone)]
pub enum Picture {
    /// Shapes in a box of this size, scaled to fit.
    Drawing { shapes: Rc<[Shape]>, size: [f32; 2] },
    /// The version changes with the content.
    Image { image: Image, version: u64, fit: Fit, brightness: f32, shadow: Shadow },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fit {
    Fill,
    /// Like `Fill` with the nearest pixels, for a picture which moves.
    Rough,
    Contain,
}
/// Content of an input. The box around it is an ordinary style.
#[derive(Clone, Debug)]
pub enum Field {
    /// Chosen entry of a list.
    Select(String),
    /// "14:05", and which of noon, hour and minute is being typed.
    Time(String, Option<usize>),
    /// A slider from 0 to 1.
    Range { value: f32, accent: Color },
    Text { value: String, placeholder: &'static str, caret: Option<(usize, bool)>, marked: Option<std::ops::Range<usize>> },
}

pub enum Content {
    Boxes,
    Text(Vec<Item>),
    Picture(Picture),
    Field(Field),
}
pub struct Node<A> {
    pub style: Style,
    /// What the pointer finds here.
    pub action: Option<A>,
    /// Its colours change within a moment.
    pub button: bool,
    pub enabled: bool,
    /// Chosen or switched on.
    pub on: bool,
    pub content: Content,
    pub parent: usize,
    pub children: Vec<usize>,
    pub lines: Vec<Line>,
    pub layout: Layout,
    /// From the box to the window, in points.
    pub matrix: Matrix,
    pub scroll: f32,
    /// How far a finger has pulled the content beyond its end.
    pub over: f32,
    /// How far `whole` has moved the box.
    pub nudge: [f32; 2],
    /// Out-of-flow boxes placed relative to this one.
    hoisted: Vec<NodeId>,
    taffy: ts::Style<String>,
    cache: taffy::tree::Cache,
}
impl<A> Node<A> {
    pub fn size(&self) -> (f32, f32) {
        (self.layout.size.width, self.layout.size.height)
    }
    pub fn content_area(&self) -> Area {
        let l = &self.layout;
        let (x, y) = (l.border.left + l.padding.left, l.border.top + l.padding.top);
        let (w, h) = (l.size.width - x - l.border.right - l.padding.right, l.size.height - y - l.border.bottom - l.padding.bottom);
        [x, y, w.max(0.), h.max(0.)]
    }
    /// Whether a point of the window is on the letters of a text.
    pub fn on_letters(&self, x: f32, y: f32, grid: f32) -> bool {
        let Content::Text(items) = &self.content else { return false };
        let ([l, t, ..], [left, top, ..]) = (self.area(), self.content_area());
        inline::on_letters(items, &self.lines, [l + left, t + top], [x, y], grid)
    }
    /// Border box in the window.
    pub fn area(&self) -> Area {
        hull(self.matrix, [0., 0., self.layout.size.width, self.layout.size.height])
    }
    /// How far the content reaches beyond the bottom. Like in browsers the
    /// content and the opening are whole pixels each; `grid` is that of the
    /// tree.
    pub fn scroll_range(&self, grid: f32) -> f32 {
        let l = &self.layout;
        let whole = |height: f32| (height * grid).round();
        (whole(l.scrollable_overflow_rect.bottom()) - whole(l.size.height - l.border.top - l.border.bottom)).max(0.) / grid
    }
}
pub fn hull(m: Matrix, [x, y, w, h]: Area) -> Area {
    let p = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)].map(|(x, y)| m.apply(f64::from(x), f64::from(y)));
    let (mut a, mut b) = (p[0], p[0]);
    for q in &p[1..] {
        a = (a.0.min(q.0), a.1.min(q.1));
        b = (b.0.max(q.0), b.1.max(q.1));
    }
    [a.0 as f32, a.1 as f32, (b.0 - a.0) as f32, (b.1 - a.1) as f32]
}

/// Children come after their parent, the root is first.
pub struct Tree<A> {
    pub nodes: Vec<Node<A>>,
    open: usize,
    /// Lines and layers start on parts of a point of this number. Chromium
    /// takes the pixels of the screen, phones whole points.
    pub grid: f32,
}
impl<A> Tree<A> {
    pub fn new(root: Style) -> Self {
        let mut tree = Self { nodes: Vec::with_capacity(256), open: 0, grid: 1. };
        tree.push(root, Content::Boxes);
        tree
    }
    fn push(&mut self, style: Style, content: Content) -> usize {
        let index = self.nodes.len();
        self.nodes.push(Node {
            taffy: convert(&quantized(&style, self.grid), &content),
            style,
            action: None,
            button: false,
            enabled: true,
            on: false,
            content,
            parent: self.open,
            children: Vec::new(),
            lines: Vec::new(),
            layout: Layout::new(),
            matrix: Matrix::ONE,
            scroll: 0.,
            over: 0.,
            nudge: [0.; 2],
            hoisted: Vec::new(),
            cache: Default::default(),
        });
        if index > 0 {
            let open = self.open;
            self.nodes[open].children.push(index);
        }
        index
    }
    /// Open a box for what follows, until `leave`. All functions return the
    /// index.
    pub fn enter(&mut self, style: Style) -> usize {
        self.open = self.push(style, Content::Boxes);
        self.open
    }
    pub fn restyle(&mut self, index: usize, style: Style) {
        let n = &mut self.nodes[index];
        (n.taffy, n.style) = (convert(&quantized(&style, self.grid), &n.content), style);
    }
    /// Add more to a box which was left.
    pub fn reopen(&mut self, index: usize) {
        self.open = index;
    }
    pub fn leave(&mut self, index: usize) {
        self.open = self.nodes[index].parent;
    }
    /// Text in the type of the box.
    pub fn text(&mut self, style: Style, text: &str) -> usize {
        self.rich(style, &[Span(text, style.text)])
    }
    pub fn rich(&mut self, style: Style, spans: &[Span]) -> usize {
        let mut items = Vec::with_capacity(spans.len());
        for s in spans {
            inline::push(&mut items, s.0, s.1);
        }
        self.push(style, Content::Text(items))
    }
    pub fn picture(&mut self, style: Style, picture: Picture) -> usize {
        self.push(style, Content::Picture(picture))
    }
    pub fn field(&mut self, action: A, style: Style, field: Field) -> usize {
        let index = self.push(style, Content::Field(field));
        self.nodes[index].action = Some(action);
        index
    }

    /// Lay everything out in a window of this size.
    pub fn place(&mut self, width: f32, height: f32) {
        let space = Size { width: AvailableSpace::Definite(width), height: AvailableSpace::Definite(height) };
        for n in &mut self.nodes {
            n.cache.clear();
            n.hoisted.clear();
        }
        taffy::compute_root_layout(self, NodeId::from(0usize), space);
        self.settle();
    }
    /// Move the content of lists after their offsets have changed.
    pub fn settle(&mut self) {
        self.locate(0, Matrix::ONE, None, [0.; 2]);
    }
    /// `scroller`: visible height of the surrounding list without padding,
    /// its distance from the padding edge and its offset. `moved` is how far
    /// a box around has moved to whole pixels.
    fn locate(&mut self, index: usize, outer: Matrix, scroller: Option<[f32; 3]>, moved: [f32; 2]) {
        let n = &mut self.nodes[index];
        let (w, h) = n.size();
        let (x, mut y) = (n.layout.location.x, n.layout.location.y);
        if n.style.position == Position::Sticky
            && let Some([tall, pad, offset]) = scroller
        {
            if let Length::Px(v) = n.style.inset[2] {
                y = y.min(pad + offset + tall - v - h);
            }
            if let Length::Px(v) = n.style.inset[0] {
                y = y.max(pad + offset + v);
            }
        }
        let [sx, sy] = n.style.shift;
        let mut m = outer.then(Matrix::translate(f64::from(x + sx * w), f64::from(y + sy * h)));
        if n.style.whole {
            let k = f64::from(self.grid);
            let at = [m.e, m.f].map(|v| (v * k + 0.5).floor() / k);
            n.nudge = [(at[0] - m.e) as f32, (at[1] - m.f) as f32];
            [m.e, m.f] = at;
        }
        if let Some(y) = n.style.began {
            let k = f64::from(self.grid);
            let pixel = |v: f64| (v * k + 0.5).floor() / k;
            let at = f64::from(y) + pixel(m.f) - pixel(f64::from(y));
            n.nudge = [0., (at - m.f) as f32];
            m.f = at;
        }
        let mut moved = moved;
        if n.style.whole || n.style.began.is_some() {
            moved = n.nudge;
        } else if n.style.unmoved {
            [m.e, m.f] = [m.e - f64::from(moved[0]), m.f - f64::from(moved[1])];
            n.nudge = moved.map(|v| -v);
            moved = [0.; 2];
        }
        if n.style.scale != 1. {
            let (cx, cy, k) = (f64::from(w) / 2., f64::from(h) / 2., f64::from(n.style.scale));
            m = m.then(Matrix::translate(cx, cy)).then(Matrix::scale(k, k)).then(Matrix::translate(-cx, -cy));
        }
        n.matrix = m;
        let (mut inner, mut scroller) = (m, scroller);
        if n.style.overflow == Overflow::Scroll {
            n.scroll = n.scroll.clamp(0., n.scroll_range(self.grid));
            inner = m.then(Matrix::translate(0., f64::from(-n.scroll - n.over)));
            let l = &n.layout;
            let (a, z) = (l.border.top + l.padding.top, l.border.bottom + l.padding.bottom);
            scroller = Some([h - a - z, a, n.scroll + n.over]);
        }
        for k in 0..n.hoisted.len() {
            let c = self.nodes[index].hoisted[k];
            self.locate(c.into(), inner, scroller, moved);
        }
        for k in 0..self.nodes[index].children.len() {
            let c = self.nodes[index].children[k];
            if !self.nodes[c].style.absolute() {
                self.locate(c, inner, scroller, moved);
            }
        }
    }
}

/// Browsers keep places and sizes in sixty-fourths of a pixel and cut the
/// rest. That little decides to which pixel an edge goes.
fn sixty_fourths(v: f32, grid: f32) -> f32 {
    let k = grid * 64.;
    // Not what a chain of sums falls short of.
    (v * k + 0.02 * v.signum()).trunc() / k
}
fn quantized(s: &Style, grid: f32) -> Style {
    let cut = |l: Length| if let Length::Px(v) = l { Length::Px(sixty_fourths(v, grid)) } else { l };
    let number = |v: f32| sixty_fourths(v, grid);
    Style {
        size: s.size.map(cut),
        min: s.min.map(cut),
        max: s.max.map(cut),
        inset: s.inset.map(cut),
        basis: cut(s.basis),
        margin: s.margin.map(cut),
        padding: s.padding.map(number),
        gap: s.gap.map(number),
        ..s.clone()
    }
}
fn part(l: Length) -> LengthPercentage {
    match l {
        Length::Px(v) => LengthPercentage::length(v),
        Length::Part(v) => LengthPercentage::percent(v),
        _ => LengthPercentage::length(0.),
    }
}
fn auto(l: Length) -> LengthPercentageAuto {
    if l == Length::Auto { LengthPercentageAuto::auto() } else { part(l).into() }
}
fn dimension(l: Length) -> Dimension {
    match l {
        Length::Auto => Dimension::auto(),
        Length::MinContent => Dimension::min_content(),
        Length::MaxContent => Dimension::max_content(),
        Length::FitContent => Dimension::fit_content(),
        _ => part(l).into(),
    }
}
fn track(t: Track) -> ts::TrackSizingFunction {
    use ts::{MaxTrackSizingFunction as Max, MinTrackSizingFunction as Min};
    let (min, max) = match t {
        Track::Fraction(f) => (Min::AUTO, Max::from_fr(f)),
        Track::Share(f) => (LengthPercentage::length(0.).into(), Max::from_fr(f)),
        Track::Size(Length::Auto) => (Min::AUTO, Max::AUTO),
        Track::Size(Length::MinContent) => (Min::MIN_CONTENT, Max::MIN_CONTENT),
        Track::Size(Length::MaxContent | Length::FitContent) => (Min::MAX_CONTENT, Max::MAX_CONTENT),
        Track::Size(l) => (part(l).into(), part(l).into()),
    };
    MinMax { min, max }
}
fn sides<T>([top, right, bottom, left]: [T; 4]) -> Sides<T> {
    Sides { left, right, top, bottom }
}

fn convert(s: &Style, content: &Content) -> ts::Style<String> {
    let items = |a: Align| match a {
        Align::Start => ts::AlignItems::START,
        Align::End => ts::AlignItems::END,
        Align::Center => ts::AlignItems::CENTER,
        Align::Stretch => ts::AlignItems::STRETCH,
        Align::Baseline => ts::AlignItems::BASELINE,
        _ => ts::AlignItems::NORMAL,
    };
    let spread = |a: Align| match a {
        Align::Start => ts::AlignContent::START,
        Align::End => ts::AlignContent::END,
        Align::Center => ts::AlignContent::CENTER,
        Align::Between => ts::AlignContent::SPACE_BETWEEN,
        Align::Evenly => ts::AlignContent::SPACE_EVENLY,
        _ => ts::AlignContent::NORMAL,
    };
    let own = |a: Align| (a != Align::Auto).then(|| items(a));
    let spot = |p: Place| match p {
        Place::Auto => GridPlacement::Auto,
        Place::Line(n) => GridPlacement::Line(n.into()),
        Place::Span(n) => GridPlacement::Span(n),
    };
    let lines = |l: &[Track]| l.iter().map(|&t| ts::GridTemplateComponent::Single(track(t))).collect();
    let clip = match s.overflow {
        Overflow::Visible => ts::Overflow::Visible,
        Overflow::Hidden => ts::Overflow::Hidden,
        Overflow::Scroll => ts::Overflow::Scroll,
    };
    // These are containing blocks for absolute boxes without being placed.
    let contains = s.shift != [0.; 2] || s.scale != 1. || s.blur > 0.;
    let placed = s.positioned();
    let size = s.size.map(dimension);
    let min = s.min.map(auto);
    let max = s.max.map(auto);
    ts::Style {
        display: if !s.columns.is_empty() || !s.rows.is_empty() { ts::Display::Grid } else { ts::Display::Flex },
        // Absolute pictures fill the space between their insets.
        item_is_replaced: matches!(content, Content::Picture(_)) && !s.absolute(),
        overflow: Point { x: clip, y: clip },
        scrollbar_width: 0.,
        position: match s.position {
            Position::Static if contains => ts::Position::Relative,
            Position::Static => ts::Position::Static,
            Position::Relative => ts::Position::Relative,
            Position::Absolute => ts::Position::Absolute,
            Position::Sticky => ts::Position::Sticky,
        },
        // Insets have no effect on static boxes.
        inset: sides(s.inset.map(|l| if placed { auto(l) } else { LengthPercentageAuto::auto() })),
        size: Size { width: size[0], height: size[1] },
        min_size: Size { width: min[0], height: min[1] },
        max_size: Size { width: max[0], height: max[1] },
        aspect_ratio: s.aspect,
        margin: sides(s.margin.map(auto)),
        padding: sides(s.padding.map(LengthPercentage::length)),
        border: sides(s.border.map(LengthPercentage::length)),
        align_items: items(s.align),
        align_self: own(s.align_self),
        justify_items: items(s.justify_items),
        justify_self: own(s.justify_self),
        justify_content: spread(s.justify),
        gap: Size { width: LengthPercentage::length(s.gap[0]), height: LengthPercentage::length(s.gap[1]) },
        flex_direction: if s.column { ts::FlexDirection::Column } else { ts::FlexDirection::Row },
        flex_wrap: if s.flex_wrap { ts::FlexWrap::Wrap } else { ts::FlexWrap::NoWrap },
        flex_basis: dimension(s.basis),
        flex_grow: s.grow,
        flex_shrink: s.shrink,
        grid_template_columns: lines(s.columns),
        grid_template_rows: lines(s.rows),
        grid_column: Pair { start: spot(s.at_column[0]), end: spot(s.at_column[1]) },
        grid_row: Pair { start: spot(s.at_row[0]), end: spot(s.at_row[1]) },
        ..ts::Style::DEFAULT
    }
}

impl<A> TraversePartialTree for Tree<A> {
    type ChildIter<'a>
        = std::iter::Map<std::slice::Iter<'a, usize>, fn(&usize) -> NodeId>
    where
        A: 'a;
    fn child_ids(&self, id: NodeId) -> Self::ChildIter<'_> {
        self.nodes[usize::from(id)].children.iter().map(|&c| NodeId::from(c))
    }
    fn child_count(&self, id: NodeId) -> usize {
        self.nodes[usize::from(id)].children.len()
    }
    fn get_child_id(&self, id: NodeId, i: usize) -> NodeId {
        NodeId::from(self.nodes[usize::from(id)].children[i])
    }
}
impl<A> TraverseTree for Tree<A> {}
impl<A> LayoutPartialTree for Tree<A> {
    type CoreContainerStyle<'a>
        = &'a ts::Style<String>
    where
        A: 'a;
    type CustomIdent = String;
    fn get_core_container_style(&self, id: NodeId) -> Self::CoreContainerStyle<'_> {
        &self.nodes[usize::from(id)].taffy
    }
    fn set_unrounded_layout(&mut self, id: NodeId, layout: &Layout) {
        let mut l = *layout;
        let down = |v: f32| sixty_fourths(v, self.grid);
        (l.location.x, l.location.y) = (down(l.location.x), down(l.location.y));
        (l.size.width, l.size.height) = (down(l.size.width), down(l.size.height));
        self.nodes[usize::from(id)].layout = l;
    }
    fn compute_child_layout(&mut self, id: NodeId, inputs: LayoutInput) -> LayoutOutput {
        if inputs.run_mode == RunMode::PerformHiddenLayout {
            return taffy::compute_hidden_layout(self, id);
        }
        taffy::compute_cached_layout(self, id, inputs, |tree, id, inputs| {
            let n = &tree.nodes[usize::from(id)];
            let mut output = match &n.content {
                Content::Boxes if n.taffy.display == ts::Display::Grid => taffy::compute_grid_layout(tree, id, inputs),
                Content::Boxes => taffy::compute_flexbox_layout(tree, id, inputs),
                Content::Text(_) => tree.lines(usize::from(id), inputs),
                Content::Picture(_) => tree.leaf(usize::from(id), inputs, |_, _| Size::ZERO),
                Content::Field(f) => {
                    let (a, d) = inline::metrics(&n.style.text, None, tree.grid);
                    // The label inside a list has a padding of one point.
                    let tall = a + d + if matches!(f, Field::Select(_)) { 2. } else { 0. };
                    let mut out = tree.leaf(usize::from(id), inputs, |_, _| Size { width: 0., height: tall });
                    let base = (out.size.height - a - d) / 2. + a;
                    out.baselines = taffy::Baselines { first: Some(base), last: Some(base) };
                    out
                }
            };
            if inputs.run_mode == RunMode::PerformLayout {
                taffy::compute_oof_layout(tree, id, &mut output);
            }
            let k = tree.grid;
            output.size = output.size.map(|v| sixty_fourths(v, k));
            output
        })
    }
}
impl<A> LayoutContainingBlock for Tree<A> {
    type OofItemStyle<'a>
        = &'a ts::Style<String>
    where
        A: 'a;
    fn get_oof_item_style(&self, id: NodeId) -> Self::OofItemStyle<'_> {
        &self.nodes[usize::from(id)].taffy
    }
    fn clear_hoisted_children(&mut self, id: NodeId) {
        self.nodes[usize::from(id)].hoisted.clear();
    }
    fn add_hoisted_children(&mut self, id: NodeId, list: &[NodeId]) {
        self.nodes[usize::from(id)].hoisted.extend_from_slice(list);
    }
}
impl<A> CacheTree for Tree<A> {
    fn cache_get(&self, id: NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        self.nodes[usize::from(id)].cache.get(input)
    }
    fn cache_store(&mut self, id: NodeId, input: &LayoutInput, output: LayoutOutput) {
        self.nodes[usize::from(id)].cache.store(input, output);
    }
    fn cache_clear(&mut self, id: NodeId) {
        self.nodes[usize::from(id)].cache.clear();
    }
}
impl<A> LayoutFlexboxContainer for Tree<A> {
    type FlexboxContainerStyle<'a>
        = &'a ts::Style<String>
    where
        A: 'a;
    type FlexboxItemStyle<'a>
        = &'a ts::Style<String>
    where
        A: 'a;
    fn get_flexbox_container_style(&self, id: NodeId) -> Self::FlexboxContainerStyle<'_> {
        &self.nodes[usize::from(id)].taffy
    }
    fn get_flexbox_child_style(&self, id: NodeId) -> Self::FlexboxItemStyle<'_> {
        &self.nodes[usize::from(id)].taffy
    }
}
impl<A> LayoutGridContainer for Tree<A> {
    type GridContainerStyle<'a>
        = &'a ts::Style<String>
    where
        A: 'a;
    type GridItemStyle<'a>
        = &'a ts::Style<String>
    where
        A: 'a;
    fn get_grid_container_style(&self, id: NodeId) -> Self::GridContainerStyle<'_> {
        &self.nodes[usize::from(id)].taffy
    }
    fn get_grid_child_style(&self, id: NodeId) -> Self::GridItemStyle<'_> {
        &self.nodes[usize::from(id)].taffy
    }
}

impl<A> Tree<A> {
    fn leaf(&self, index: usize, inputs: LayoutInput, measure: impl FnOnce(Size<Option<f32>>, Size<AvailableSpace>) -> Size<f32>) -> LayoutOutput {
        taffy::compute_leaf_layout(inputs, &&self.nodes[index].taffy, |_, _| 0., measure)
    }
    fn lines(&mut self, index: usize, inputs: LayoutInput) -> LayoutOutput {
        let n = &self.nodes[index];
        let Content::Text(items) = &n.content else { unreachable!() };
        let s = &n.style;
        let mut lines = Vec::new();
        let mut output = self.leaf(index, inputs, |_, space| {
            // A known width counts the padding. The space is without it.
            let limit = match space.width {
                AvailableSpace::Definite(w) => w,
                AvailableSpace::MinContent => 0.,
                AvailableSpace::MaxContent => f32::INFINITY,
            };
            lines = inline::lines(items, &s.text, s.wrap, limit, self.grid);
            // Widths round up to the 1/64 px grid of the browser's layout.
            let width = lines.iter().map(|l| l.width).fold(0., f32::max);
            Size { width: (width * self.grid * 64.).ceil() / 64. / self.grid, height: lines.iter().map(|l| l.height).sum() }
        });
        let top = s.padding[0] + s.border[0];
        output.baselines = taffy::Baselines { first: lines.first().map(|l| top + l.baseline), last: lines.last().map(|l| top + l.baseline) };
        if inputs.run_mode == RunMode::PerformLayout {
            let around = s.padding[1] + s.border[1] + s.padding[3] + s.border[3];
            inline::aligned(&mut lines, s.text_align, output.size.width - around);
            self.nodes[index].lines = lines;
        }
        output
    }
}
