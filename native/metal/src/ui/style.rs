//! Computed values: parsing, the cascade of one element and inheritance.
use super::{
    css::{Declaration, Pseudo, Sheet, Viewport, split, words},
    dom::{Dom, Id},
};
use crate::canvas::color::Color;
use std::{collections::HashMap, rc::Rc};

/// A length with a percentage part, or a comparison of several.
#[derive(Clone, Debug, PartialEq)]
pub enum Length {
    Auto,
    None,
    MinContent,
    MaxContent,
    FitContent,
    /// Pixels plus a fraction of the reference size.
    Value(f32, f32),
    Calc(Rc<Calc>),
}
#[repr(align(8))]
#[derive(Clone, Debug, PartialEq)]
pub enum Calc {
    Value(f32, f32),
    Min(Vec<Calc>),
    Max(Vec<Calc>),
    Add(Box<Calc>, Box<Calc>),
    Scale(Box<Calc>, f32),
    /// `anchor(--name side)`, resolved after the first layout.
    Anchor(Rc<str>, u8),
}
impl Calc {
    pub fn resolve(&self, basis: f32) -> f32 {
        match self {
            Self::Value(px, part) => px + part * basis,
            Self::Min(v) => v.iter().map(|c| c.resolve(basis)).fold(f32::INFINITY, f32::min),
            Self::Max(v) => v.iter().map(|c| c.resolve(basis)).fold(f32::NEG_INFINITY, f32::max),
            Self::Add(a, b) => a.resolve(basis) + b.resolve(basis),
            Self::Scale(a, k) => a.resolve(basis) * k,
            Self::Anchor(..) => 0.,
        }
    }
    fn simple(self) -> Length {
        match self {
            Self::Value(px, part) => Length::Value(px, part),
            other => Length::Calc(Rc::new(other)),
        }
    }
    pub fn anchor(&self) -> Option<(&str, u8)> {
        match self {
            Self::Anchor(n, s) => Some((n, *s)),
            Self::Min(v) | Self::Max(v) => v.iter().find_map(Self::anchor),
            Self::Add(a, b) => a.anchor().or(b.anchor()),
            Self::Scale(a, _) => a.anchor(),
            Self::Value(..) => None,
        }
    }
    pub fn with_anchor(&self, at: f32) -> Self {
        match self {
            Self::Anchor(..) => Self::Value(at, 0.),
            Self::Value(..) => self.clone(),
            Self::Min(v) => Self::Min(v.iter().map(|c| c.with_anchor(at)).collect()),
            Self::Max(v) => Self::Max(v.iter().map(|c| c.with_anchor(at)).collect()),
            Self::Add(a, b) => Self::Add(Box::new(a.with_anchor(at)), Box::new(b.with_anchor(at))),
            Self::Scale(a, k) => Self::Scale(Box::new(a.with_anchor(at)), *k),
        }
    }
}
impl Length {
    pub const ZERO: Self = Self::Value(0., 0.);
    pub fn px(v: f32) -> Self {
        Self::Value(v, 0.)
    }
    pub fn resolve(&self, basis: f32) -> f32 {
        match self {
            Self::Value(px, part) => px + part * basis,
            Self::Calc(c) => c.resolve(basis),
            _ => 0.,
        }
    }
}

