//! Boxes: generation from styled elements and placement. Flex, grid and
//! block formatting come from taffy, lines of text from inline.rs.
use super::{
    css::Pseudo,
    dom::{Dom, Id, Kind},
    inline::{self, Atom, Builder, Flow, Item, Line, Piece},
    style::{Align, Calc, Display, Length, Overflow, Place, Position, Style, Track},
};
use std::{collections::HashMap, rc::Rc};
use taffy::{
    AvailableSpace, BlockContext, CacheTree, CalcHandle, Layout, LayoutBlockContainer,
    LayoutContainingBlock, LayoutFlexboxContainer, LayoutGridContainer, LayoutInput, LayoutOutput,
    LayoutPartialTree, NodeId, RunMode, TraversePartialTree, TraverseTree,
    geometry::{Line as Pair, Point, Rect as Sides, Size},
    prelude::{FromFr, TaffyAuto, TaffyMaxContent, TaffyMinContent},
    style::{self as ts, Dimension, GridPlacement, LengthPercentage, LengthPercentageAuto},
};

pub type Styles = HashMap<(Id, Pseudo), Rc<Style>>;

#[derive(Debug)]
pub enum Content {
    Flow,
    Flex,
    Grid,
    Inline(Vec<Item>),
    /// Natural size of an image, canvas or drawing.
    Replaced([Option<f32>; 2]),
    /// A control which measures one line of text.
    Control(f32),
}

pub struct Box_ {
    pub source: Option<(Id, Pseudo)>,
    pub style: Rc<Style>,
    pub content: Content,
    pub children: Vec<usize>,
    pub layout: Layout,
    pub lines: Vec<Line>,
    /// Out-of-flow boxes placed relative to this one.
    pub hoisted: Vec<NodeId>,
    taffy: Rc<ts::Style<String>>,
    cache: taffy::tree::Cache,
}
impl Box_ {
    pub fn content_box(&self) -> [f32; 4] {
        let l = &self.layout;
        let (x, y) = (l.border.left + l.padding.left, l.border.top + l.padding.top);
        [
            x,
            y,
            (l.size.width - x - l.border.right - l.padding.right).max(0.),
            (l.size.height - y - l.border.bottom - l.padding.bottom).max(0.),
        ]
    }
    pub fn size(&self) -> (f32, f32) {
        (self.layout.size.width, self.layout.size.height)
    }
}

#[derive(Default)]
pub struct Tree {
    pub boxes: Vec<Box_>,
    /// Keeps the expressions behind taffy's calc pointers alive.
    calcs: Vec<Rc<Calc>>,
    pub by_node: HashMap<(Id, Pseudo), usize>,
}

/// What box generation needs to know about elements outside the styles.
pub trait Natural {
    fn size(&self, dom: &Dom, id: Id) -> [Option<f32>; 2];
}

impl Tree {
    pub fn build(dom: &Dom, styles: &Styles, natural: &dyn Natural) -> Self {
        let mut tree = Self::default();
        let root = &styles[&(dom.root, Pseudo::None)];
        Maker { dom, styles, natural, tree: &mut tree }.element(dom.root, Pseudo::None, root, false);
        tree
    }
    pub fn place(&mut self, width: f32, height: f32) {
        let space = Size {
            width: AvailableSpace::Definite(width),
            height: AvailableSpace::Definite(height),
        };
        for b in &mut self.boxes {
            b.cache.clear();
            b.hoisted.clear();
        }
        // The last box is the root: children are created first.
        let root = NodeId::from(self.boxes.len() - 1);
        taffy::compute_root_layout(self, root, space);
    }
    pub fn root(&self) -> usize {
        self.boxes.len() - 1
    }

