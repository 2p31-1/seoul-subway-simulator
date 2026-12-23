//! Comparison of native drawing with the web, for tests.
//!
//! A pen with this feature writes down every drawing call with all that
//! decides its pixels: shape, transform, paint, font, clip. `replay` runs
//! the operations recorded on the web (docs/metal-parity/scn-format.md)
//! through the same pen, so the two lists can be compared.
use super::{
    color::Color,
    ffi::Matrix,
    pen::{Align, Baseline, Blend, Cap, Font, Gradient, Join, Outline, Paint, Pen, Shape, Stack, State, TextMetrics},
    surface::{self, Image},
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::panic::Location;

macro_rules! segment {
    ($to:ident, $name:expr, $args:expr, $($rest:tt)+) => {{
        let a = $args;
        let n = |i: usize| number(&a[i]);
        let ccw = |i: usize| a.get(i).is_some_and(|v| v == true || v.as_f64().is_some_and(|v| v != 0.));
        match $name {
            "closePath" => $to.close_path(),
            "moveTo" => $to.move_to(n(0), n(1)),
            "lineTo" => $to.line_to(n(0), n(1)),
            "bezierCurveTo" => $to.bezier_curve_to(n(0), n(1), n(2), n(3), n(4), n(5)),
            "quadraticCurveTo" => $to.quadratic_curve_to(n(0), n(1), n(2), n(3)),
            "arc" => $to.arc_ccw(n(0), n(1), n(2), n(3), n(4), ccw(5)),
            "ellipse" => $to.ellipse_ccw(n(0), n(1), n(2), n(3), n(4), n(5), n(6), ccw(7)),
            "arcTo" => $to.arc_to(n(0), n(1), n(2), n(3), n(4)),
            "rect" => $to.rect(n(0), n(1), n(2), n(3)),
            "roundRect" => $to.round_rect(n(0), n(1), n(2), n(3), radii(a.get(4))),
            $($rest)+
        }
    }};
}

#[derive(Default)]
pub struct Trace {
    /// Text is measured by `estimate` and pixels read as zero, as where
    /// the web code runs without a browser.
    pub on: bool,
    /// Nothing is drawn.
    pub dry: bool,
    pub calls: Vec<Value>,
    pub(crate) path: Vec<Value>,
    clips: usize,
    /// Where the pen was made. Nothing for the pen of a test.
    pub(crate) made: Option<&'static Location<'static>>,
}

fn place(m: Matrix) -> [f64; 6] {
    [m.a, m.b, m.c, m.d, m.e, m.f]
}
pub(crate) fn step(name: &str, args: &[f64], m: Matrix) -> Value {
    json!([name, args, place(m)])
}
fn bits(c: Color) -> [f32; 4] {
    c.0
}
fn digest(bytes: &[u8]) -> String {
    let h = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100000001b3));
    format!("{h:016x}")
}
fn picture(image: &Image) -> Value {
    let (w, h) = (image.width() as f64, image.height() as f64);
    let mut s = surface::Surface::new(image.width(), image.height());
    s.image_in(image, super::ffi::Rect { x: 0., y: 0., w, h }, 0);
    json!([w, h, digest(s.pixels())])
}
fn paint(p: &Paint) -> Value {
    match &p.0 {
        surface::Paint::Solid(c) => json!(bits(*c)),
        surface::Paint::Gradient(g) => {
            let stops: Vec<Value> = g.stops.iter().map(|(at, c)| json!([at, bits(*c)])).collect();
            json!({"from": g.from, "to": g.to, "stops": stops})
        }
        surface::Paint::Pattern(i, _) => json!({"pattern": picture(i)}),
    }
}

