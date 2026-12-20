//! A frame under construction: the tree, and how controls look under the
//! pointer.
use super::{
    layout::{Field, Picture, Shape, Span, Stroke, Tree},
    motion::Motion,
    style::{BLOCK, Family, Shadow, Style, Type, WHITE},
};
use crate::{canvas::color::{Color, css}, icons::Icon};
use std::{cell::RefCell, collections::HashMap, hash::Hash, rc::Rc};

/// Where the pointer and the keyboard are. Kept between frames.
pub struct Hands<A> {
    pub over: Option<A>,
    pub held: Option<A>,
    /// Chosen with the keyboard.
    pub focus: Option<A>,
    /// How many controls which do the same come before that one.
    pub twins: usize,
    /// Those which this tree has so far.
    pub seen: usize,
    motion: Motion<A>,
}
impl<A: Copy + Eq + Hash> Default for Hands<A> {
    fn default() -> Self {
        Self { over: None, held: None, focus: None, twins: 0, seen: 0, motion: Motion::default() }
    }
}
impl<A: Copy + Eq + Hash> Hands<A> {
    /// Colours change within a moment, or at once.
    pub fn animate(&mut self, on: bool) {
        self.motion.enabled = on;
    }
    /// Returns whether the next frame looks different.
    pub fn step(&mut self, seconds: f32) -> bool {
        self.motion.step(seconds)
    }
    /// Once for each new tree.
    pub fn tint(&mut self, tree: &mut Tree<A>) {
        self.motion.tint(tree);
    }
}

pub struct Ui<'a, A> {
    pub tree: Tree<A>,
    pub hands: &'a mut Hands<A>,
    /// Pixels per point.
    pub scale: f32,
    /// The next control is chosen or switched on.
    on: bool,
}
impl<'a, A: Copy + Eq + Hash> Ui<'a, A> {
    pub fn new(root: Style, hands: &'a mut Hands<A>, scale: f32) -> Self {
        let mut tree = Tree::new(root);
        tree.grid = scale;
        Self { tree, hands, scale, on: false }
    }
    pub fn add(&mut self, style: Style, fill: impl FnOnce(&mut Self)) -> usize {
        let index = self.tree.enter(style);
        fill(self);
        self.tree.leave(index);
        index
    }
    pub fn text(&mut self, style: Style, text: &str) -> usize {
        self.tree.text(style, text)
    }
    /// Text in a box of its own without any other style.
    pub fn say(&mut self, t: Type, text: &str) -> usize {
        self.tree.text(BLOCK.text(t), text)
    }
    pub fn rich(&mut self, style: Style, spans: &[Span]) -> usize {
        self.tree.rich(style, spans)
    }
    pub fn picture(&mut self, style: Style, picture: Picture) -> usize {
        self.tree.picture(style, picture)
    }
    pub fn field(&mut self, action: A, style: Style, field: Field) -> usize {
        let style = self.outlined(action, style);
        self.tree.field(action, style, field)
    }
    pub fn icon(&mut self, icon: Icon, size: f32, color: Color) -> usize {
        self.icon_in(BLOCK, icon, size, color)
    }
    pub fn icon_in(&mut self, style: Style, icon: Icon, size: f32, color: Color) -> usize {
        self.tree.picture(style.square(size).fixed(), drawing(icon, color))
    }

    /// 1 for a control under the pointer, otherwise 0. `Hands::tint` makes
    /// the change soft.
    pub fn over(&mut self, action: A) -> f32 {
        f32::from(u8::from(self.hands.over == Some(action)))
    }
    pub fn fade(&mut self, action: A, from: Color, to: Color) -> Color {
        let t = self.over(action);
        if t == 0. { from } else { from.mix(to, t) }
    }
    fn outlined(&mut self, action: A, mut style: Style) -> Style {
        if self.hands.focus == Some(action) {
            // The line which is chosen keeps its own.
            if self.hands.seen == self.hands.twins && style.outline.is_none() {
                style.outline = Some((2., 2., css("#ffbd55")));
            }
            self.hands.seen += 1;
        }
        style
    }
    /// For assistive technology: the control which follows is chosen or
    /// switched on.
    pub fn on(&mut self, on: bool) -> &mut Self {
        self.on = on;
        self
    }
    /// A button. It gives way a little while it is held.
    pub fn control(&mut self, action: A, enabled: bool, style: Style, fill: impl FnOnce(&mut Self)) -> usize {
        let held = enabled && self.hands.held == Some(action) && self.hands.over == Some(action);
        let deep = self.hands.motion.amount(action, held);
        let mut style = self.outlined(action, style);
        style.scale *= 1. - 0.03 * deep;
        let on = std::mem::take(&mut self.on);
        let index = self.add(style, fill);
        self.tree.nodes[index].on = on;
        self.tree.nodes[index].action = Some(action);
        self.tree.nodes[index].enabled = enabled;
        self.tree.nodes[index].button = true;
        index
    }
    /// Covers what lies below for the pointer.
    pub fn solid(&mut self, action: A, style: Style, fill: impl FnOnce(&mut Self)) -> usize {
        let index = self.add(style, fill);
        self.tree.nodes[index].action = Some(action);
        index
    }
    /// Borders cover whole pixels, also in the layout.
    pub fn line(&self, width: f32) -> f32 {
        (width * self.scale).floor().max(1.) / self.scale
    }
}

pub fn drawing(icon: Icon, color: Color) -> Picture {
    type Paths = Rc<[Rc<crate::canvas::surface::Path>]>;
    type Key = (Icon, [u32; 4]);
    thread_local! {
        static PATHS: RefCell<HashMap<Icon, Paths>> = RefCell::default();
        static DONE: RefCell<HashMap<Key, Rc<[Shape]>>> = RefCell::default();
    }
    let shapes = DONE.with_borrow_mut(|done| {
        // Fading colours would fill it.
        if done.len() > 400 {
            done.clear();
        }
        done.entry((icon, color.0.map(f32::to_bits)))
            .or_insert_with(|| {
                let paths = PATHS.with_borrow_mut(|all| {
                    all.entry(icon).or_insert_with(|| icon.0.iter().map(|d| Rc::new(crate::canvas::svg::path(d))).collect()).clone()
                });
                let stroke = Stroke { color, width: 1.85, dash: Vec::new(), butt: false };
                paths.iter().map(|p| Shape { path: p.clone(), fill: None, stroke: Some(stroke.clone()) }).collect()
            })
            .clone()
    });
    Picture::Drawing { shapes, size: [24.; 2] }
}

/// A frosted panel of the menus. The HUD has its own.
pub const GLASS: Style = Style {
    background: css("#141a23f6"),
    border: [1.; 4],
    border_color: STROKE,
    radius: 16.,
    shadow: [Shadow::drop(12., 40., css("#01060c4a")), Shadow::drop(3., 10., css("#0003"))],
    blur: 18.,
    ..BLOCK
};
pub const STROKE: Color = crate::canvas::color::rgba(180., 202., 229., 0.17);
pub const AMBER: Color = css("#ffae2d");
/// A label like a key of the keyboard.
pub const KEY: Style = Style {
    padding: [0., 5., 0., 5.],
    border: [1.; 4],
    border_color: css("#8793a540"),
    radius: 5.,
    background: css("#d7eaff08"),
    align: super::style::Align::Center,
    justify: super::style::Align::Center,
    min: [super::style::Px(23.), super::style::Auto],
    text: Type { family: Family::Latin, ..Type::new(12., 520., css("#ccd4de")) },
    ..BLOCK
}
.height(23.)
.fixed();
pub const INK: Color = WHITE;