    fn handle(&mut self, c: Calc) -> CalcHandle {
        let c = Rc::new(c);
        let h = CalcHandle::from_ptr(Rc::as_ptr(&c).cast());
        self.calcs.push(c);
        h
    }
    fn part(&mut self, l: &Length) -> LengthPercentage {
        match l {
            Length::Value(px, 0.) => LengthPercentage::length(*px),
            Length::Value(0., p) => LengthPercentage::percent(*p),
            Length::Value(px, p) => LengthPercentage::calc(self.handle(Calc::Value(*px, *p))),
            Length::Calc(c) => {
                let c = (**c).clone();
                LengthPercentage::calc(self.handle(c))
            }
            _ => LengthPercentage::length(0.),
        }
    }
    fn auto(&mut self, l: &Length) -> LengthPercentageAuto {
        match l {
            Length::Auto | Length::None => LengthPercentageAuto::auto(),
            _ => self.part(l).into(),
        }
    }
    fn dimension(&mut self, l: &Length) -> Dimension {
        match l {
            Length::Auto | Length::None => Dimension::auto(),
            Length::MinContent => Dimension::min_content(),
            Length::MaxContent => Dimension::max_content(),
            Length::FitContent => Dimension::fit_content(),
            _ => self.part(l).into(),
        }
    }
    fn track(&mut self, t: &Track) -> ts::TrackSizingFunction {
        fn max(tree: &mut Tree, t: &Track) -> ts::MaxTrackSizingFunction {
            match t {
                Track::Fraction(f) => ts::MaxTrackSizingFunction::from_fr(*f),
                Track::Size(Length::Auto) => ts::MaxTrackSizingFunction::AUTO,
                Track::Size(Length::MinContent) => ts::MaxTrackSizingFunction::MIN_CONTENT,
                Track::Size(Length::MaxContent) => ts::MaxTrackSizingFunction::MAX_CONTENT,
                Track::Size(l) => tree.part(l).into(),
                Track::MinMax(_, t) => max(tree, t),
            }
        }
        let min = match t {
            Track::Fraction(_) | Track::Size(Length::Auto) => ts::MinTrackSizingFunction::AUTO,
            Track::Size(Length::MinContent) => ts::MinTrackSizingFunction::MIN_CONTENT,
            Track::Size(Length::MaxContent) => ts::MinTrackSizingFunction::MAX_CONTENT,
            Track::Size(l) | Track::MinMax(l, _) => self.part(l).into(),
        };
        let max = max(self, t);
        taffy::geometry::MinMax { min, max }
    }