impl Trace {
    pub(crate) fn draw(&mut self, name: &str, shape: Shape, line: bool, s: &mut State, m: Matrix) {
        if !self.on {
            return;
        }
        let mut call = json!({"call": name, "matrix": place(m)});
        let mut text = false;
        match shape {
            Shape::Current => call["path"] = json!(self.path),
            Shape::Outline(o) => call["outline"] = json!(o.steps),
            Shape::Numbers(n) => call["rect"] = json!(n),
            Shape::Text(t, x, y, max) => {
                text = true;
                call["text"] = json!([t, x, y, max.filter(|v| v.is_finite())]);
            }
            Shape::Image(i, from, to) => call["image"] = json!([picture(i), from, to]),
            Shape::Pixels(data, x, y, w) => call["pixels"] = json!([digest(data), x, y, w]),
        }
        if text {
            call["font"] = json!([s.font.stack, s.font.weight, s.font.size, s.font.italic]);
            call["align"] = json!([s.align as u8, s.baseline as u8]);
        }
        if name == "clip" {
            self.clips += 1;
            call["outer"] = json!(s.clips);
            s.clips = self.clips;
            self.calls.push(call);
            return;
        }
        if name != "putImageData" {
            call["clip"] = json!(s.clips);
        }
        if !matches!(name, "putImageData" | "clearRect") {
            if name != "drawImage" {
                call["paint"] = paint(if line { &s.line } else { &s.fill });
            }
            if line {
                let l = &s.stroke;
                call["line"] = json!([l.width, l.cap, l.join, l.miter, l.dash, l.phase]);
            }
            let (x, y, blur, c) = s.shadow;
            if c.visible() && (x != 0. || y != 0. || blur != 0.) {
                call["shadow"] = json!([x, y, blur, bits(c)]);
            }
            call["alpha"] = json!(s.alpha);
            call["blend"] = json!(s.blend.name());
        }
        self.calls.push(call);
    }
}

/// The width the recorder of the web code assumes without a browser.
pub fn estimate(size: f64, text: &str) -> TextMetrics {
    let mut width = 0.;
    for c in text.chars() {
        width += size * if c > '\u{2e7f}' { 0.92 } else { 0.55 };
    }
    TextMetrics {
        width,
        actual_bounding_box_left: 0.,
        actual_bounding_box_right: width,
        actual_bounding_box_ascent: size * 0.75,
        actual_bounding_box_descent: size * 0.2,
    }
}

fn stack(list: &str) -> Stack {
    thread_local!(static KNOWN: std::cell::RefCell<HashMap<String, Stack>> = Default::default());
    KNOWN.with_borrow_mut(|known| {
        *known.entry(list.to_owned()).or_insert_with(|| {
            let names = super::context::families(list);
            let names: Vec<&'static str> = names.iter().map(|n| &*Box::leak(n.clone().into_boxed_str())).collect();
            Box::leak(names.into_boxed_slice())
        })
    })
}
/// A CSS font shorthand, with the full precision of its size.
pub fn font(text: &str) -> Font {
    let (mut weight, mut italic, mut rest) = (400, false, text.trim());
    loop {
        let (word, tail) = rest.split_once(' ').unwrap_or_else(|| panic!("font {text}"));
        rest = tail.trim_start();
        match word {
            "normal" => {}
            "italic" => italic = true,
            "bold" => weight = 700,
            _ if word.ends_with("px") => {
                let size = word[..word.len() - 2].parse().unwrap();
                return Font { stack: stack(rest), weight, size, italic };
            }
            _ => weight = word.parse().unwrap_or_else(|_| panic!("font {text}")),
        }
    }
}

/// Pictures the operations refer to.
pub trait Pictures {
    fn image(&self, id: u64) -> Image;
    fn canvas(&self, id: u64) -> Image;
    /// Straight RGBA behind the data of an `ImageData`.
    fn pixels(&self, data: &Value) -> Vec<u8> {
        data.as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect()
    }
}
/// For drawings without pictures.
pub struct NoPictures;
impl Pictures for NoPictures {
    fn image(&self, id: u64) -> Image {
        panic!("image {id}")
    }
    fn canvas(&self, id: u64) -> Image {
        panic!("canvas {id}")
    }
}