/// Units which depend on the element or the window.
#[derive(Clone, Copy)]
pub struct Units<'a> {
    pub em: f32,
    pub rem: f32,
    pub view: &'a Viewport,
}
impl Units<'_> {
    fn number(&self, s: &str) -> Option<Calc> {
        let end = s
            .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+')))
            .unwrap_or(s.len());
        let v: f32 = s[..end].parse().ok()?;
        let v = v * match &s[end..] {
            "" => 1.,
            "px" => 1.,
            "em" => self.em,
            "rem" => self.rem,
            "%" => return Some(Calc::Value(0., v / 100.)),
            "vw" | "dvw" | "svw" | "lvw" => self.view.width / 100.,
            "vh" | "dvh" | "svh" | "lvh" => self.view.height / 100.,
            "pt" => 4. / 3.,
            "ch" | "ex" => self.em * 0.5,
            _ => return None,
        };
        Some(Calc::Value(v, 0.))
    }
    fn term(&self, s: &str) -> Option<Calc> {
        let s = s.trim();
        let Some(open) = s.find('(').filter(|_| s.ends_with(')')) else {
            return self.number(s);
        };
        let args = &s[open + 1..s.len() - 1];
        let list = || split(args, ',').into_iter().map(|a| self.sum(a)).collect::<Option<Vec<_>>>();
        match &s[..open] {
            "" | "calc" => self.sum(args),
            "min" => Some(Calc::Min(list()?)),
            "max" => Some(Calc::Max(list()?)),
            "clamp" => {
                let [lo, v, hi] = list()?.try_into().ok()?;
                Some(Calc::Max(vec![lo, Calc::Min(vec![v, hi])]))
            }
            "env" => {
                let side = ["top", "right", "bottom", "left"]
                    .iter()
                    .position(|e| args.trim().ends_with(e))?;
                Some(Calc::Value(self.view.insets[side], 0.))
            }
            "anchor" => {
                let (name, side) = args.trim().split_once(' ')?;
                let side = ["top", "right", "bottom", "left"].iter().position(|e| side.trim() == *e)?;
                Some(Calc::Anchor(name.into(), side as u8))
            }
            _ => None,
        }
    }
    /// Sums and products. Operators of a sum are surrounded by spaces.
    fn sum(&self, s: &str) -> Option<Calc> {
        let mut total: Option<Calc> = None;
        let mut sign = 1.;
        for part in words(&spread(s)) {
            match part {
                "+" => sign = 1.,
                "-" => sign = -1.,
                _ => {
                    let v = fold(self.product(part)?.scaled(sign));
                    sign = 1.;
                    total = Some(match total {
                        None => v,
                        Some(t) => fold(Calc::Add(Box::new(t), Box::new(v))),
                    });
                }
            }
        }
        total
    }
    fn product(&self, s: &str) -> Option<Calc> {
        let mut value: Option<Calc> = None;
        let mut k = 1.;
        for part in split(s, '*') {
            for (j, part) in split(part, '/').into_iter().enumerate() {
                // Numbers, also computed ones such as (5 - 3).
                let plain = !part.contains(|c: char| c.is_ascii_alphabetic() || c == '%');
                let bare = match part.trim().strip_prefix('(').and_then(|p| p.strip_suffix(')')) {
                    Some(inner) if plain => self.sum(inner).map(|c| c.resolve(0.)),
                    _ => part.trim().parse::<f32>().ok(),
                };
                match bare {
                    Some(n) if j > 0 => k /= n,
                    Some(n) if s.contains('*') => k *= n,
                    _ => value = Some(self.term(part)?),
                }
            }
        }
        Some(fold(value.unwrap_or(Calc::Value(1., 0.)).scaled(k)))
    }
    pub fn length(&self, s: &str) -> Option<Length> {
        let s = s.trim();
        Some(match s {
            "auto" => Length::Auto,
            "none" => Length::None,
            "min-content" => Length::MinContent,
            "max-content" => Length::MaxContent,
            "fit-content" => Length::FitContent,
            _ => fold(self.term(s)?).simple(),
        })
    }
    pub fn px(&self, s: &str) -> Option<f32> {
        Some(self.length(s)?.resolve(0.))
    }
}
impl Calc {
    fn scaled(self, k: f32) -> Self {
        if k == 1. {
            self
        } else {
            Self::Scale(Box::new(self), k)
        }
    }
}
/// Attach `*` and `/` to their operands, so that words are the summands.
fn spread(s: &str) -> String {
    let mut out = s.trim().to_owned();
    for op in ['*', '/'] {
        for pattern in [format!(" {op}"), format!("{op} ")] {
            while out.contains(&pattern) {
                out = out.replace(&pattern, &op.to_string());
            }
        }
    }
    out
}
/// Evaluate parts without percentages.
fn fold(c: Calc) -> Calc {
    let plain = |v: &[Calc]| {
        v.iter()
            .map(|c| match c {
                Calc::Value(px, 0.) => Some(*px),
                _ => None,
            })
            .collect::<Option<Vec<f32>>>()
    };
    match c {
        Calc::Add(a, b) => match (fold(*a), fold(*b)) {
            (Calc::Value(p, q), Calc::Value(r, s)) => Calc::Value(p + r, q + s),
            (a, b) => Calc::Add(Box::new(a), Box::new(b)),
        },
        Calc::Scale(a, k) => match fold(*a) {
            Calc::Value(p, q) => Calc::Value(p * k, q * k),
            a => Calc::Scale(Box::new(a), k),
        },
        Calc::Min(v) => {
            let v: Vec<Calc> = v.into_iter().map(fold).collect();
            match plain(&v) {
                Some(n) => Calc::Value(n.into_iter().fold(f32::INFINITY, f32::min), 0.),
                None => Calc::Min(v),
            }
        }
        Calc::Max(v) => {
            let v: Vec<Calc> = v.into_iter().map(fold).collect();
            match plain(&v) {
                Some(n) => Calc::Value(n.into_iter().fold(f32::NEG_INFINITY, f32::max), 0.),
                None => Calc::Max(v),
            }
        }
        other => other,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Display {
    None,
    Block,
    Inline,
    InlineBlock,
    Flex,
    InlineFlex,
    Grid,
    InlineGrid,
}
impl Display {
    pub fn inline_level(self) -> bool {
        matches!(self, Self::Inline | Self::InlineBlock | Self::InlineFlex | Self::InlineGrid)
    }
    pub fn blockified(self) -> Self {
        match self {
            Self::Inline | Self::InlineBlock => Self::Block,
            Self::InlineFlex => Self::Flex,
            Self::InlineGrid => Self::Grid,
            d => d,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineHeight {
    Normal,
    Number(f32),
    Px(f32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Hidden,
    Scroll,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Auto,
    Normal,
    Start,
    End,
    Center,
    Stretch,
    Baseline,
    Between,
    Around,
    Evenly,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Track {
    Size(Length),
    Fraction(f32),
    MinMax(Length, Box<Track>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Auto,
    Line(i16),
    Span(u16),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Shadow {
    pub inset: bool,
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}
#[derive(Clone, Debug, PartialEq)]
pub enum GradientShape {
    /// Degrees clockwise from upwards.
    Linear(f32),
    /// Ellipse: radii or farthest corner, and the centre.
    Radial(Option<[Length; 2]>, [Length; 2]),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Background {
    pub shape: GradientShape,
    pub stops: Vec<(Option<Length>, Color)>,
    pub repeating: bool,
    /// Colours such as color-mix() make a gradient interpolate in Oklab.
    pub oklab: bool,
    /// Width relative to the box, drawn from its left edge.
    pub width: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Transform {
    Translate(Length, Length),
    Scale(f32, f32),
    Rotate(f32),
}
#[derive(Clone, Debug, PartialEq)]
pub enum SvgPaint {
    None,
    Current,
    Color(Color),
}

pub type Variables = Rc<HashMap<Rc<str>, Rc<str>>>;

/// Properties which children inherit.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub color: Color,
    pub families: std::sync::Arc<[String]>,
    pub size: f32,
    pub weight: f32,
    pub italic: bool,
    pub tabular: bool,
    pub spacing: f32,
    pub line: LineHeight,
    pub align: Align,
    pub nowrap: bool,
    pub preserve: bool,
    pub keep_words: bool,
    pub break_anywhere: bool,
    pub balance: bool,
    pub shadow: Rc<Vec<Shadow>>,
    pub selectable: bool,
    pub events: bool,
    pub visible: bool,
    pub cursor: Rc<str>,
    pub variables: Variables,
    pub fill: SvgPaint,
    pub stroke: SvgPaint,
    pub stroke_width: f32,
    pub stroke_cap: i32,
    pub stroke_join: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub text: Text,
    pub display: Display,
    pub position: Position,
    /// Top, right, bottom, left.
    pub inset: [Length; 4],
    pub z: Option<i32>,
    pub size: [Length; 2],
    pub min: [Length; 2],
    pub max: [Length; 2],
    pub aspect: Option<f32>,
    pub content_box: bool,
    pub margin: [Length; 4],
    pub padding: [Length; 4],
    pub border: [f32; 4],
    pub border_color: [Color; 4],
    pub radius: [Length; 4],
    pub background: Color,
    pub layers: Rc<Vec<Background>>,
    pub overflow: [Overflow; 2],
    pub hide_scrollbar: bool,
    /// `touch-action: none`
    pub no_pan: bool,
    pub opacity: f32,
    pub transform: Rc<Vec<Transform>>,
    pub shadow: Rc<Vec<Shadow>>,
    pub backdrop_blur: f32,
    pub brightness: f32,
    /// `filter: drop-shadow()`, in the order of the list.
    pub drop_shadows: Rc<Vec<Shadow>>,
    pub clip: Option<Rc<Vec<[Length; 2]>>>,
    pub outline: Option<(f32, Color)>,
    pub outline_offset: f32,
    pub isolate: bool,
    pub flex_column: bool,
    pub flex_reverse: bool,
    pub flex_wrap: bool,
    pub grow: f32,
    pub shrink: f32,
    pub basis: Length,
    pub order: i32,
    pub gap: [Length; 2],
    pub align_items: Align,
    pub align_self: Align,
    pub align_content: Align,
    pub justify_content: Align,
    pub justify_items: Align,
    pub justify_self: Align,
    pub columns: Rc<Vec<Track>>,
    pub rows: Rc<Vec<Track>>,
    /// Implicit tracks, and whether they continue in columns.
    pub auto_columns: Option<Track>,
    pub column_flow: bool,
    /// Named areas of a container: first and last line down and across.
    pub areas: Rc<Vec<(Rc<str>, [i16; 4])>>,
    pub area: Option<Rc<str>>,
    pub column: [Place; 2],
    pub row: [Place; 2],
    pub float_right: bool,
    pub ellipsis: bool,
    pub underline: bool,
    pub fit_cover: bool,
    pub fit_contain: bool,
    pub content: Option<Rc<str>>,
    pub container: bool,
    pub anchor_name: Option<Rc<str>>,
    pub accent: Color,
    pub plain_control: bool,
    pub dash: Rc<Vec<f32>>,
    pub dash_offset: f32,
    /// Seconds over which colours and transforms follow a change.
    pub transition: f32,
}

const DEFAULTS: &str = r#"
html,body,address,article,aside,blockquote,center,dialog,dd,div,dl,dt,fieldset,figure,footer,form,h1,h2,h3,h4,h5,h6,header,hr,legend,main,menu,nav,ol,p,pre,search,section,ul,li{display:block}
head,script,style,link,meta,title,template,option,datalist{display:none}
body{margin:8px}
p,dl{margin:1em 0}dd{margin-left:40px}
h1{font-size:2em;margin:.67em 0;font-weight:bold}h2{font-size:1.5em;margin:.83em 0;font-weight:bold}h3{font-size:1.17em;margin:1em 0;font-weight:bold}
b,strong{font-weight:bolder}i,em{font-style:italic}small{font-size:smaller}
a[href]{color:#9e9eff;text-decoration:underline;cursor:pointer}
button,input,select{display:inline-block;margin:0;font:400 13.333px "Helvetica";letter-spacing:normal;color:#fff;line-height:normal;text-align:start;box-sizing:border-box}
button{padding:1px 6px;border:2px solid #000;text-align:center;background:#6b6b6b}
input{padding:1px 2px;border:2px solid #858585;background:#3b3b3b;cursor:text}
select{border:1px solid #858585;background:#3b3b3b;white-space:pre}
input[type=checkbox]{width:13px;height:13px;margin:3px 3px 3px 4px;padding:0;border:0;background:none}
input[type=range]{padding:0;border:0;background:none;margin:2px;width:129px}
fieldset{margin:0 2px;padding:.35em .75em .625em;border:2px solid #000}
legend{padding:0 2px;width:fit-content}
dialog{position:absolute;inset:0;width:fit-content;height:fit-content;margin:auto;padding:1em;border:3px solid #fff;background:#121212;color:#fff;max-width:calc(100% - 6px - 2em);max-height:calc(100% - 6px - 2em);overflow:auto}
dialog:not([open]){display:none}
dialog[data-modal]{position:fixed}
dialog::backdrop{position:fixed;inset:0;background:#0000001a}
svg{overflow:hidden}
[hidden]{display:none}
canvas,img{overflow:hidden}
"#;

pub fn defaults() -> Sheet {
    let mut sheet = Sheet::default();
    sheet.add(DEFAULTS);
    sheet
}

impl Text {
    fn initial() -> Self {
        Self {
            color: Color::parse("#fff").unwrap(),
            families: ["Times".to_owned()].into(),
            size: 16.,
            weight: 400.,
            italic: false,
            tabular: false,
            spacing: 0.,
            line: LineHeight::Normal,
            align: Align::Start,
            nowrap: false,
            preserve: false,
            keep_words: false,
            break_anywhere: false,
            balance: false,
            shadow: Rc::default(),
            selectable: true,
            events: true,
            visible: true,
            cursor: "auto".into(),
            variables: Rc::default(),
            fill: SvgPaint::Color(Color::BLACK),
            stroke: SvgPaint::None,
            stroke_width: 1.,
            stroke_cap: 0,
            stroke_join: 0,
        }
    }
}

impl Style {
    pub fn root() -> Self {
        Self::under(&Text::initial())
    }
    /// Initial values below a parent.
    pub fn under(text: &Text) -> Self {
        let auto = || [Length::Auto, Length::Auto, Length::Auto, Length::Auto];
        let zero = || [Length::ZERO, Length::ZERO, Length::ZERO, Length::ZERO];
        Self {
            text: text.clone(),
            display: Display::Inline,
            position: Position::Static,
            inset: auto(),
            z: None,
            size: [Length::Auto, Length::Auto],
            min: [Length::Auto, Length::Auto],
            max: [Length::None, Length::None],
            aspect: None,
            content_box: true,
            margin: zero(),
            padding: zero(),
            border: [0.; 4],
            border_color: [text.color; 4],
            radius: zero(),
            background: Color::CLEAR,
            layers: Rc::default(),
            overflow: [Overflow::Visible; 2],
            hide_scrollbar: false,
            no_pan: false,
            opacity: 1.,
            transform: Rc::default(),
            shadow: Rc::default(),
            backdrop_blur: 0.,
            brightness: 1.,
            drop_shadows: Rc::default(),
            clip: None,
            outline: None,
            outline_offset: 0.,
            isolate: false,
            flex_column: false,
            flex_reverse: false,
            flex_wrap: false,
            grow: 0.,
            shrink: 1.,
            basis: Length::Auto,
            order: 0,
            gap: [Length::ZERO, Length::ZERO],
            align_items: Align::Normal,
            align_self: Align::Auto,
            align_content: Align::Normal,
            justify_content: Align::Normal,
            justify_items: Align::Normal,
            justify_self: Align::Auto,
            columns: Rc::default(),
            rows: Rc::default(),
            auto_columns: None,
            column_flow: false,
            areas: Rc::default(),
            area: None,
            column: [Place::Auto; 2],
            row: [Place::Auto; 2],
            float_right: false,
            ellipsis: false,
            underline: false,
            fit_cover: false,
            fit_contain: false,
            content: None,
            container: false,
            anchor_name: None,
            accent: Color::parse("#75b6ff").unwrap(),
            plain_control: false,
            dash: Rc::default(),
            dash_offset: 0.,
            transition: 0.,
        }
    }
    /// Whether a transition has to run between two states.
    pub fn moves(&self, to: &Self) -> bool {
        to.transition > 0.
            && self.display == to.display
            && (self.text.color != to.text.color
                || self.background != to.background
                || self.border_color != to.border_color
                || self.transform != to.transform)
    }
    /// The state between two styles of one element.
    pub fn between(&self, to: &Self, t: f32) -> Self {
        let mut s = to.clone();
        s.text.color = self.text.color.mix(to.text.color, t);
        s.background = self.background.mix(to.background, t);
        s.border_color = [0, 1, 2, 3].map(|i| self.border_color[i].mix(to.border_color[i], t));
        if self.transform != to.transform {
            // Only scales and shifts of one step occur.
            let lerp = |a: f32, b: f32| a + (b - a) * t;
            let length = |a: &Length, b: &Length| match (a, b) {
                (Length::Value(a, b), Length::Value(c, d)) => Length::Value(lerp(*a, *c), lerp(*b, *d)),
                _ => b.clone(),
            };
            let still = |f: &Transform| match f {
                Transform::Scale(..) => Transform::Scale(1., 1.),
                Transform::Translate(..) => Transform::Translate(Length::ZERO, Length::ZERO),
                Transform::Rotate(_) => Transform::Rotate(0.),
            };
            let n = self.transform.len().max(to.transform.len());
            s.transform = Rc::new(
                (0..n)
                    .map(|i| {
                        let (a, b) = (self.transform.get(i).cloned(), to.transform.get(i).cloned());
                        let a = a.unwrap_or_else(|| still(b.as_ref().unwrap()));
                        let b = b.unwrap_or_else(|| still(&a));
                        match (&a, &b) {
                            (Transform::Scale(a, b), Transform::Scale(c, d)) => Transform::Scale(lerp(*a, *c), lerp(*b, *d)),
                            (Transform::Translate(a, b), Transform::Translate(c, d)) => Transform::Translate(length(a, c), length(b, d)),
                            (Transform::Rotate(a), Transform::Rotate(b)) => Transform::Rotate(lerp(*a, *b)),
                            _ => b,
                        }
                    })
                    .collect(),
            );
        }
        s
    }
    pub fn positioned(&self) -> bool {
        self.position != Position::Static
    }
    pub fn absolute(&self) -> bool {
        matches!(self.position, Position::Absolute | Position::Fixed)
    }
    pub fn spec(&self) -> crate::canvas::font::Spec {
        self.text.spec()
    }
}
impl Text {
    pub fn spec(&self) -> crate::canvas::font::Spec {
        crate::canvas::font::Spec::new(
            self.families.clone(),
            self.weight,
            self.italic,
            // Chromium cuts font sizes to hundredths: 11.667 becomes 11.66.
            (self.size * 100. + 0.01).floor() / 100.,
            self.tabular,
        )
        .spaced(f64::from(self.spacing))
    }
}

/// Replace `var()` by the values in scope.
fn substitute(value: &str, vars: &HashMap<Rc<str>, Rc<str>>, depth: usize) -> Option<String> {
    let Some(at) = value.find("var(") else {
        return Some(value.to_owned());
    };
    if depth > 16 {
        return None;
    }
    let mut level = 0;
    let end = value[at + 3..].char_indices().find(|(_, c)| {
        level += match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        level == 0
    })?;
    let end = at + 3 + end.0;
    let args = &value[at + 4..end];
    let (name, fallback) = match args.split_once(',') {
        Some((n, f)) => (n.trim(), Some(f.trim())),
        None => (args.trim(), None),
    };
    let inner = match vars.get(name) {
        Some(v) => substitute(v, vars, depth + 1)?,
        None => substitute(fallback?, vars, depth + 1)?,
    };
    substitute(&format!("{}{inner}{}", &value[..at], &value[end + 1..]), vars, depth + 1)
}

pub struct Cascade<'a> {
    pub dom: &'a Dom,
    pub base: &'a Sheet,
    pub sheet: &'a Sheet,
    pub view: Viewport,
    pub rem: f32,
}

impl Cascade<'_> {
    /// None when a pseudo-element is not generated.
    pub fn compute(&self, id: Id, pseudo: Pseudo, parent: &Style, container: Option<f32>) -> Option<Style> {
        let base = self.base.matching(self.dom, id, pseudo, &self.view, container);
        let author = self.sheet.matching(self.dom, id, pseudo, &self.view, container);
        if pseudo != Pseudo::None && author.is_empty() && base.is_empty() {
            return None;
        }
        let inline = match pseudo {
            Pseudo::None => super::css::declarations(self.dom.attr(id, "style").unwrap_or("")),
            _ => Vec::new(),
        };
        let mut order: Vec<&Declaration> = Vec::new();
        for important in [false, true] {
            for list in base.iter().chain(&author) {
                order.extend(list.iter().filter(|d| d.important == important));
            }
            order.extend(inline.iter().filter(|d| d.important == important));
        }
        let mut style = Style::under(&parent.text);
        if self.dom.tag(id) == "html" {
            style.text = Text::initial();
        }
        // Presentation attributes of SVG rank below every rule.
        if pseudo == Pseudo::None
            && let Some(e) = self.dom.as_element(id)
        {
            style.presentation(e);
        }
        // Custom properties and the font size come first: others use them.
        if order.iter().any(|d| d.name.starts_with("--")) {
            let mut vars = (*parent.text.variables).clone();
            for d in order.iter().filter(|d| d.name.starts_with("--")) {
                vars.insert(d.name.clone(), d.value.clone());
            }
            for d in order.iter().filter(|d| d.name.starts_with("--")) {
                if let Some(v) = substitute(&vars[&d.name].clone(), &vars, 0) {
                    vars.insert(d.name.clone(), v.into());
                }
            }
            style.text.variables = Rc::new(vars);
        }
        let vars = style.text.variables.clone();
        let mut pending: Vec<(&str, String)> = Vec::with_capacity(order.len());
        for d in order {
            if d.name.starts_with("--") {
                continue;
            }
            if let Some(v) = substitute(&d.value, &vars, 0) {
                match &*d.name {
                    "font" | "font-size" => {
                        let units = Units { em: parent.text.size, rem: self.rem, view: &self.view };
                        style.font(&d.name, &v, &parent.text, &units);
                        if &*d.name == "font" {
                            pending.retain(|p| p.0 != "line-height");
                        }
                    }
                    "font-weight" | "font-family" | "font-style" | "font-variant-numeric" => {
                        let units = Units { em: style.text.size, rem: self.rem, view: &self.view };
                        style.apply(&d.name, &v, parent, &units);
                    }
                    "color" => {
                        if v == "inherit" {
                            style.text.color = parent.text.color;
                        } else if let Some(c) = color(&v, parent.text.color) {
                            style.text.color = c;
                        }
                    }
                    _ => pending.push((&d.name, v)),
                }
            }
        }
        style.border_color = [style.text.color; 4];
        let units = Units { em: style.text.size, rem: self.rem, view: &self.view };
        for (name, value) in pending {
            style.apply(name, &value, parent, &units);
        }
        if let Some(name) = style.content.as_deref().and_then(|c| c.strip_prefix("attr(")) {
            let value = self.dom.attr(id, name.trim_end_matches(')').trim());
            style.content = Some(value.unwrap_or("").into());
        }
        if pseudo != Pseudo::None && pseudo != Pseudo::Backdrop && style.content.is_none() {
            return None;
        }
        Some(style)
    }
}

/// Number of leading values for the four sides.
fn sides<T: Clone>(v: &[T]) -> Option<[T; 4]> {
    Some(match v {
        [a] => [a.clone(), a.clone(), a.clone(), a.clone()],
        [a, b] => [a.clone(), b.clone(), a.clone(), b.clone()],
        [a, b, c] => [a.clone(), b.clone(), c.clone(), b.clone()],
        [a, b, c, d] => [a.clone(), b.clone(), c.clone(), d.clone()],
        _ => return None,
    })
}
pub fn color(s: &str, current: Color) -> Option<Color> {
    let s = s.trim();
    if s.eq_ignore_ascii_case("currentcolor") {
        return Some(current);
    }
    if let Some(body) = s.strip_prefix("color-mix(") {
        let parts = split(body.strip_suffix(')')?, ',');
        let read = |s: &str| {
            let w = words(s);
            let part = w
                .iter()
                .find_map(|p| p.strip_suffix('%')?.parse::<f32>().ok())
                .map(|p| p / 100.);
            let c = w.iter().find(|p| !p.ends_with('%'))?;
            Some((color(c, current)?, part))
        };
        let ((a, p), (b, q)) = (read(parts.get(1)?)?, read(parts.get(2)?)?);
        let t = q.or(p.map(|p| 1. - p)).unwrap_or(0.5);
        return Some(a.mix(b, t));
    }
    Color::parse(s)
}
fn shadows(s: &str, units: &Units, current: Color) -> Vec<Shadow> {
    if s == "none" {
        return Vec::new();
    }
    split(s, ',')
        .into_iter()
        .filter_map(|part| {
            let mut shadow = Shadow {
                inset: false,
                x: 0.,
                y: 0.,
                blur: 0.,
                spread: 0.,
                color: current,
            };
            let mut n = 0;
            for w in words(part) {
                if w == "inset" {
                    shadow.inset = true;
                } else if let Some(v) = units.px(w) {
                    *[&mut shadow.x, &mut shadow.y, &mut shadow.blur, &mut shadow.spread].into_iter().nth(n)? = v;
                    n += 1;
                } else {
                    shadow.color = color(w, current)?;
                }
            }
            (n >= 2).then_some(shadow)
        })
        .collect()
}
fn gradient(s: &str, units: &Units, current: Color) -> Option<Background> {
    let open = s.find('(')?;
    let (repeating, name) = match s[..open].strip_prefix("repeating-") {
        Some(n) => (true, n),
        None => (false, &s[..open]),
    };
    let mut depth = 0;
    let close = open
        + s[open..]
            .char_indices()
            .find(|(_, c)| {
                depth += match c {
                    '(' => 1,
                    ')' => -1,
                    _ => 0,
                };
                depth == 0
            })?
            .0;
    // "<position> / <size>" after the gradient. Only widths are used.
    let width = s[close + 1..]
        .split_once('/')
        .and_then(|(_, size)| size.trim().split(' ').next()?.strip_suffix('%')?.parse::<f32>().ok())
        .map_or(1., |w| w / 100.);
    let mut args = split(&s[open + 1..close], ',');
    let first = args.first()?.trim();
    let shape = match name {
        "linear-gradient" => {
            let angle = if let Some(d) = first.strip_suffix("deg") {
                d.parse().ok()
            } else {
                match first {
                    "to top" => Some(0.),
                    "to right" => Some(90.),
                    "to bottom" => Some(180.),
                    "to left" => Some(270.),
                    _ => None,
                }
            };
            if angle.is_some() {
                args.remove(0);
            }
            GradientShape::Linear(angle.unwrap_or(180.))
        }
        "radial-gradient" => {
            let half = || [Length::Value(0., 0.5), Length::Value(0., 0.5)];
            if color(words(first).first()?, current).is_some() {
                GradientShape::Radial(None, half())
            } else {
                args.remove(0);
                let (size, at) = first.split_once(" at ").unwrap_or((first, "50% 50%"));
                let pair = |s: &str| -> Option<[Length; 2]> {
                    words(s)
                        .into_iter()
                        .filter_map(|w| units.length(w))
                        .collect::<Vec<_>>()
                        .try_into()
                        .ok()
                };
                GradientShape::Radial(pair(size), pair(at).unwrap_or_else(half))
            }
        }
        _ => return None,
    };
    let mut stops = Vec::new();
    for a in args {
        let w = words(a);
        let c = color(w.first()?, current)?;
        if w.len() == 1 {
            stops.push((None, c));
        }
        for p in &w[1..] {
            stops.push((Some(units.length(p)?), c));
        }
    }
    Some(Background {
        shape,
        stops,
        repeating,
        oklab: s.contains("color-mix("),
        width,
    })
}
fn tracks(s: &str, units: &Units) -> Option<Vec<Track>> {
    fn one(s: &str, units: &Units) -> Option<Track> {
        if let Some(f) = s.strip_suffix("fr") {
            return Some(Track::Fraction(f.parse().ok()?));
        }
        if let Some(body) = s.strip_prefix("minmax(") {
            let (a, b) = match split(body.strip_suffix(')')?, ',')[..] {
                [a, b] => (a, b),
                _ => return None,
            };
            return Some(Track::MinMax(units.length(a)?, Box::new(one(b.trim(), units)?)));
        }
        units.length(s).map(Track::Size)
    }
    let mut out = Vec::new();
    for w in words(s) {
        if let Some(body) = w.strip_prefix("repeat(") {
            let (n, list) = body.strip_suffix(')')?.split_once(',')?;
            let inner = tracks(list, units)?;
            for _ in 0..n.trim().parse::<usize>().ok()? {
                out.extend(inner.iter().cloned());
            }
        } else {
            out.push(one(w, units)?);
        }
    }
    Some(out)
}
fn align(s: &str) -> Option<Align> {
    Some(match s.trim() {
        "auto" => Align::Auto,
        "normal" => Align::Normal,
        "start" | "flex-start" | "left" | "self-start" => Align::Start,
        "end" | "flex-end" | "right" | "self-end" => Align::End,
        "center" => Align::Center,
        "stretch" => Align::Stretch,
        "baseline" => Align::Baseline,
        "space-between" => Align::Between,
        "space-around" => Align::Around,
        "space-evenly" => Align::Evenly,
        _ => return None,
    })
}
fn place(s: &str) -> Place {
    let s = s.trim();
    if let Some(n) = s.strip_prefix("span ") {
        return n.trim().parse().map_or(Place::Auto, Place::Span);
    }
    s.parse().map_or(Place::Auto, Place::Line)
}
fn svg_paint(s: &str, current: Color) -> Option<SvgPaint> {
    Some(match s {
        "none" => SvgPaint::None,
        "currentColor" | "currentcolor" => SvgPaint::Current,
        _ => SvgPaint::Color(color(s, current)?),
    })
}

impl Style {
    fn presentation(&mut self, e: &super::dom::Element) {
        for (name, value) in &e.attributes {
            let t = &mut self.text;
            match &**name {
                "fill" => {
                    if let Some(v) = svg_paint(value, t.color) {
                        t.fill = v
                    } else if value.contains("var(") {
                        self.deferred(name, value);
                    }
                }
                "stroke" => {
                    if let Some(v) = svg_paint(value, t.color) {
                        t.stroke = v
                    } else if value.contains("var(") {
                        self.deferred(name, value);
                    }
                }
                "stroke-width" => t.stroke_width = value.trim_end_matches("px").parse().unwrap_or(1.),
                "stroke-linecap" => t.stroke_cap = cap(value),
                "stroke-linejoin" => t.stroke_join = join(value),
                "opacity" => self.opacity = value.parse().unwrap_or(1.),
                _ => (),
            }
        }
    }
    fn deferred(&mut self, name: &str, value: &str) {
        if let Some(v) = substitute(value, &self.text.variables.clone(), 0) {
            let paint = svg_paint(&v, self.text.color);
            match (name, paint) {
                ("fill", Some(p)) => self.text.fill = p,
                ("stroke", Some(p)) => self.text.stroke = p,
                _ => (),
            }
        }
    }

    fn font(&mut self, name: &str, value: &str, parent: &Text, units: &Units) {
        if value == "inherit" {
            self.text.size = parent.size;
            if name == "font" {
                let t = &mut self.text;
                t.families = parent.families.clone();
                t.weight = parent.weight;
                t.italic = parent.italic;
                t.line = parent.line;
                t.tabular = parent.tabular;
            }
            return;
        }
        let size = |s: &str| match s {
            "smaller" => Some(parent.size / 1.2),
            "larger" => Some(parent.size * 1.2),
            _ => Some(units.length(s)?.resolve(parent.size)),
        };
        if name == "font-size" {
            if let Some(v) = size(value) {
                self.text.size = v.max(0.);
            }
            return;
        }
        let list = words(value);
        let Some(at) = list
            .iter()
            .position(|w| w.contains("px") || w.contains("calc(") || w.contains("em") || w.contains('%'))
        else {
            return;
        };
        let t = &mut self.text;
        (t.weight, t.italic, t.tabular, t.line) = (400., false, false, LineHeight::Normal);
        for w in &list[..at] {
            match *w {
                "italic" => t.italic = true,
                "bold" => t.weight = 700.,
                w => {
                    if let Ok(v) = w.parse() {
                        t.weight = v
                    }
                }
            }
        }
        // The line height follows the last slash outside of brackets.
        let parts = split(list[at], '/');
        if let Some(v) = size(parts[0]) {
            t.size = v.max(0.);
        }
        if let Some(l) = parts.get(1) {
            t.line = l.parse().map_or(LineHeight::Normal, LineHeight::Number);
        }
        t.families = crate::canvas::context::families(&list[at + 1..].join(" "));
    }

    fn apply(&mut self, name: &str, value: &str, parent: &Style, units: &Units) {
        if value == "inherit" {
            let (t, p) = (&mut self.text, &parent.text);
            match name {
                "text-shadow" => return t.shadow = p.shadow.clone(),
                "white-space" => return (t.nowrap, t.preserve) = (p.nowrap, p.preserve),
                "pointer-events" => return t.events = p.events,
                "cursor" => return t.cursor = p.cursor.clone(),
                "background" | "background-color" => return self.background = parent.background,
                "border-radius" => return self.radius = parent.radius.clone(),
                _ => (),
            }
        }
        let current = self.text.color;
        let list = || words(value);
        let len = || units.length(value);
        let lens = || -> Option<[Length; 4]> {
            sides(&list().into_iter().map(|w| units.length(w)).collect::<Option<Vec<_>>>()?)
        };
        let pair = || -> Option<[Length; 2]> {
            let v = list().into_iter().map(|w| units.length(w)).collect::<Option<Vec<_>>>()?;
            Some([v.first()?.clone(), v.last()?.clone()])
        };
        macro_rules! set {
            ($field:expr, $value:expr) => {
                if let Some(v) = $value {
                    $field = v;
                }
            };
        }
        const SIDE: [&str; 4] = ["top", "right", "bottom", "left"];
        match name {
            "display" => {
                self.display = match value {
                    "none" => Display::None,
                    "block" | "flow-root" | "list-item" => Display::Block,
                    "inline" => Display::Inline,
                    "inline-block" => Display::InlineBlock,
                    "flex" => Display::Flex,
                    "inline-flex" => Display::InlineFlex,
                    "grid" => Display::Grid,
                    "inline-grid" => Display::InlineGrid,
                    "-webkit-box" => Display::Block,
                    _ => return,
                }
            }
            "position" => {
                self.position = match value {
                    "static" => Position::Static,
                    "relative" => Position::Relative,
                    "absolute" => Position::Absolute,
                    "fixed" => Position::Fixed,
                    "sticky" => Position::Sticky,
                    _ => return,
                }
            }
            "inset" => set!(self.inset, lens()),
            "top" => set!(self.inset[0], len()),
            "right" => set!(self.inset[1], len()),
            "bottom" => set!(self.inset[2], len()),
            "left" => set!(self.inset[3], len()),
            "z-index" => self.z = value.parse().ok(),
            "width" => set!(self.size[0], len()),
            "height" => set!(self.size[1], len()),
            "min-width" => set!(self.min[0], len()),
            "min-height" => set!(self.min[1], len()),
            "max-width" => set!(self.max[0], len()),
            "max-height" => set!(self.max[1], len()),
            "aspect-ratio" => {
                self.aspect = match value.split_once('/') {
                    Some((a, b)) => a.trim().parse::<f32>().ok().zip(b.trim().parse::<f32>().ok()).map(|(a, b)| a / b),
                    None => value.parse().ok(),
                }
            }
            "box-sizing" => self.content_box = value == "content-box",
            "margin" => set!(self.margin, lens()),
            "padding" => set!(self.padding, lens()),
            "margin-inline" | "margin-block" | "padding-inline" | "padding-block" => {
                if let Some([a, b]) = pair() {
                    let (i, j) = if name.ends_with("inline") { (3, 1) } else { (0, 2) };
                    let side = if name.starts_with("margin") { &mut self.margin } else { &mut self.padding };
                    side[i] = a;
                    side[j] = b;
                }
            }
            "margin-top" => set!(self.margin[0], len()),
            "margin-right" => set!(self.margin[1], len()),
            "margin-bottom" => set!(self.margin[2], len()),
            "margin-left" => set!(self.margin[3], len()),
            "padding-top" => set!(self.padding[0], len()),
            "padding-right" => set!(self.padding[1], len()),
            "padding-bottom" => set!(self.padding[2], len()),
            "padding-left" => set!(self.padding[3], len()),
            "border" | "border-top" | "border-right" | "border-bottom" | "border-left" | "border-block" | "border-inline" => {
                let (mut width, mut tint, mut style) = (None, current, false);
                for w in list() {
                    if matches!(w, "solid" | "dashed" | "outset" | "inset") {
                        style = true;
                    } else if w == "none" {
                        style = false;
                    } else if let Some(v) = units.px(w) {
                        width = Some(v);
                    } else {
                        set!(tint, color(w, current));
                    }
                }
                let width = if style { width.unwrap_or(3.) } else { 0. };
                for (i, side) in SIDE.iter().enumerate() {
                    let chosen = match name {
                        "border" => true,
                        "border-block" => i % 2 == 0,
                        "border-inline" => i % 2 == 1,
                        n => n.ends_with(side),
                    };
                    if chosen {
                        self.border[i] = width;
                        self.border_color[i] = tint;
                    }
                }
            }
            "border-width" => {
                if let Some(v) = lens() {
                    let v = v.map(|l| l.resolve(0.));
                    // A width needs a style: rules set it on drawn borders.
                    for (b, w) in self.border.iter_mut().zip(v) {
                        if *b > 0. {
                            *b = w;
                        }
                    }
                }
            }
            "border-color" => {
                let v: Option<Vec<Color>> = list().into_iter().map(|w| color(w, current)).collect();
                set!(self.border_color, v.and_then(|v| sides(&v)));
            }
            "border-radius" => {
                let v: Option<Vec<Length>> = list().into_iter().map(|w| units.length(w)).collect();
                set!(self.radius, v.and_then(|v| sides(&v)));
            }
            "background" | "background-color" | "background-image" => {
                if name != "background-image" {
                    self.background = Color::CLEAR;
                }
                let mut layers = Vec::new();
                for part in split(value, ',') {
                    let part = part.trim();
                    if part.contains("gradient(") {
                        layers.extend(gradient(part, units, current));
                    } else if let Some(c) = color(part, current) {
                        self.background = c;
                    }
                }
                self.layers = Rc::new(layers);
            }
            "overflow" | "overflow-x" | "overflow-y" => {
                let v: Vec<Overflow> = list()
                    .into_iter()
                    .map(|w| match w {
                        "hidden" | "clip" => Overflow::Hidden,
                        "auto" | "scroll" => Overflow::Scroll,
                        _ => Overflow::Visible,
                    })
                    .collect();
                let Some(&first) = v.first() else { return };
                if name != "overflow-y" {
                    self.overflow[0] = first;
                }
                if name != "overflow-x" {
                    self.overflow[1] = *v.last().unwrap();
                }
            }
            "touch-action" => self.no_pan = value == "none",
            "scrollbar-width" => self.hide_scrollbar = value == "none",
            "opacity" => set!(self.opacity, value.parse().ok()),
            "transform" => {
                let mut out = Vec::new();
                for f in list() {
                    let Some((n, args)) = f.strip_suffix(')').and_then(|f| f.split_once('(')) else {
                        continue;
                    };
                    let args = split(args, ',');
                    let number = |i: usize| args.get(i).and_then(|a| a.trim().parse::<f32>().ok());
                    let length = |i: usize| args.get(i).and_then(|a| units.length(a)).unwrap_or(Length::ZERO);
                    out.push(match n {
                        "translate" => Transform::Translate(length(0), length(1)),
                        "translateX" => Transform::Translate(length(0), Length::ZERO),
                        "translateY" => Transform::Translate(Length::ZERO, length(0)),
                        "scale" => {
                            let x = number(0).unwrap_or(1.);
                            Transform::Scale(x, number(1).unwrap_or(x))
                        }
                        "rotate" => Transform::Rotate(
                            args[0].trim().trim_end_matches("deg").parse::<f32>().unwrap_or(0.).to_radians(),
                        ),
                        _ => continue,
                    });
                }
                self.transform = Rc::new(out);
            }
            "box-shadow" => self.shadow = Rc::new(shadows(value, units, current)),
            "text-shadow" => self.text.shadow = Rc::new(shadows(value, units, current)),
            "backdrop-filter" | "-webkit-backdrop-filter" => {
                self.backdrop_blur = value
                    .strip_prefix("blur(")
                    .and_then(|v| units.px(v.strip_suffix(')')?))
                    .unwrap_or(0.)
            }
            "filter" => {
                self.brightness = 1.;
                let mut drops = Vec::new();
                for f in list() {
                    if let Some(v) = f.strip_prefix("brightness(").and_then(|v| v.strip_suffix(')')) {
                        self.brightness = v.parse().unwrap_or(1.);
                    } else if let Some(v) = f.strip_prefix("drop-shadow(").and_then(|v| v.strip_suffix(')')) {
                        drops.extend(shadows(v, units, current));
                    }
                }
                self.drop_shadows = Rc::new(drops);
            }
            "clip-path" => {
                if value == "inherit" {
                    self.clip = parent.clip.clone();
                    return;
                }
                if let Some(v) = value.strip_prefix("inset(").and_then(|v| v.strip_suffix(')')) {
                    let v: Option<Vec<Length>> = words(v).into_iter().map(|w| units.length(w)).collect();
                    self.clip = v.and_then(|v| sides(&v)).map(|[t, r, b, l]| {
                        // Distances from the far edges, as parts of the size.
                        let far = |v: &Length| match v {
                            Length::Value(px, part) => Length::Value(-px, 1. - part),
                            other => other.clone(),
                        };
                        Rc::new(vec![[l.clone(), t.clone()], [far(&r), t], [far(&r), far(&b)], [l, far(&b)]])
                    });
                    return;
                }
                self.clip = value
                    .strip_prefix("polygon(")
                    .and_then(|v| v.strip_suffix(')'))
                    .map(|v| {
                        Rc::new(
                            split(v, ',')
                                .into_iter()
                                .filter_map(|p| {
                                    let w = words(p);
                                    Some([units.length(w.first()?)?, units.length(w.get(1)?)?])
                                })
                                .collect(),
                        )
                    })
            }
            "outline" => {
                let (mut width, mut tint) = (0., current);
                for w in list() {
                    if let Some(v) = units.px(w) {
                        width = v;
                    } else {
                        set!(tint, color(w, current));
                    }
                }
                self.outline = (width > 0.).then_some((width, tint));
            }
            "outline-offset" => set!(self.outline_offset, units.px(value)),
            "isolation" => self.isolate = value == "isolate",
            "flex-direction" => {
                self.flex_column = value.starts_with("column");
                self.flex_reverse = value.ends_with("reverse");
            }
            "flex-wrap" => self.flex_wrap = value == "wrap",
            "flex" => {
                let v = list();
                match v[..] {
                    ["none"] => (self.grow, self.shrink, self.basis) = (0., 0., Length::Auto),
                    ["auto"] => (self.grow, self.shrink, self.basis) = (1., 1., Length::Auto),
                    [g] if g.parse::<f32>().is_ok() => {
                        (self.grow, self.shrink, self.basis) = (g.parse().unwrap(), 1., Length::ZERO)
                    }
                    [g, s, b] => {
                        self.grow = g.parse().unwrap_or(0.);
                        self.shrink = s.parse().unwrap_or(1.);
                        set!(self.basis, units.length(b));
                    }
                    [g, s] => {
                        self.grow = g.parse().unwrap_or(0.);
                        self.shrink = s.parse().unwrap_or(1.);
                        self.basis = Length::ZERO;
                    }
                    _ => (),
                }
            }
            "flex-grow" => set!(self.grow, value.parse().ok()),
            "flex-shrink" => set!(self.shrink, value.parse().ok()),
            "flex-basis" => set!(self.basis, len()),
            "order" => set!(self.order, value.parse().ok()),
            "gap" => {
                if let Some([r, c]) = pair() {
                    self.gap = [c, r];
                }
            }
            "column-gap" => set!(self.gap[0], len()),
            "row-gap" => set!(self.gap[1], len()),
            "align-items" => set!(self.align_items, align(value)),
            "align-self" => set!(self.align_self, align(value)),
            "align-content" => set!(self.align_content, align(value)),
            "justify-content" => set!(self.justify_content, align(value)),
            "justify-items" => set!(self.justify_items, align(value)),
            "justify-self" => set!(self.justify_self, align(value)),
            "place-items" => {
                let v = list();
                set!(self.align_items, v.first().and_then(|v| align(v)));
                set!(self.justify_items, v.last().and_then(|v| align(v)));
            }
            "grid-template-columns" => set!(self.columns, tracks(value, units).map(Rc::new)),
            "grid-template-rows" => set!(self.rows, tracks(value, units).map(Rc::new)),
            "grid-auto-flow" => self.column_flow = value.starts_with("column"),
            "grid-auto-columns" => self.auto_columns = tracks(value, units).and_then(|t| t.into_iter().next()),
            "grid-template" => {
                let parts = split(value, '/');
                if let Some(c) = parts.get(1).and_then(|c| tracks(c, units)) {
                    self.columns = Rc::new(c);
                }
                // Quoted rows of names, each with an optional height.
                let mut rows = Vec::new();
                let mut areas: Vec<(Rc<str>, [i16; 4])> = Vec::new();
                for w in words(parts[0]) {
                    let Some(names) = w.strip_prefix('"').and_then(|w| w.strip_suffix('"')) else {
                        if let Some(t) = tracks(w, units).and_then(|t| t.into_iter().next()) {
                            rows.pop();
                            rows.push(t);
                        }
                        continue;
                    };
                    let r = rows.len() as i16 + 1;
                    for (i, n) in names.split_whitespace().enumerate() {
                        let c = i as i16 + 1;
                        match areas.iter_mut().find(|a| &*a.0 == n) {
                            Some((_, a)) => *a = [a[0].min(r), a[1].min(c), a[2].max(r + 1), a[3].max(c + 1)],
                            None if n == "." => (),
                            None => areas.push((n.into(), [r, c, r + 1, c + 1])),
                        }
                    }
                    rows.push(Track::Size(Length::Auto));
                }
                self.rows = Rc::new(rows);
                self.areas = Rc::new(areas);
            }
            "grid-column" | "grid-row" => {
                let mut v = value.split('/');
                let a = place(v.next().unwrap_or(""));
                let b = v.next().map_or(Place::Auto, place);
                if name == "grid-row" {
                    self.row = [a, b];
                } else {
                    self.column = [a, b];
                }
            }
            "grid-area" if value.starts_with(|c: char| c.is_alphabetic()) && value != "auto" => {
                self.area = Some(value.into())
            }
            "grid-area" => {
                self.area = None;
                let v: Vec<Place> = value.split('/').map(place).collect();
                let at = |i: usize| v.get(i).copied().unwrap_or(Place::Auto);
                self.row = [at(0), at(2)];
                self.column = [at(1), at(3)];
            }
            "float" => self.float_right = value == "right",
            "text-overflow" => self.ellipsis = value == "ellipsis",
            "text-decoration" => self.underline = value.contains("underline"),
            "object-fit" => {
                self.fit_cover = value == "cover";
                self.fit_contain = value == "contain";
            }
            "content" => {
                self.content = (!matches!(value, "none" | "normal"))
                    .then(|| value.trim_matches(['"', '\'']).into())
            }
            "container-type" => self.container = value == "inline-size",
            "anchor-name" => self.anchor_name = Some(value.into()),
            "accent-color" => set!(self.accent, color(value, current)),
            "appearance" => self.plain_control = value == "none",
            "stroke-dasharray" => {
                self.dash = Rc::new(
                    value
                        .split([' ', ','])
                        .filter_map(|v| v.trim().trim_end_matches("px").parse().ok())
                        .collect(),
                )
            }
            "transition" => {
                // All lists in the sheets use one duration and the default curve.
                self.transition = words(value)
                    .iter()
                    .flat_map(|w| w.split(','))
                    .find_map(|w| w.strip_suffix('s')?.parse().ok())
                    .unwrap_or(0.)
            }
            "stroke-dashoffset" => set!(self.dash_offset, units.px(value)),

            "font-family" => self.text.families = crate::canvas::context::families(value),
            "font-weight" => {
                let p = parent.text.weight;
                self.text.weight = match value {
                    "inherit" => p,
                    "normal" => 400.,
                    "bold" => 700.,
                    "bolder" if p < 350. => 400.,
                    "bolder" if p < 550. => 700.,
                    "bolder" => p.max(900.),
                    "lighter" if p < 550. => 100.,
                    "lighter" if p < 750. => 400.,
                    "lighter" => 700.,
                    _ => value.parse().unwrap_or(self.text.weight),
                }
            }
            "font-style" => {
                self.text.italic = match value {
                    "inherit" => parent.text.italic,
                    v => v != "normal",
                }
            }
            "font-variant-numeric" => self.text.tabular = value.contains("tabular-nums"),
            "letter-spacing" => {
                self.text.spacing = match value {
                    "normal" => 0.,
                    "inherit" => parent.text.spacing,
                    _ => units.px(value).unwrap_or(0.),
                }
            }
            "line-height" => {
                self.text.line = match value {
                    "normal" => LineHeight::Normal,
                    "inherit" => parent.text.line,
                    _ => match value.parse() {
                        Ok(n) => LineHeight::Number(n),
                        Err(_) => match units.length(value) {
                            Some(l) => LineHeight::Px(l.resolve(self.text.size)),
                            None => return,
                        },
                    },
                }
            }
            "text-align" => {
                self.text.align = match value {
                    "inherit" => parent.text.align,
                    v => align(v).unwrap_or(Align::Start),
                }
            }
            "white-space" => {
                self.text.nowrap = matches!(value, "nowrap" | "pre");
                self.text.preserve = value.starts_with("pre");
            }
            "word-break" => self.text.keep_words = value == "keep-all",
            "overflow-wrap" => self.text.break_anywhere = value == "anywhere",
            "text-wrap" => self.text.balance = value == "balance",
            "user-select" => self.text.selectable = value != "none",
            "pointer-events" => self.text.events = value != "none",
            "visibility" => self.text.visible = value == "visible",
            "cursor" => self.text.cursor = value.into(),
            "fill" => set!(self.text.fill, svg_paint(value, current)),
            "stroke" => set!(self.text.stroke, svg_paint(value, current)),
            "stroke-width" => set!(self.text.stroke_width, units.px(value)),
            "stroke-linecap" => self.text.stroke_cap = cap(value),
            "stroke-linejoin" => self.text.stroke_join = join(value),
            _ => (),
        }
    }
}
fn cap(s: &str) -> i32 {
    match s {
        "round" => 1,
        "square" => 2,
        _ => 0,
    }
}
fn join(s: &str) -> i32 {
    match s {
        "round" => 1,
        "bevel" => 2,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths() {
        let view = Viewport {
            width: 1440.,
            height: 810.,
            coarse: false,
            insets: [0., 0., 34., 0.],
        };
        let u = Units {
            em: 20.,
            rem: 16.,
            view: &view,
        };
        for (s, basis, expected) in [
            ("clamp(16px,1.65vw,31px)", 0., 23.76),
            ("calc(100% - 32px)", 390., 358.),
            ("min(390px,calc(100% - 32px))", 400., 368.),
            ("clamp(158px,52%,206px)", 360., 187.2),
            ("calc(20px*.145)", 0., 2.9),
            ("clamp(166px,calc(373px*.544),222px)", 0., 202.912),
            ("calc(-8px - clamp(2px,.33vw,6px))", 0., -12.752),
            ("8px 0", 0., f32::NAN),
            ("max(8px,env(safe-area-inset-bottom))", 0., 34.),
            ("-.025em", 0., -0.5),
            ("min(65dvh,calc(100dvh - var - 140px))", 0., f32::NAN),
            ("calc((100% - 10px)/2 + 2*3px)", 110., 56.),
            ("calc(17px + 13px*(5 - -2) - 30px/2)", 0., 93.),
            ("calc(13px*13 + 34px)", 0., 203.),
        ] {
            let got = u.length(s).map_or(f32::NAN, |l| l.resolve(basis));
            assert!(
                (got - expected).abs() < 1e-3 || got.is_nan() && expected.is_nan(),
                "{s}: {got}"
            );
        }
    }

    #[test]
    fn cascade_resolves_variables_and_inheritance() {
        let mut dom = Dom::default();
        dom.parse_into(dom.body, None, r#"<div class=a style="--line:#f00"><b>x<small>y</small></b></div>"#);
        let mut sheet = Sheet::default();
        sheet.add(
            ":root{--size:10px;color:#123}.a{--size:30px;font-size:calc(var(--size)*.5);border:calc(var(--size)*.1) solid var(--line);letter-spacing:.1em}\
             .a b{color:currentColor;font:810 2em/1 \"Inter Variable\",sans-serif}small{box-shadow:0 0 8px currentColor,inset 0 1px #fff2}",
        );
        let base = defaults();
        let view = Viewport { width: 100., height: 100., coarse: false, insets: [0.; 4] };
        let c = Cascade { dom: &dom, base: &base, sheet: &sheet, view, rem: 16. };
        let root = c.compute(dom.root, Pseudo::None, &Style::root(), None).unwrap();
        let body = c.compute(dom.body, Pseudo::None, &root, None).unwrap();
        assert_eq!(body.margin[0], Length::px(8.));
        let a = dom.children(dom.body)[0];
        let sa = c.compute(a, Pseudo::None, &body, None).unwrap();
        assert_eq!((sa.text.size, sa.border[0], sa.text.spacing), (15., 3., 1.5));
        assert_eq!(sa.border_color[0], Color([1., 0., 0., 1.]));
        let b = dom.children(a)[0];
        let sb = c.compute(b, Pseudo::None, &sa, None).unwrap();
        assert_eq!((sb.text.size, sb.text.weight, sb.text.line), (30., 810., LineHeight::Number(1.)));
        assert_eq!((sb.text.spacing, sb.display), (1.5, Display::Inline));
        let s = c.compute(dom.children(b)[1], Pseudo::None, &sb, None).unwrap();
        assert!((s.text.size - 25.).abs() < 1e-3);
        assert_eq!(s.shadow.len(), 2);
        assert!(s.shadow[1].inset);
        assert!(c.compute(a, Pseudo::Before, &sa, None).is_none());
    }
}