    fn convert(&mut self, s: &Style, content: &Content) -> ts::Style<String> {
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
            Align::Stretch => ts::AlignContent::STRETCH,
            Align::Between => ts::AlignContent::SPACE_BETWEEN,
            Align::Around => ts::AlignContent::SPACE_AROUND,
            Align::Evenly => ts::AlignContent::SPACE_EVENLY,
            _ => ts::AlignContent::NORMAL,
        };
        let own = |a: Align| (a != Align::Auto).then(|| items(a));
        let spot = |p: Place| match p {
            Place::Auto => GridPlacement::Auto,
            Place::Line(n) => GridPlacement::Line(n.into()),
            Place::Span(n) => GridPlacement::Span(n),
        };
        let clip = |o: Overflow| match o {
            Overflow::Visible => ts::Overflow::Visible,
            Overflow::Hidden => ts::Overflow::Hidden,
            Overflow::Scroll => ts::Overflow::Scroll,
        };
        let lines = |t: &Track, tree: &mut Self| ts::GridTemplateComponent::Single(tree.track(t));
        let contained = !s.transform.is_empty() || s.backdrop_blur > 0. || !s.drop_shadows.is_empty() || s.brightness != 1. || s.container;
        let replaced = matches!(content, Content::Replaced(_));
        let sized = s.size.iter().all(|l| !matches!(l, Length::Auto));
        let aspect = s.aspect.or(match content {
            _ if sized => None,
            Content::Replaced([Some(w), Some(h)]) if *h > 0. => Some(w / h),
            _ => None,
        });
        // Insets have no effect on static boxes, also when they contain others.
        let inset = if s.position == Position::Static { [Length::Auto, Length::Auto, Length::Auto, Length::Auto] } else { s.inset.clone() };
        let [top, right, bottom, left] = inset.map(|l| self.auto(&l));
        let margin = s.margin.clone().map(|l| self.auto(&l));
        let padding = s.padding.clone().map(|l| self.part(&l));
        let border = s.border.map(LengthPercentage::length);
        let size = s.size.clone().map(|l| self.dimension(&l));
        let min = s.min.clone().map(|l| self.auto(&l));
        let max = s.max.clone().map(|l| self.auto(&l));
        let gap = s.gap.clone().map(|l| self.part(&l));
        ts::Style {
            display: match content {
                Content::Flex => ts::Display::Flex,
                Content::Grid => ts::Display::Grid,
                // Containers inside flex or grid start their own context.
                _ if s.overflow[0] != Overflow::Visible => ts::Display::FlowRoot,
                _ => ts::Display::Block,
            },
            item_is_replaced: replaced,
            box_sizing: if s.content_box { ts::BoxSizing::ContentBox } else { ts::BoxSizing::BorderBox },
            overflow: Point { x: clip(s.overflow[0]), y: clip(s.overflow[1]) },
            scrollbar_width: 0.,
            float: if s.float_right { ts::Float::Right } else { ts::Float::None },
            position: match s.position {
                Position::Static if contained => ts::Position::Relative,
                Position::Static => ts::Position::Static,
                Position::Relative => ts::Position::Relative,
                Position::Absolute => ts::Position::Absolute,
                Position::Fixed => ts::Position::Fixed,
                Position::Sticky => ts::Position::Sticky,
            },
            inset: Sides { left, right, top, bottom },
            size: Size { width: size[0], height: size[1] },
            min_size: Size { width: min[0], height: min[1] },
            max_size: Size { width: max[0], height: max[1] },
            aspect_ratio: aspect,
            margin: Sides { top: margin[0], right: margin[1], bottom: margin[2], left: margin[3] },
            padding: Sides { top: padding[0], right: padding[1], bottom: padding[2], left: padding[3] },
            border: Sides { top: border[0], right: border[1], bottom: border[2], left: border[3] },
            align_items: items(s.align_items),
            align_self: own(s.align_self),
            justify_items: items(s.justify_items),
            justify_self: own(s.justify_self),
            align_content: spread(s.align_content),
            justify_content: spread(s.justify_content),
            gap: Size { width: gap[0], height: gap[1] },
            flex_direction: match (s.flex_column, s.flex_reverse) {
                (false, false) => ts::FlexDirection::Row,
                (false, true) => ts::FlexDirection::RowReverse,
                (true, false) => ts::FlexDirection::Column,
                (true, true) => ts::FlexDirection::ColumnReverse,
            },
            flex_wrap: if s.flex_wrap { ts::FlexWrap::Wrap } else { ts::FlexWrap::NoWrap },
            flex_basis: self.dimension(&s.basis),
            flex_grow: s.grow,
            flex_shrink: s.shrink,
            grid_template_columns: s.columns.iter().map(|t| lines(t, self)).collect(),
            grid_template_rows: s.rows.iter().map(|t| lines(t, self)).collect(),
            grid_auto_flow: if s.column_flow { ts::GridAutoFlow::Column } else { ts::GridAutoFlow::Row },
            grid_auto_columns: s.auto_columns.iter().map(|t| self.track(t)).collect(),
            grid_column: Pair { start: spot(s.column[0]), end: spot(s.column[1]) },
            grid_row: Pair { start: spot(s.row[0]), end: spot(s.row[1]) },
            ..ts::Style::DEFAULT
        }
    }

    fn restyle(&mut self, index: usize, style: Style) {
        let content = std::mem::replace(&mut self.boxes[index].content, Content::Flow);
        self.boxes[index].taffy = Rc::new(self.convert(&style, &content));
        self.boxes[index].content = content;
        self.boxes[index].style = Rc::new(style);
    }
    fn push(&mut self, source: Option<(Id, Pseudo)>, style: Rc<Style>, content: Content, children: Vec<usize>) -> usize {
        let taffy = Rc::new(self.convert(&style, &content));
        self.boxes.push(Box_ {
            source,
            style,
            content,
            children,
            layout: Layout::new(),
            lines: Vec::new(),
            hoisted: Vec::new(),
            taffy,
            cache: Default::default(),
        });
        let index = self.boxes.len() - 1;
        if let Some(s) = source {
            self.by_node.insert(s, index);
        }
        index
    }
}