fn outline(list: &Value) -> Outline {
    let list = list.as_array().unwrap();
    if let [one] = &list[..]
        && one[0] == "svg"
    {
        return Outline::svg(one[1].as_str().unwrap());
    }
    let mut out = Outline::default();
    for op in list {
        let name = op[0].as_str().unwrap();
        let args = &op.as_array().unwrap()[1..];
        segment!(out, name, args, _ => panic!("path command {name}"));
    }
    out
}
fn number(v: &Value) -> f64 {
    match v {
        Value::Bool(b) => f64::from(u8::from(*b)),
        // Infinity and NaN. Only an absent width is ever meant.
        Value::Null => f64::INFINITY,
        v => v.as_f64().unwrap_or_else(|| panic!("number {v}")),
    }
}
fn radii(v: Option<&Value>) -> [f64; 4] {
    let list: Vec<f64> = match v {
        None => vec![0.],
        Some(Value::Array(a)) => a.iter().map(number).collect(),
        Some(v) => vec![number(v)],
    };
    match list[..] {
        [a] => [a; 4],
        [a, b] => [a, b, a, b],
        [a, b, c] => [a, b, c, b],
        [a, b, c, d] => [a, b, c, d],
        _ => panic!("radii {list:?}"),
    }
}

/// Draws recorded operations of the web.
pub fn replay(pen: &Pen, ops: &Value, pictures: &dyn Pictures) {
    let mut gradients: HashMap<u64, Gradient> = HashMap::new();
    let mut patterns: HashMap<u64, Image> = HashMap::new();
    let mut paths: HashMap<u64, Outline> = HashMap::new();
    let image = |v: &Value| match v["canvas"].as_u64() {
        Some(id) => pictures.canvas(id),
        None => pictures.image(v["image"].as_u64().unwrap()),
    };
    for op in ops.as_array().unwrap() {
        let name = op[0].as_str().unwrap();
        let args = &op.as_array().unwrap()[1..];
        let n = |i: usize| number(&args[i]);
        let word = |i: usize| match &args[i] {
            Value::String(s) => s.clone(),
            // A number given as text.
            v => v.to_string().trim_end_matches(".0").to_owned(),
        };
        let path = args.first().and_then(|v| v["path"].as_u64());
        let odd = args.iter().any(|v| v == "evenodd");
        segment!(pen, name, args,
            "save" => pen.save(),
            "restore" => pen.restore(),
            "translate" => pen.translate(n(0), n(1)),
            "scale" => pen.scale(n(0), n(1)),
            "rotate" => pen.rotate(n(0)),
            "transform" => pen.transform(n(0), n(1), n(2), n(3), n(4), n(5)),
            "setTransform" if !args.is_empty() => pen.set_transform(n(0), n(1), n(2), n(3), n(4), n(5)),
            "setTransform" | "resetTransform" => pen.set_transform(1., 0., 0., 1., 0., 0.),
            "beginPath" => pen.begin_path(),
            "fill" => match (path, odd) {
                (Some(p), false) => pen.fill_path(&paths[&p]),
                (Some(p), true) => pen.fill_path_even_odd(&paths[&p]),
                (None, false) => pen.fill(),
                (None, true) => pen.fill_even_odd(),
            },
            "stroke" => match path {
                Some(p) => pen.stroke_path(&paths[&p]),
                None => pen.stroke(),
            },
            "clip" => match path {
                Some(p) => pen.clip_path(&paths[&p]),
                None => pen.clip(),
            },
            "fillRect" => pen.fill_rect(n(0), n(1), n(2), n(3)),
            "strokeRect" => pen.stroke_rect(n(0), n(1), n(2), n(3)),
            "clearRect" => pen.clear_rect(n(0), n(1), n(2), n(3)),
            "fillText" => pen.fill_text(&word(0), n(1), n(2), args.get(3).filter(|v| !v.is_null()).map(number)),
            "strokeText" => pen.stroke_text(&word(0), n(1), n(2), args.get(3).filter(|v| !v.is_null()).map(number)),
            "setLineDash" => pen.set_line_dash(&args[0].as_array().unwrap().iter().map(number).collect::<Vec<_>>()),
            "drawImage" => {
                let i = image(&args[0]);
                match args.len() {
                    3 => pen.draw_image(&i, n(1), n(2)),
                    5 => pen.draw_image_sized(&i, n(1), n(2), n(3), n(4)),
                    _ => pen.draw_image_part(&i, [n(1), n(2), n(3), n(4)], [n(5), n(6), n(7), n(8)]),
                }
            }
            "putImageData" => {
                let p = &args[0]["pixels"];
                pen.write_pixels(&pictures.pixels(&p["data"]), n(1) as i32, n(2) as i32, number(&p["width"]) as usize);
            }
            "#gradient" => {
                let g = if args[1] == "linear" {
                    Gradient::linear(n(2), n(3), n(4), n(5))
                } else {
                    Gradient::radial(n(2), n(3), n(4), n(5), n(6), n(7))
                };
                gradients.insert(args[0].as_f64().unwrap() as u64, g);
            }
            "#stop" => gradients.get_mut(&(n(0) as u64)).unwrap().add_color_stop(n(1), color(&word(2))),
            "#pattern" => {
                patterns.insert(n(0) as u64, image(&args[1]));
            }
            "#path" => {
                paths.insert(n(0) as u64, outline(&args[1]));
            }
            "=fillStyle" | "=strokeStyle" => {
                let v = &args[0];
                let p: Paint = if let Some(g) = v["gradient"].as_u64() {
                    (&gradients[&g]).into()
                } else if let Some(p) = v["pattern"].as_u64() {
                    (&patterns[&p]).into()
                } else {
                    color(&word(0)).into()
                };
                if name == "=fillStyle" { pen.set_fill_style(p) } else { pen.set_stroke_style(p) }
            }
            "=lineWidth" => pen.set_line_width(n(0)),
            "=lineCap" => pen.set_line_cap(match &*word(0) { "round" => Cap::Round, "square" => Cap::Square, _ => Cap::Butt }),
            "=lineJoin" => pen.set_line_join(match &*word(0) { "round" => Join::Round, "bevel" => Join::Bevel, _ => Join::Miter }),
            "=miterLimit" => pen.set_miter_limit(n(0)),
            "=lineDashOffset" => pen.set_line_dash_offset(n(0)),
            "=font" => pen.set_font(font(&word(0))),
            "=textAlign" => pen.set_text_align(match &*word(0) {
                "center" => Align::Center,
                "right" | "end" => Align::Right,
                _ => Align::Left,
            }),
            "=textBaseline" => pen.set_text_baseline(match &*word(0) {
                "middle" => Baseline::Middle,
                "top" => Baseline::Top,
                "bottom" => Baseline::Bottom,
                "hanging" => Baseline::Hanging,
                "ideographic" => Baseline::Ideographic,
                _ => Baseline::Alphabetic,
            }),
            "=globalAlpha" => pen.set_global_alpha(n(0)),
            "=globalCompositeOperation" => {
                let name = word(0);
                let all = [Blend::SourceOver, Blend::SourceAtop, Blend::DestinationOver, Blend::DestinationOut, Blend::Multiply,
                    Blend::Screen, Blend::Lighter];
                pen.set_blend(*all.iter().find(|b| b.name() == name).unwrap_or_else(|| panic!("blend {name}")));
            }
            "=shadowColor" => pen.set_shadow_color(color(&word(0))),
            "=shadowBlur" => pen.set_shadow_blur(n(0)),
            "=shadowOffsetX" => pen.set_shadow_offset_x(n(0)),
            "=shadowOffsetY" => pen.set_shadow_offset_y(n(0)),
            "=direction" | "=letterSpacing" | "=imageSmoothingEnabled" | "=imageSmoothingQuality" | "=filter" | "=fontKerning" => {}
            _ => panic!("canvas operation {op}")
        );
    }
}
fn color(text: &str) -> Color {
    Color::parse(text).unwrap_or_else(|| panic!("colour {text}"))
}

