//! Styles are plain constants. Lengths are points, colours straight sRGB.
use crate::canvas::{
    color::{Color, rgba},
    font::Spec,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    Auto,
    Px(f32),
    /// Fraction of the containing box.
    Part(f32),
    MinContent,
    MaxContent,
    FitContent,
}
pub use Length::{Auto, Part as Pc, Px};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Static,
    Relative,
    Absolute,
    /// Stays inside the visible part of its scroll container.
    Sticky,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Hidden,
    Scroll,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// What the container says, or its default.
    Auto,
    Start,
    End,
    Center,
    Stretch,
    Baseline,
    Between,
    Evenly,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Track {
    Size(Length),
    Fraction(f32),
    /// A fraction which may be narrower than its content.
    Share(f32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Auto,
    Line(i16),
    Span(u16),
}
/// Where a line may end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrap {
    Normal,
    /// Korean words stay whole.
    Words,
    /// Break inside of words which do not fit.
    Anywhere,
    /// Korean words stay whole unless they do not fit a line.
    WordsAnywhere,
    None,
}
impl Wrap {
    pub fn keeps_words(self) -> bool {
        matches!(self, Self::Words | Self::WordsAnywhere)
    }
    pub fn anywhere(self) -> bool {
        matches!(self, Self::Anywhere | Self::WordsAnywhere)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineHeight {
    /// The height the fonts ask for.
    Normal,
    /// Multiple of the size.
    Number(f32),
    Px(f32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Page,
    /// Inter, then Helvetica: the clock of the start screen.
    Latin,
    /// The narrow digits of the speedometer.
    Digits,
    /// Lists which the system would draw.
    System,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub inset: bool,
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}
impl Shadow {
    pub const NONE: Self = Self { inset: false, x: 0., y: 0., blur: 0., spread: 0., color: Color::CLEAR };
    pub const fn drop(y: f32, blur: f32, color: Color) -> Self {
        Self { y, blur, color, ..Self::NONE }
    }
    /// A line of a given width along the inner edge.
    pub const fn rim(spread: f32, color: Color) -> Self {
        Self { inset: true, spread, color, ..Self::NONE }
    }
}

/// How a text looks. Containers do not pass anything on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Type {
    pub family: Family,
    pub size: f32,
    pub weight: f32,
    pub color: Color,
    /// Digits of one width.
    pub tabular: bool,
    pub spacing: f32,
    pub line: LineHeight,
    pub shadow: Shadow,
    pub underline: bool,
}
impl Type {
    pub const fn new(size: f32, weight: f32, color: Color) -> Self {
        // Letters are spaced by 0.005 of the 16 px of the page.
        Self {
            family: Family::Page,
            size,
            weight,
            color,
            tabular: false,
            spacing: 0.08,
            line: LineHeight::Normal,
            shadow: Shadow::NONE,
            underline: false,
        }
    }
    pub const fn color(self, color: Color) -> Self {
        Self { color, ..self }
    }
    pub const fn size(self, size: f32) -> Self {
        Self { size, ..self }
    }
    pub const fn weight(self, weight: f32) -> Self {
        Self { weight, ..self }
    }
    pub const fn tabular(self) -> Self {
        Self { tabular: true, ..self }
    }
    pub const fn spacing(self, spacing: f32) -> Self {
        Self { spacing, ..self }
    }
    pub const fn line(self, n: f32) -> Self {
        Self { line: LineHeight::Number(n), ..self }
    }
    pub fn spec(&self) -> Spec {
        thread_local! {
            static FAMILIES: [std::sync::Arc<[String]>; 4] = [
                &["Inter Variable", "Apple SD Gothic Neo", "Malgun Gothic", "sans-serif"][..],
                &["Inter Variable", "sans-serif"],
                &["Barlow Condensed"],
                &["Apple SD Gothic Neo", "sans-serif"],
            ]
            .map(|list| list.iter().map(|s| s.to_string()).collect());
        }
        let families = FAMILIES.with(|f| f[self.family as usize].clone());
        // Chromium cuts font sizes to hundredths: 11.667 becomes 11.66.
        Spec::new(families, self.weight, false, (self.size * 100. + 0.01).floor() / 100., self.tabular).spaced(f64::from(self.spacing))
    }
}

/// Gradients over the background colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wash {
    None,
    /// Darkens the scene behind the instruments at the top and the bottom.
    Instruments,
    /// Filled part of a bar, then the rest.
    Bar(f32, Color, Color),
    /// Clear at the top.
    Down(Color),
    /// Clear on the left or at the top up to a share of the box.
    Right(f32, Color),
    Low(f32, Color),
    /// Picture of the chosen train on the colour of its line.
    Train(Color),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub position: Position,
    /// Top, right, bottom, left, like all lists of four sides.
    pub inset: [Length; 4],
    pub z: i32,
    pub size: [Length; 2],
    pub min: [Length; 2],
    pub max: [Length; 2],
    pub aspect: Option<f32>,
    pub margin: [Length; 4],
    pub padding: [f32; 4],
    pub border: [f32; 4],
    pub border_color: Color,
    pub radius: f32,
    /// How far around it, up and down and to the sides, it is found by a
    /// pointer as well.
    pub reach: [f32; 2],
    pub background: Color,
    pub wash: Wash,
    /// The first one lies on top.
    pub shadow: [Shadow; 2],
    pub outline: Option<(f32, f32, Color)>,
    pub overflow: Overflow,
    pub opacity: f32,
    /// Moves the box by a share of its size.
    pub shift: [f32; 2],
    pub scale: f32,
    /// Starts on a whole point, like dialogs of the browser.
    pub whole: bool,
    /// Where its top was when it was painted first, in points. The browser
    /// then moved the picture by whole pixels and did not draw it again.
    pub began: Option<f32>,
    /// Stays where it would be if a box around were not `whole`.
    pub unmoved: bool,
    /// Frosted glass over the scene and everything drawn before.
    pub blur: f32,
    pub column: bool,
    pub flex_wrap: bool,
    pub grow: f32,
    pub shrink: f32,
    pub basis: Length,
    /// Between columns, between rows.
    pub gap: [f32; 2],
    pub align: Align,
    pub align_self: Align,
    pub justify: Align,
    pub justify_items: Align,
    pub justify_self: Align,
    pub columns: &'static [Track],
    pub rows: &'static [Track],
    pub at_column: [Place; 2],
    pub at_row: [Place; 2],
    pub text_align: Align,
    pub wrap: Wrap,
    pub ellipsis: bool,
    /// Type of the empty line, and of text put directly into the box.
    pub text: Type,
}

pub const WHITE: Color = Color::WHITE;
/// Ink of the page.
pub const PAPER: Color = WHITE;

pub const BLOCK: Style = Style {
    position: Position::Static,
    inset: [Auto; 4],
    z: 0,
    size: [Auto; 2],
    min: [Auto; 2],
    max: [Auto; 2],
    aspect: None,
    margin: [Px(0.); 4],
    padding: [0.; 4],
    border: [0.; 4],
    border_color: Color::CLEAR,
    radius: 0.,
    reach: [0.; 2],
    background: Color::CLEAR,
    wash: Wash::None,
    shadow: [Shadow::NONE; 2],
    outline: None,
    overflow: Overflow::Visible,
    opacity: 1.,
    shift: [0.; 2],
    scale: 1.,
    whole: false,
    began: None,
    unmoved: false,
    blur: 0.,
    column: false,
    flex_wrap: false,
    grow: 0.,
    shrink: 1.,
    basis: Auto,
    gap: [0.; 2],
    align: Align::Auto,
    align_self: Align::Auto,
    justify: Align::Auto,
    justify_items: Align::Auto,
    justify_self: Align::Auto,
    columns: &[],
    rows: &[],
    at_column: [Place::Auto; 2],
    at_row: [Place::Auto; 2],
    text_align: Align::Start,
    wrap: Wrap::Normal,
    ellipsis: false,
    text: Type::new(14., 400., PAPER),
};
/// A row with centred items, the most common box.
pub const ROW: Style = Style { align: Align::Center, ..BLOCK };
pub const COLUMN: Style = Style { column: true, ..BLOCK };
/// Content in the middle.
pub const MIDDLE: Style = Style { align: Align::Center, justify: Align::Center, shrink: 0., ..BLOCK };

pub const fn all(v: f32) -> [f32; 4] {
    [v; 4]
}
/// Vertical, then horizontal.
pub const fn sides(v: f32, h: f32) -> [f32; 4] {
    [v, h, v, h]
}
/// Margins in points.
pub const fn margins(t: f32, r: f32, b: f32, l: f32) -> [Length; 4] {
    [Px(t), Px(r), Px(b), Px(l)]
}
pub const fn white(a: f32) -> Color {
    rgba(255., 255., 255., a)
}

impl Style {
    pub fn positioned(&self) -> bool {
        self.position != Position::Static
    }
    pub fn absolute(&self) -> bool {
        self.position == Position::Absolute
    }
    pub const fn absolute_at(self, inset: [Length; 4]) -> Self {
        Self { position: Position::Absolute, inset, ..self }
    }
    pub const fn width(self, w: f32) -> Self {
        Self { size: [Px(w), self.size[1]], ..self }
    }
    pub const fn height(self, h: f32) -> Self {
        Self { size: [self.size[0], Px(h)], ..self }
    }
    pub const fn full_width(self) -> Self {
        Self { size: [Pc(1.), self.size[1]], ..self }
    }
    pub const fn square(self, v: f32) -> Self {
        Self { size: [Px(v), Px(v)], ..self }
    }
    pub const fn gaps(self, v: f32) -> Self {
        Self { gap: [v, v], ..self }
    }
    pub const fn pad(self, padding: [f32; 4]) -> Self {
        Self { padding, ..self }
    }
    pub const fn margin(self, t: f32, r: f32, b: f32, l: f32) -> Self {
        Self { margin: margins(t, r, b, l), ..self }
    }
    pub const fn fill(self, background: Color) -> Self {
        Self { background, ..self }
    }
    pub const fn round(self, radius: f32) -> Self {
        Self { radius, ..self }
    }
    pub const fn line(self, width: f32, border_color: Color) -> Self {
        Self { border: [width; 4], border_color, ..self }
    }
    pub const fn text(self, text: Type) -> Self {
        Self { text, ..self }
    }
    pub const fn nowrap(self) -> Self {
        Self { wrap: Wrap::None, ..self }
    }
    pub const fn fixed(self) -> Self {
        Self { shrink: 0., ..self }
    }
    pub const fn flexible(self, grow: f32) -> Self {
        Self { grow, shrink: 1., basis: Pc(0.), ..self }
    }
    pub const fn spread(self) -> Self {
        Self { justify: Align::Between, ..self }
    }
    pub const fn centered(self) -> Self {
        Self { justify: Align::Center, ..self }
    }
}