struct Maker<'a> {
    dom: &'a Dom,
    styles: &'a Styles,
    natural: &'a dyn Natural,
    tree: &'a mut Tree,
}

enum Child<'a> {
    Text(Id, &'a str),
    Element(Id, Pseudo, &'a Rc<Style>),
}

impl<'a> Maker<'a> {
    fn list(&self, id: Id, pseudo: Pseudo) -> Vec<Child<'a>> {
        let mut out = Vec::new();
        if pseudo != Pseudo::None {
            return out;
        }
        let part = |p| self.styles.get(&(id, p)).map(|s| Child::Element(id, p, s));
        out.extend(part(Pseudo::Before));
        for &c in self.dom.children(id) {
            match &self.dom.node(c).kind {
                Kind::Text(t) => out.push(Child::Text(c, t)),
                Kind::Element(_) => {
                    if let Some(s) = self.styles.get(&(c, Pseudo::None))
                        && s.display != Display::None
                    {
                        out.push(Child::Element(c, Pseudo::None, s));
                    }
                }
            }
        }
        out.extend(part(Pseudo::After));
        out
    }
    fn holds_blocks(&self, id: Id) -> bool {
        self.list(id, Pseudo::None).iter().any(|c| match c {
            Child::Text(..) => false,
            Child::Element(c, p, s) => {
                !s.absolute() && (!s.display.inline_level() || s.display == Display::Inline && *p == Pseudo::None && !self.replaced(*c) && self.holds_blocks(*c))
            }
        })
    }
    fn replaced(&self, id: Id) -> bool {
        match self.dom.tag(id) {
            "svg" | "canvas" | "img" | "select" => true,
            // A restyled check box is an ordinary box with its ::before.
            "input" => !self.styles.get(&(id, Pseudo::None)).is_some_and(|s| s.plain_control),
            _ => false,
        }
    }

    fn element(&mut self, id: Id, pseudo: Pseudo, style: &'a Rc<Style>, blockify: bool) -> usize {
        let display = if blockify || style.absolute() || style.float_right { style.display.blockified() } else { style.display };
        let source = Some((id, pseudo));
        if pseudo == Pseudo::None && self.replaced(id) {
            let content = match self.dom.tag(id) {
                "select" | "input" => Content::Control(self.control_width(id, style)),
                _ => Content::Replaced(self.natural.size(self.dom, id)),
            };
            return self.tree.push(source, style.clone(), content, Vec::new());
        }
        if matches!(display, Display::Flex | Display::InlineFlex | Display::Grid | Display::InlineGrid) {
            let content = if matches!(display, Display::Flex | Display::InlineFlex) { Content::Flex } else { Content::Grid };
            let mut ordered: Vec<(i32, usize)> = Vec::new();
            for c in self.contents(id, pseudo, style) {
                match c {
                    Child::Text(node, t) => {
                        let mut b = Builder::default();
                        b.text(node, &anonymous(style), t);
                        if !b.blank() {
                            ordered.push((0, self.tree.push(None, anonymous(style), Content::Inline(b.items), Vec::new())));
                        }
                    }
                    Child::Element(c, p, s) => {
                        let index = match s.area.as_ref().and_then(|n| style.areas.iter().find(|a| a.0 == *n)) {
                            Some((_, [r0, c0, r1, c1])) => {
                                let index = self.element(c, p, s, true);
                                let mut placed = (*self.tree.boxes[index].style).clone();
                                placed.row = [Place::Line(*r0), Place::Line(*r1)];
                                placed.column = [Place::Line(*c0), Place::Line(*c1)];
                                self.tree.restyle(index, placed);
                                index
                            }
                            None => self.element(c, p, s, true),
                        };
                        ordered.push((s.order, index));
                    }
                }
            }
            ordered.sort_by_key(|c| c.0);
            return self.tree.push(source, style.clone(), content, ordered.into_iter().map(|c| c.1).collect());
        }
        let (content, children) = self.flow(id, pseudo, style);
        if pseudo == Pseudo::None && self.dom.tag(id) == "button" {
            // Buttons centre their content vertically.
            let inner = self.tree.push(None, anonymous(style), content, children);
            let mut outer = (**style).clone();
            outer.flex_column = true;
            outer.justify_content = Align::Center;
            return self.tree.push(source, Rc::new(outer), Content::Flex, vec![inner]);
        }
        self.tree.push(source, style.clone(), content, children)
    }
    fn contents(&self, id: Id, pseudo: Pseudo, style: &'a Rc<Style>) -> Vec<Child<'a>> {
        if pseudo == Pseudo::None {
            return self.list(id, pseudo);
        }
        match &style.content {
            Some(t) if !t.is_empty() => vec![Child::Text(id, t)],
            _ => Vec::new(),
        }
    }

    fn control_width(&self, id: Id, style: &Style) -> f32 {
        if self.dom.tag(id) != "select" {
            return 0.;
        }
        let spec = style.spec();
        self.dom
            .elements(id)
            .map(|o| crate::canvas::font::shape(&spec, &self.dom.content(o)).width())
            .fold(0., f32::max)
            + 20.
    }

    /// Children of a block container: blocks, or lines, or both.
    fn flow(&mut self, id: Id, pseudo: Pseudo, style: &'a Rc<Style>) -> (Content, Vec<usize>) {
        let mut children = Vec::new();
        let mut run = Builder::default();
        let mut blocks = false;
        for c in self.contents(id, pseudo, style) {
            match c {
                Child::Text(node, t) => run.text(node, style, t),
                Child::Element(c, p, s) => {
                    if s.absolute() || s.float_right {
                        // Belongs in front of the line it occurs on.
                        children.push(self.element(c, p, s, true));
                        blocks = true;
                    } else if s.display.inline_level() && !(s.display == Display::Inline && !self.replaced(c) && p == Pseudo::None && self.holds_blocks(c)) {
                        self.inline(c, p, s, &mut run);
                    } else {
                        self.finish(&mut run, style, &mut children);
                        blocks = true;
                        children.push(self.element(c, p, s, true));
                    }
                }
            }
        }
        if !blocks && !run.blank() {
            return (Content::Inline(run.items), Vec::new());
        }
        self.finish(&mut run, style, &mut children);
        (Content::Flow, children)
    }
    fn finish(&mut self, run: &mut Builder, style: &Rc<Style>, children: &mut Vec<usize>) {
        let run = std::mem::take(run);
        if !run.blank() {
            children.push(self.tree.push(None, anonymous(style), Content::Inline(run.items), Vec::new()));
        }
    }
    fn inline(&mut self, id: Id, pseudo: Pseudo, style: &'a Rc<Style>, run: &mut Builder) {
        if pseudo == Pseudo::None && self.dom.tag(id) == "br" {
            return run.line_break();
        }
        if style.display != Display::Inline || pseudo == Pseudo::None && self.replaced(id) {
            let index = self.element(id, pseudo, style, false);
            return run.atomic(index);
        }
        let at = run.items.len();
        run.items.push(Item::Open { node: id, style: style.clone() });
        for c in self.contents(id, pseudo, style) {
            match c {
                Child::Text(node, t) => run.text(node, style, t),
                Child::Element(c, p, s) if !s.absolute() => self.inline(c, p, s, run),
                Child::Element(..) => (),
            }
        }
        let _ = at;
        run.items.push(Item::Close);
    }
}

/// Text properties only, for a box without an element.
fn anonymous(style: &Rc<Style>) -> Rc<Style> {
    let mut s = Style::under(&style.text);
    s.display = Display::Block;
    s.ellipsis = style.ellipsis;
    Rc::new(s)
}

impl TraversePartialTree for Tree {
    type ChildIter<'a> = std::iter::Map<std::slice::Iter<'a, usize>, fn(&usize) -> NodeId>;
    fn child_ids(&self, id: NodeId) -> Self::ChildIter<'_> {
        self.boxes[usize::from(id)].children.iter().map(|&c| NodeId::from(c))
    }
    fn child_count(&self, id: NodeId) -> usize {
        self.boxes[usize::from(id)].children.len()
    }
    fn get_child_id(&self, id: NodeId, i: usize) -> NodeId {
        NodeId::from(self.boxes[usize::from(id)].children[i])
    }
}
impl TraverseTree for Tree {}