/// Equal up to the last bits of computed matrices.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            x == y || (x - y).abs() <= 1e-12 * x.abs().max(y.abs()).max(1.)
        }
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}
/// What can be seen of a list of calls: the recorder of the web leaves out
/// everything below an opaque rectangle over the whole canvas. Clips are
/// counted again from there.
fn visible(calls: &[Value], width: f64, height: f64) -> Vec<Value> {
    let covers = |c: &Value| {
        let n = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
        let opaque = c["call"] == "clearRect" || c["call"] == "fillRect" && n(&c["paint"][3]) == 1. && n(&c["alpha"]) == 1. && c["blend"] == "source-over";
        let m = |i: usize| n(&c["matrix"][i]);
        if !opaque || n(&c["clip"]) != 0. || m(1) != 0. || m(2) != 0. {
            return false;
        }
        let r = |i: usize| n(&c["rect"][i]);
        let span = |k: f64, o: f64, x: f64, w: f64| ((k * x + o).min(k * (x + w) + o), (k * x + o).max(k * (x + w) + o));
        let ((l, r_), (t, b)) = (span(m(0), m(4), r(0), r(2)), span(m(3), m(5), r(1), r(3)));
        l <= 0. && t <= 0. && r_ >= width && b >= height
    };
    let from = calls.iter().rposition(covers).unwrap_or(0);
    let mut out = calls[from..].to_vec();
    let first = calls[..from].iter().filter(|c| c["call"] == "clip").count();
    for c in &mut out {
        for key in ["clip", "outer"] {
            if let Some(n) = c.get(key).and_then(Value::as_u64) {
                c[key] = json!(n as usize - first.min(n as usize));
            }
        }
    }
    out
}
/// Draws the web's operations and compares them with `pen`, which must be
/// `traced`. The error names the first call which differs.
pub fn compare(pen: &Pen, ops: &Value, pictures: &dyn Pictures) -> Result<(), String> {
    let web = Pen::new(pen.width(), pen.height()).traced();
    replay(&web, ops, pictures);
    let (w, h) = (pen.width(), pen.height());
    let (ours, theirs) = (visible(&pen.calls(), w, h), visible(&web.calls(), w, h));
    for i in 0..ours.len().max(theirs.len()) {
        let (a, b) = (ours.get(i), theirs.get(i));
        if !matches!((a, b), (Some(a), Some(b)) if same(a, b)) {
            let show = |v: Option<&Value>| v.map_or("nothing".into(), Value::to_string);
            return Err(format!("call {i} of {} and {}\n native {}\n web    {}", ours.len(), theirs.len(), show(a), show(b)));
        }
    }
    Ok(())
}