fn resolve(value: CalcHandle, basis: f32) -> f32 {
    // Pointers come from Tree::handle and live as long as the tree.
    unsafe { &*value.ptr().cast::<Calc>() }.resolve(basis)
}

impl LayoutPartialTree for Tree {
    type CoreContainerStyle<'a> = &'a ts::Style<String>;
    type CustomIdent = String;
    fn get_core_container_style(&self, id: NodeId) -> Self::CoreContainerStyle<'_> {
        &self.boxes[usize::from(id)].taffy
    }
    fn resolve_calc_value(&self, value: CalcHandle, basis: f32) -> f32 {
        resolve(value, basis)
    }
    fn set_unrounded_layout(&mut self, id: NodeId, layout: &Layout) {
        self.boxes[usize::from(id)].layout = *layout;
    }
    fn compute_child_layout(&mut self, id: NodeId, inputs: LayoutInput) -> LayoutOutput {
        self.compute(id, inputs, None)
    }
}
impl LayoutContainingBlock for Tree {
    type OofItemStyle<'a> = &'a ts::Style<String>;
    fn get_oof_item_style(&self, id: NodeId) -> Self::OofItemStyle<'_> {
        &self.boxes[usize::from(id)].taffy
    }
    fn clear_hoisted_children(&mut self, id: NodeId) {
        self.boxes[usize::from(id)].hoisted.clear();
    }
    fn add_hoisted_children(&mut self, id: NodeId, list: &[NodeId]) {
        self.boxes[usize::from(id)].hoisted.extend_from_slice(list);
    }
}
impl CacheTree for Tree {
    fn cache_get(&self, id: NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        self.boxes[usize::from(id)].cache.get(input)
    }
    fn cache_store(&mut self, id: NodeId, input: &LayoutInput, output: LayoutOutput) {
        self.boxes[usize::from(id)].cache.store(input, output);
    }
    fn cache_clear(&mut self, id: NodeId) {
        self.boxes[usize::from(id)].cache.clear();
    }
}
impl LayoutFlexboxContainer for Tree {
    type FlexboxContainerStyle<'a> = &'a ts::Style<String>;
    type FlexboxItemStyle<'a> = &'a ts::Style<String>;
    fn get_flexbox_container_style(&self, id: NodeId) -> Self::FlexboxContainerStyle<'_> {
        &self.boxes[usize::from(id)].taffy
    }
    fn get_flexbox_child_style(&self, id: NodeId) -> Self::FlexboxItemStyle<'_> {
        &self.boxes[usize::from(id)].taffy
    }
}
impl LayoutGridContainer for Tree {
    type GridContainerStyle<'a> = &'a ts::Style<String>;
    type GridItemStyle<'a> = &'a ts::Style<String>;
    fn get_grid_container_style(&self, id: NodeId) -> Self::GridContainerStyle<'_> {
        &self.boxes[usize::from(id)].taffy
    }
    fn get_grid_child_style(&self, id: NodeId) -> Self::GridItemStyle<'_> {
        &self.boxes[usize::from(id)].taffy
    }
}
impl LayoutBlockContainer for Tree {
    type BlockContainerStyle<'a> = &'a ts::Style<String>;
    type BlockItemStyle<'a> = &'a ts::Style<String>;
    fn get_block_container_style(&self, id: NodeId) -> Self::BlockContainerStyle<'_> {
        &self.boxes[usize::from(id)].taffy
    }
    fn get_block_child_style(&self, id: NodeId) -> Self::BlockItemStyle<'_> {
        &self.boxes[usize::from(id)].taffy
    }
    fn compute_block_child_layout(&mut self, id: NodeId, inputs: LayoutInput, context: Option<&mut BlockContext<'_>>) -> LayoutOutput {
        self.compute(id, inputs, context)
    }
}

impl Tree {
    fn compute(&mut self, id: NodeId, inputs: LayoutInput, context: Option<&mut BlockContext<'_>>) -> LayoutOutput {
        if inputs.run_mode == RunMode::PerformHiddenLayout {
            return taffy::compute_hidden_layout(self, id);
        }
        taffy::compute_cached_layout(self, id, inputs, |tree, id, inputs| {
            let index = usize::from(id);
            let mut output = match &tree.boxes[index].content {
                Content::Flow if tree.boxes[index].style.container => tree.contained(id, inputs),
                Content::Flow => taffy::compute_block_layout(tree, id, inputs, context),
                Content::Flex => {
                    if tree.boxes[index].style.container {
                        tree.contained(id, inputs)
                    } else {
                        taffy::compute_flexbox_layout(tree, id, inputs)
                    }
                }
                Content::Grid => taffy::compute_grid_layout(tree, id, inputs),
                Content::Inline(_) => tree.text(index, inputs),
                Content::Replaced(size) => {
                    let size = *size;
                    tree.leaf(index, inputs, move |known, _| {
                        let (w, h) = (size[0], size[1]);
                        let ratio = w.zip(h).filter(|r| r.1 > 0.).map(|(w, h)| w / h);
                        match (known.width, known.height) {
                            (Some(w), Some(h)) => Size { width: w, height: h },
                            (Some(w), None) => Size { width: w, height: ratio.map_or(h.unwrap_or(150.), |r| w / r) },
                            (None, Some(v)) => Size { width: ratio.map_or(w.unwrap_or(300.), |r| v * r), height: v },
                            _ => Size { width: w.unwrap_or(300.), height: h.unwrap_or(150.) },
                        }
                    })
                }
                Content::Control(width) => {
                    let width = *width;
                    let style = tree.boxes[index].style.clone();
                    let (a, d) = inline::metrics(&style, None);
                    // The label inside a select has a padding of one pixel.
                    let pad = if width > 0. { 2. } else { 0. };
                    let mut out = tree.leaf(index, inputs, |_, _| Size { width, height: a + d + pad });
                    let pad = (out.size.height - a - d) / 2.;
                    out.baselines = taffy::Baselines { first: Some(pad + a), last: Some(pad + a) };
                    out
                }
            };
            if inputs.run_mode == RunMode::PerformLayout {
                taffy::compute_oof_layout(tree, id, &mut output);
            }
            output
        })
    }