thread_local!(static ALL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
/// Every pen made by `run` is `traced`.
pub fn tracing<T>(run: impl FnOnce() -> T) -> T {
    let before = ALL.replace(true);
    let out = run();
    ALL.set(before);
    out
}
impl Trace {
    #[track_caller]
    pub(crate) fn begin() -> Self {
        // A picture of the book may be the pattern of another one.
        let dry = ALL.get() && BOOK.with_borrow(Option::is_none);
        Self { on: ALL.get(), dry, made: Some(Location::caller()), ..Self::default() }
    }
}

/// A picture as it was when its pen was dropped.
pub struct Drawn {
    pub width: f64,
    pub height: f64,
    pub calls: Vec<Value>,
    pub made: String,
}
thread_local!(static BOOK: std::cell::RefCell<Option<Vec<Drawn>>> = const { std::cell::RefCell::new(None) });
/// `tracing`, with every picture drawn by this thread.
pub fn collect<T>(run: impl FnOnce() -> T) -> (T, Vec<Drawn>) {
    BOOK.set(Some(Vec::new()));
    let out = tracing(run);
    (out, BOOK.take().unwrap_or_default())
}
pub(crate) fn dropped(width: f64, height: f64, trace: &mut Trace) {
    // Not the pictures a test draws to compare them itself.
    if trace.calls.is_empty() || trace.made.is_none() {
        return;
    }
    // A pen kept by a thread local may go after the book.
    let _ = BOOK.try_with(|b| {
        if let Some(book) = &mut *b.borrow_mut() {
            let made = trace.made.map_or_else(String::new, |l| format!("{}:{}", l.file(), l.line()));
            book.push(Drawn { width, height, calls: std::mem::take(&mut trace.calls), made });
        }
    });
}
/// What `pair` found.
#[derive(Default)]
pub struct Pairs {
    /// Equal pictures by the place in the source which makes them.
    pub equal: BTreeMap<String, usize>,
    /// Pictures of the port without an equal one on the web.
    pub wrong: Vec<String>,
    /// Pictures of the port that equal the beginning of one on the web.
    pub continued: Vec<String>,
    /// Pictures of the web the port did not draw. A test may leave them out.
    pub missing: Vec<String>,
}
/// Pairs the pictures of the web (a list of `canvas-record.mjs`) with ours,
/// whatever their order. Equal pictures count once.
pub fn pair(web: &Value, ours: Vec<Drawn>) -> Pairs {
    struct One {
        size: (f64, f64),
        calls: Vec<Value>,
        /// Drawn into another one.
        source: bool,
        met: bool,
        made: String,
    }
    fn alike(a: &One, b: &One) -> usize {
        a.calls.iter().zip(&b.calls).take_while(|(a, b)| same(a, b)).count()
    }
    fn equal(a: &One, b: &One) -> bool {
        a.size == b.size && a.calls.len() == b.calls.len() && alike(a, b) == a.calls.len()
    }
    fn add(to: &mut Vec<One>, one: One) {
        match to.iter_mut().find(|o| o.made == one.made && equal(o, &one)) {
            Some(known) => known.source &= one.source,
            None => to.push(one),
        }
    }
    let (mut theirs, mut mine) = (Vec::new(), Vec::new());
    for d in web.as_array().unwrap() {
        let size = (number(&d["width"]), number(&d["height"]));
        let pen = Pen::new(size.0, size.1).traced();
        replay(&pen, &d["ops"], &Nested(&d["canvases"]));
        let calls = visible(&pen.calls(), size.0, size.1);
        if !calls.is_empty() {
            add(&mut theirs, One { size, calls, source: d["source"] == true, met: false, made: String::new() });
        }
    }
    for d in ours {
        let calls = visible(&d.calls, d.width, d.height);
        add(&mut mine, One { size: (d.width, d.height), calls, source: false, met: false, made: d.made });
    }
    let mut out = Pairs::default();
    for a in &mut mine {
        if let Some(b) = theirs.iter_mut().find(|b| equal(a, b)) {
            (a.met, b.met) = (true, true);
            *out.equal.entry(a.made.clone()).or_default() += 1;
        }
    }
    let show = |v: Option<&Value>| -> String { v.map_or("nothing".into(), |v| v.to_string().chars().take(900).collect()) };
    let words = |o: &One| {
        let list: Vec<&str> = o.calls.iter().filter_map(|c| c["text"][0].as_str()).take(6).collect();
        format!("{}x{} {list:?}", o.size.0, o.size.1)
    };
    for a in mine.iter().filter(|a| !a.met) {
        if let Some(b) = theirs.iter_mut().find(|b| !b.met && a.size == b.size && !a.calls.is_empty() && alike(a, b) == a.calls.len()) {
            b.met = true;
            out.continued.push(format!("{}: {} ends at call {} of {}", a.made, words(a), a.calls.len(), b.calls.len()));
            continue;
        }
        let near = theirs.iter().filter(|b| !b.met && a.size == b.size).max_by_key(|b| alike(a, b));
        out.wrong.push(match near {
            None => format!("{}: {} is not on the web", a.made, words(a)),
            Some(b) => {
                let i = alike(a, b);
                let (n, m) = (a.calls.len(), b.calls.len());
                format!("{}: {} call {i} of {n} and {m}\n native {}\n web    {}", a.made, words(a), show(a.calls.get(i)), show(b.calls.get(i)))
            }
        });
    }
    out.missing = theirs.iter().filter(|b| !b.met && !b.source).map(words).collect();
    out
}

/// Drawings of `scripts/port/canvas/<module>.mjs`, recorded from the web code
/// in `src/port/tests/web/canvas`. `PORT_WEB=record` writes the file again and
/// `PORT_WEB=run` compares with the web code itself; both need Node.js.
pub struct Web {
    pub drawings: Vec<Value>,
    /// What several drawings share.
    pub values: Value,
}
/// What `run` gives, or gave when it was recorded under this name.
pub fn recorded(name: &str, run: impl FnOnce() -> Vec<u8>) -> Vec<u8> {
    use std::io::{Read, Write};
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../port/tests/web/canvas");
    let file = std::path::Path::new(folder).join(format!("{name}.bin"));
    match std::env::var("PORT_WEB").as_deref().unwrap_or_default() {
        "" if file.exists() || !std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../scripts/port/canvas.mjs")).exists() => {
            let open = std::fs::File::open(&file).unwrap_or_else(|e| panic!("{}: {e}. PORT_WEB=record writes it", file.display()));
            let mut out = vec![];
            flate2::read::DeflateDecoder::new(open).read_to_end(&mut out).unwrap();
            out
        }
        // Nothing is recorded yet, but the web code is still here.
        "" | "run" => run(),
        "record" => {
            let bytes = run();
            let mut pack = flate2::write::DeflateEncoder::new(vec![], flate2::Compression::best());
            pack.write_all(&bytes).unwrap();
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            // Several tests may record the same drawings at once.
            static TURN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let turn = TURN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let part = file.with_extension(format!("{}-{turn}", std::process::id()));
            std::fs::write(&part, pack.finish().unwrap()).unwrap();
            std::fs::rename(part, file).unwrap();
            bytes
        }
        other => panic!("PORT_WEB={other}"),
    }
}
impl Web {
    pub fn run(module: &str) -> Self {
        let mut all: Value = serde_json::from_slice(&recorded(module, || {
            let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../..");
            let out = std::process::Command::new("node")
                .args(["scripts/port/canvas.mjs", module])
                .current_dir(root)
                .output()
                .expect("node");
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            out.stdout
        }))
        .unwrap();
        let Value::Array(drawings) = all["drawings"].take() else { panic!("no drawings") };
        Self { drawings, values: all["values"].take() }
    }
    pub fn names(&self) -> Vec<&str> {
        self.drawings.iter().map(|d| d["name"].as_str().unwrap()).collect()
    }
    /// Draws one of them natively and compares every call.
    pub fn check(&self, name: &str, draw: impl FnOnce(&Pen, f64, f64)) {
        let d = self.drawings.iter().find(|d| d["name"] == name).unwrap_or_else(|| panic!("{name} is not among {:?}", self.names()));
        if let Err(e) = Self::compare(d, |p, w, h, _| draw(p, w, h)) {
            panic!("{e}");
        }
    }
    /// The same for all drawings whose name begins with `prefix`. `draw`
    /// gets the input of each. Reports how many differ and the first few.
    pub fn check_all(&self, prefix: &str, draw: impl Fn(&Pen, f64, f64, &Value)) {
        let list: Vec<&Value> = self.drawings.iter().filter(|d| d["name"].as_str().unwrap().starts_with(prefix)).collect();
        assert!(!list.is_empty(), "nothing begins with {prefix}");
        let bad: Vec<String> = list.iter().filter_map(|d| Self::compare(d, &draw).err()).collect();
        println!("{prefix}: {} drawings, {} differ", list.len(), bad.len());
        assert!(bad.is_empty(), "{} of {} differ\n{}", bad.len(), list.len(), bad[..bad.len().min(4)].join("\n"));
    }
    fn compare(d: &Value, draw: impl FnOnce(&Pen, f64, f64, &Value)) -> Result<(), String> {
        let (w, h) = (number(&d["width"]), number(&d["height"]));
        let pen = if d["opaque"] == true { Pen::opaque(w, h) } else { Pen::new(w, h) }.traced();
        draw(&pen, w, h, &d["input"]);
        Self::same(d, &pen)
    }
    /// Compares what a pen has drawn with a recorded drawing.
    pub fn same(d: &Value, pen: &Pen) -> Result<(), String> {
        let size = (number(&d["width"]), number(&d["height"]));
        if size != (pen.width(), pen.height()) {
            return Err(format!("{}: {size:?} on the web, not {:?}", d["name"], (pen.width(), pen.height())));
        }
        compare(pen, &d["ops"], &Nested(&d["canvases"])).map_err(|e| format!("{} {}: {e}", d["name"], d["input"]))
    }
}
struct Nested<'a>(&'a Value);
impl Pictures for Nested<'_> {
    /// A picture file. Only trains outside of Korea draw one, which the port leaves out.
    fn image(&self, _: u64) -> Image {
        surface::Surface::new(1, 1).image()
    }
    fn canvas(&self, id: u64) -> Image {
        let d = &self.0[id as usize];
        let pen = Pen::new(number(&d["width"]), number(&d["height"])).measured_as_web();
        replay(&pen, &d["ops"], self);
        pen.image()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pen::{css, hex};

    const SEOUL: Stack = &["Seoul", "Apple SD Gothic Neo", "sans-serif"];

    fn sample(p: &Pen, y: f64) {
        p.save();
        p.translate(4., y);
        p.scale(2., 2.);
        p.set_fill_style(css("#f00"));
        p.begin_path();
        p.arc(8., 8., 4., 0., 2. * std::f64::consts::PI);
        p.fill();
        p.set_fill_style(Gradient::linear(0., 0., 10., 0.).stop(0., css("#fff")).stop(1., hex(0x112233)));
        p.set_font(Font::new(SEOUL, 700, 12.5));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.fill_text("옥수", 10., 8., 18.);
        p.fill_path(&Outline::svg("M0 0H4V4Z"));
        p.restore();
        p.fill_rect(0., 0., p.measure_text("ab").width, 1.);
    }
    fn web() -> Value {
        json!([["save"], ["translate", 4, 2], ["scale", 2, 2], ["=fillStyle", "#ff0000"], ["beginPath"],
            ["arc", 8, 8, 4, 0, 2. * std::f64::consts::PI], ["fill"],
            ["#gradient", 7, "linear", 0, 0, 10, 0], ["#stop", 7, 0, "white"], ["#stop", 7, 1, "#123"], ["=fillStyle", {"gradient": 7}],
            ["=font", "700 12.5px \"Seoul\",\"Apple SD Gothic Neo\",sans-serif"], ["=textAlign", "center"], ["=textBaseline", "middle"],
            ["fillText", "옥수", 10, 8, 18], ["#path", 3, [["svg", "M0 0H4V4Z"]]], ["fill", {"path": 3}], ["restore"], ["fillRect", 0, 0, 11, 1]])
    }

    #[test]
    fn native_calls_equal_the_operations_of_the_web() {
        let p = Pen::new(64., 32.).traced();
        sample(&p, 2.);
        compare(&p, &web(), &NoPictures).unwrap();
        let p = Pen::new(64., 32.).measured_as_web();
        sample(&p, 2.);
        let q = Pen::new(64., 32.);
        replay(&q, &web(), &NoPictures);
        assert_eq!(p.finish(), q.finish());
        let p = Pen::new(64., 32.).traced();
        sample(&p, 3.);
        assert!(compare(&p, &web(), &NoPictures).unwrap_err().starts_with("call 0"));
    }
}