    /// `container-type: inline-size`: the content does not affect the width.
    fn contained(&mut self, id: NodeId, mut inputs: LayoutInput) -> LayoutOutput {
        if inputs.known_dimensions.width.is_none() {
            let width = match inputs.available_space.width {
                AvailableSpace::Definite(w) if inputs.run_mode == RunMode::PerformLayout => w,
                _ => 0.,
            };
            inputs.known_dimensions.width = Some(width);
        }
        if matches!(self.boxes[usize::from(id)].content, Content::Flex) {
            taffy::compute_flexbox_layout(self, id, inputs)
        } else {
            taffy::compute_block_layout(self, id, inputs, None)
        }
    }

    fn leaf(&self, index: usize, inputs: LayoutInput, measure: impl FnOnce(Size<Option<f32>>, Size<AvailableSpace>) -> Size<f32>) -> LayoutOutput {
        let style = self.boxes[index].taffy.clone();
        taffy::compute_leaf_layout(inputs, &&*style, resolve, measure)
    }

    fn text(&mut self, index: usize, inputs: LayoutInput) -> LayoutOutput {
        // Size the inline blocks first, as wide as they like.
        let Content::Inline(items) = std::mem::replace(&mut self.boxes[index].content, Content::Flow) else {
            unreachable!()
        };
        let mut atoms: HashMap<usize, Atom> = HashMap::new();
        for item in &items {
            if let Item::Atomic(i) = item {
                let child = NodeId::from(*i);
                let free = Size { width: AvailableSpace::MaxContent, height: AvailableSpace::MaxContent };
                let out = self.compute(
                    child,
                    LayoutInput {
                        run_mode: inputs.run_mode,
                        sizing_mode: taffy::SizingMode::InherentSize,
                        axis: taffy::RequestedAxis::Both,
                        known_dimensions: Size::NONE,
                        known_dimensions_are_definite: Size { width: true, height: true },
                        parent_size: Size { width: inputs.known_dimensions.width.or(inputs.available_space.width.into_option()), height: None },
                        available_space: free,
                        vertical_margins_are_collapsible: Pair::FALSE,
                    },
                    None,
                );
                let b = &mut self.boxes[*i];
                let m = b.style.margin.clone().map(|m| m.resolve(0.));
                let hidden = b.style.overflow[1] != Overflow::Visible;
                let base = out.baselines.last.or(out.baselines.first).filter(|_| !hidden).unwrap_or(out.size.height + m[2]);
                if inputs.run_mode == RunMode::PerformLayout {
                    b.layout.size = out.size;
                    b.layout.scrollable_overflow_rect = out.scrollable_overflow_rect;
                    b.layout.margin = Sides { top: m[0], right: m[1], bottom: m[2], left: m[3] };
                    b.layout.padding = Sides { top: b.style.padding[0].resolve(0.), right: b.style.padding[1].resolve(0.), bottom: b.style.padding[2].resolve(0.), left: b.style.padding[3].resolve(0.) };
                    b.layout.border = Sides { top: b.style.border[0], right: b.style.border[1], bottom: b.style.border[2], left: b.style.border[3] };
                }
                atoms.insert(*i, Atom { width: out.size.width + m[1] + m[3], height: out.size.height + m[0] + m[2], baseline: m[0] + base });
            }
        }
        let style = self.boxes[index].style.clone();
        let flow = Flow { items: &items, atoms: &|i| atoms[&i], style: &style };
        let mut lines = Vec::new();
        let mut output = self.leaf(index, inputs, |known, space| {
            let limit = known.width.unwrap_or(match space.width {
                AvailableSpace::Definite(w) => w,
                AvailableSpace::MinContent => 0.,
                AvailableSpace::MaxContent => f32::INFINITY,
            });
            lines = flow.lines(limit);
            Size {
                width: ceil(lines.iter().map(|l| l.width).fold(0., f32::max)),
                height: lines.iter().map(|l| l.height).sum(),
            }
        });
        let t = self.boxes[index].taffy.clone();
        let basis = inputs.parent_size.width.unwrap_or(0.);
        let side = |l: LengthPercentage| match l.expand() {
            ts::ExpandedLengthPercentage::Length(v) => v,
            ts::ExpandedLengthPercentage::Percent(v) => v * basis,
            ts::ExpandedLengthPercentage::Calc(c) => resolve(c, basis),
        };
        let top = side(t.padding.top) + side(t.border.top);
        output.baselines = taffy::Baselines {
            first: lines.first().map(|l| top + l.baseline),
            last: lines.last().map(|l| top + l.baseline),
        };
        if inputs.run_mode == RunMode::PerformLayout {
            let left = side(t.padding.left) + side(t.border.left);
            let width = output.size.width - left - side(t.padding.right) - side(t.border.right);
            inline::aligned(&mut lines, style.text.align, width);
            for line in &lines {
                for f in &line.fragments {
                    if let Piece::Atomic(i) = f.piece {
                        let m = self.boxes[i].layout.margin;
                        self.boxes[i].layout.location = Point {
                            x: left + f.x + m.left,
                            y: top + line.baseline - atoms[&i].baseline + m.top,
                        };
                    }
                }
            }
            self.boxes[index].lines = lines;
        }
        self.boxes[index].content = Content::Inline(items);
        output
    }
}

/// Text widths round up to the 1/64 px grid of the browser's layout.
fn ceil(v: f32) -> f32 {
    (v * 64.).ceil() / 64.
}
