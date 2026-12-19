//! Drawing for ported code: every call goes straight to CoreGraphics or
//! CoreText. Colours and fonts are typed values, most of them constants.
//!
//! Units, defaults and the meaning of every call are those of a 2D canvas,
//! so that tests can compare them with the web one by one (`trace`).
#[cfg(feature = "trace")]
use super::trace::{self, Trace};
use super::{
    color::Color,
    ffi::{Matrix, Rect},
    font::{self, Spec},
    surface::{self, Ellipse, Image, Stroke, Surface},
    svg,
};
use std::{cell::RefCell, collections::HashMap, sync::Arc};

pub use super::color::{css, hex, rgba};

/// Font families in order of preference, as in CSS.
pub type Stack = &'static [&'static str];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Font {
    pub stack: Stack,
    pub weight: u16,
    pub size: f64,
    pub italic: bool,
}
impl Font {
    pub const fn new(stack: Stack, weight: u16, size: f64) -> Self {
        Self { stack, weight, size, italic: false }
    }
    fn spec(self) -> Spec {
        thread_local!(static STACKS: RefCell<HashMap<(usize, usize), Arc<[String]>>> = RefCell::default());
        let families = STACKS.with_borrow_mut(|m| {
            m.entry((self.stack.as_ptr() as usize, self.stack.len())).or_insert_with(|| self.stack.iter().map(|s| s.to_string()).collect()).clone()
        });
        Spec::new(families, f32::from(self.weight), self.italic, self.size as f32, false)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Baseline {
    #[default]
    Alphabetic,
    Middle,
    Top,
    Bottom,
    Hanging,
    Ideographic,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Cap {
    #[default]
    Butt,
    Round,
    Square,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Join {
    #[default]
    Miter,
    Round,
    Bevel,
}
/// `globalCompositeOperation`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Blend {
    #[default]
    SourceOver,
    SourceAtop,
    DestinationOver,
    DestinationOut,
    Multiply,
    Screen,
    Lighter,
}
impl Blend {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Blend::SourceOver => "source-over",
            Blend::SourceAtop => "source-atop",
            Blend::DestinationOver => "destination-over",
            Blend::DestinationOut => "destination-out",
            Blend::Multiply => "multiply",
            Blend::Screen => "screen",
            Blend::Lighter => "lighter",
        }
    }
}

/// Colour stops between two points or circles, in the coordinates of the
/// moment of drawing.
#[derive(Clone, Debug)]
pub struct Gradient(surface::Gradient);
impl Gradient {
    fn between(from: [f64; 3], to: [f64; 3]) -> Self {
        Self(surface::Gradient { from, to, stops: Vec::new(), premultiplied: false, matrix: Matrix::ONE })
    }
    pub fn linear(x: f64, y: f64, u: f64, v: f64) -> Self {
        Self::between([x, y, -1.], [u, v, -1.])
    }
    pub fn radial(x: f64, y: f64, r: f64, u: f64, v: f64, q: f64) -> Self {
        Self::between([x, y, r], [u, v, q])
    }
    pub fn add_color_stop(&mut self, at: f64, color: Color) {
        self.0.stops.push((at, color));
    }
    pub fn stop(mut self, at: f64, color: Color) -> Self {
        self.add_color_stop(at, color);
        self
    }
}

#[derive(Clone)]
pub struct Paint(pub(crate) surface::Paint);
impl From<Color> for Paint {
    fn from(c: Color) -> Self {
        Self(surface::Paint::Solid(c))
    }
}
impl From<Gradient> for Paint {
    fn from(g: Gradient) -> Self {
        Self(surface::Paint::Gradient(Arc::new(g.0)))
    }
}
impl From<&Gradient> for Paint {
    fn from(g: &Gradient) -> Self {
        g.clone().into()
    }
}
/// An image repeated in both directions.
impl From<&Image> for Paint {
    fn from(i: &Image) -> Self {
        Self(surface::Paint::Pattern(i.clone(), Matrix::ONE))
    }
}

/// Corner radii: one for all, or as in `roundRect`.
pub struct Radii([f64; 4]);
impl From<f64> for Radii {
    fn from(r: f64) -> Self {
        Self([r; 4])
    }
}
impl From<[f64; 1]> for Radii {
    fn from([a]: [f64; 1]) -> Self {
        Self([a; 4])
    }
}
impl From<[f64; 2]> for Radii {
    fn from([a, b]: [f64; 2]) -> Self {
        Self([a, b, a, b])
    }
}
impl From<[f64; 3]> for Radii {
    fn from([a, b, c]: [f64; 3]) -> Self {
        Self([a, b, c, b])
    }
}
impl From<[f64; 4]> for Radii {
    fn from(r: [f64; 4]) -> Self {
        Self(r)
    }
}

/// Path commands of the pen and of a stored outline. `$matrix` places them.
macro_rules! segments {
    ($path:ident, $matrix:expr) => {
        pub fn close_path(&mut self) {
            self.note("closePath", &[]);
            self.$path.close();
        }
        pub fn move_to(&mut self, x: f64, y: f64) {
            self.note("moveTo", &[x, y]);
            let m = $matrix(self);
            self.$path.move_to(m, x, y);
        }
        pub fn line_to(&mut self, x: f64, y: f64) {
            self.note("lineTo", &[x, y]);
            let m = $matrix(self);
            self.$path.line_to(m, x, y);
        }
        pub fn bezier_curve_to(&mut self, a: f64, b: f64, c: f64, d: f64, x: f64, y: f64) {
            self.note("bezierCurveTo", &[a, b, c, d, x, y]);
            let m = $matrix(self);
            self.$path.curve_to(m, [a, b, c, d, x, y]);
        }
        pub fn quadratic_curve_to(&mut self, a: f64, b: f64, x: f64, y: f64) {
            self.note("quadraticCurveTo", &[a, b, x, y]);
            let m = $matrix(self);
            self.$path.quad_to(m, [a, b, x, y]);
        }
        pub fn arc(&mut self, x: f64, y: f64, r: f64, from: f64, to: f64) {
            self.ellipse_ccw(x, y, r, r, 0., from, to, false);
        }
        pub fn arc_ccw(&mut self, x: f64, y: f64, r: f64, from: f64, to: f64, ccw: bool) {
            self.ellipse_ccw(x, y, r, r, 0., from, to, ccw);
        }
        pub fn ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, turn: f64, from: f64, to: f64) {
            self.ellipse_ccw(x, y, rx, ry, turn, from, to, false);
        }
        pub fn ellipse_ccw(&mut self, x: f64, y: f64, rx: f64, ry: f64, turn: f64, from: f64, to: f64, ccw: bool) {
            self.note("ellipse", &[x, y, rx, ry, turn, from, to, f64::from(u8::from(ccw))]);
            let m = $matrix(self);
            self.$path.ellipse(m, Ellipse { x, y, rx, ry, turn, from, to, ccw });
        }
        pub fn arc_to(&mut self, a: f64, b: f64, c: f64, d: f64, r: f64) {
            self.note("arcTo", &[a, b, c, d, r]);
            let m = $matrix(self);
            self.$path.arc_to(m, [a, b, c, d, r]);
        }
        pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
            self.note("rect", &[x, y, w, h]);
            let m = $matrix(self);
            self.$path.rect(m, Rect { x, y, w, h });
        }
        pub fn round_rect(&mut self, x: f64, y: f64, w: f64, h: f64, radii: impl Into<Radii>) {
            let r = radii.into().0;
            self.note("roundRect", &[x, y, w, h, r[0], r[1], r[2], r[3]]);
            let m = $matrix(self);
            self.$path.round_rect(m, Rect { x, y, w, h }, r.map(|r| [r, r]));
        }
    };
}

/// A path kept for later, `Path2D` of the web.
#[derive(Default)]
pub struct Outline {
    path: surface::Path,
    #[cfg(feature = "trace")]
    pub(crate) steps: Vec<serde_json::Value>,
}
impl Outline {
    /// The `d` attribute of an SVG path.
    pub fn svg(d: &str) -> Self {
        Self {
            path: svg::path(d),
            #[cfg(feature = "trace")]
            steps: vec![serde_json::json!(["svg", d])],
        }
    }
    segments!(path, |_: &Self| Matrix::ONE);
    #[cfg(feature = "trace")]
    fn note(&mut self, name: &str, args: &[f64]) {
        self.steps.push(trace::step(name, args, Matrix::ONE));
    }
    #[cfg(not(feature = "trace"))]
    #[inline(always)]
    fn note(&mut self, _: &str, _: &[f64]) {}
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextMetrics {
    pub width: f64,
    pub actual_bounding_box_left: f64,
    pub actual_bounding_box_right: f64,
    pub actual_bounding_box_ascent: f64,
    pub actual_bounding_box_descent: f64,
}

/// A finished drawing: straight RGBA in packed rows, the first one on top.
#[derive(Clone, Debug, PartialEq)]
pub struct Bitmap {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

#[derive(Clone)]
pub(crate) struct State {
    pub fill: Paint,
    pub line: Paint,
    pub stroke: Stroke,
    pub font: Font,
    pub align: Align,
    pub baseline: Baseline,
    pub alpha: f64,
    pub blend: Blend,
    pub shadow: (f64, f64, f64, Color),
    #[cfg(feature = "trace")]
    pub clips: usize,
}

/// A drawing in progress. The methods take `&self`, so closures can hold a
/// pen while the code around them draws too.
pub struct Pen(RefCell<Inner>);
// SAFETY: CoreGraphics contexts, images, paths and colours may be used from
// any thread, by one at a time. `Pen` is not `Sync`, and it shares nothing
// with other threads but such objects and `Arc`s.
unsafe impl Send for Pen {}
impl Pen {
    /// A clear canvas.
    #[cfg_attr(feature = "trace", track_caller)]
    pub fn new(width: f64, height: f64) -> Self {
        Self(RefCell::new(Inner::on(Surface::new(width as usize, height as usize))))
    }
    /// Shown as it is, not as a texture: the letters look like those of the
    /// interface around the picture, with its letter spacing.
    pub fn screen(width: f64, height: f64, spacing: f64) -> Self {
        let pen = Self::new(width, height);
        let mut p = pen.0.borrow_mut();
        p.surface.smooth_text(false);
        p.surface.as_canvas();
        p.spacing = spacing;
        drop(p);
        pen
    }
    /// A black canvas without alpha.
    #[cfg_attr(feature = "trace", track_caller)]
    pub fn opaque(width: f64, height: f64) -> Self {
        Self(RefCell::new(Inner::on(Surface::opaque(width as usize, height as usize))))
    }
    /// Straight RGBA of a part of the canvas, for an upload.
    pub fn bitmap(&self, x: usize, y: usize, width: usize, height: usize) -> Bitmap {
        let pen = self.0.borrow();
        Bitmap { width, height, pixels: pen.surface.read(x as i32, y as i32, width, height) }
    }
    pub fn finish(self) -> Bitmap {
        let (w, h) = { let s = &self.0.borrow().surface; (s.width, s.height) };
        self.bitmap(0, 0, w, h)
    }
    pub fn width(&self) -> f64 {
        self.0.borrow().width()
    }
    pub fn height(&self) -> f64 {
        self.0.borrow().height()
    }
    /// The present picture, to be drawn into another one or repeated.
    pub fn image(&self) -> Image {
        self.0.borrow().image()
    }
    pub fn save(&self) {
        self.0.borrow_mut().save();
    }
    pub fn restore(&self) {
        self.0.borrow_mut().restore();
    }
    pub fn transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.0.borrow_mut().transform(a, b, c, d, e, f);
    }
    pub fn set_transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.0.borrow_mut().set_transform(a, b, c, d, e, f);
    }
    pub fn translate(&self, x: f64, y: f64) {
        self.0.borrow_mut().translate(x, y);
    }
    pub fn scale(&self, x: f64, y: f64) {
        self.0.borrow_mut().scale(x, y);
    }
    pub fn rotate(&self, t: f64) {
        self.0.borrow_mut().rotate(t);
    }
    pub fn set_fill_style(&self, v: impl Into<Paint>) {
        self.0.borrow_mut().set_fill_style(v);
    }
    pub fn set_stroke_style(&self, v: impl Into<Paint>) {
        self.0.borrow_mut().set_stroke_style(v);
    }
    pub fn set_line_width(&self, v: f64) {
        self.0.borrow_mut().set_line_width(v);
    }
    pub fn set_line_cap(&self, v: Cap) {
        self.0.borrow_mut().set_line_cap(v);
    }
    pub fn set_line_join(&self, v: Join) {
        self.0.borrow_mut().set_line_join(v);
    }
    pub fn set_miter_limit(&self, v: f64) {
        self.0.borrow_mut().set_miter_limit(v);
    }
    pub fn set_line_dash(&self, dash: &[f64]) {
        self.0.borrow_mut().set_line_dash(dash);
    }
    pub fn set_line_dash_offset(&self, v: f64) {
        self.0.borrow_mut().set_line_dash_offset(v);
    }
    pub fn set_font(&self, v: Font) {
        self.0.borrow_mut().set_font(v);
    }
    pub fn set_text_align(&self, v: Align) {
        self.0.borrow_mut().set_text_align(v);
    }
    pub fn set_text_baseline(&self, v: Baseline) {
        self.0.borrow_mut().set_text_baseline(v);
    }
    pub fn set_global_alpha(&self, v: f64) {
        self.0.borrow_mut().set_global_alpha(v);
    }
    pub fn global_alpha(&self) -> f64 {
        self.0.borrow().global_alpha()
    }
    pub fn set_blend(&self, v: Blend) {
        self.0.borrow_mut().set_blend(v);
    }
    /// Offset and blur are pixels of the canvas, whatever the transform.
    pub fn set_shadow(&self, x: f64, y: f64, blur: f64, color: Color) {
        self.0.borrow_mut().set_shadow(x, y, blur, color);
    }
    pub fn set_shadow_color(&self, v: Color) {
        self.0.borrow_mut().set_shadow_color(v);
    }
    pub fn set_shadow_blur(&self, v: f64) {
        self.0.borrow_mut().set_shadow_blur(v);
    }
    pub fn set_shadow_offset_x(&self, v: f64) {
        self.0.borrow_mut().set_shadow_offset_x(v);
    }
    pub fn set_shadow_offset_y(&self, v: f64) {
        self.0.borrow_mut().set_shadow_offset_y(v);
    }
    pub fn begin_path(&self) {
        self.0.borrow_mut().begin_path();
    }
    pub fn fill(&self) {
        self.0.borrow_mut().fill();
    }
    pub fn fill_even_odd(&self) {
        self.0.borrow_mut().fill_even_odd();
    }
    pub fn fill_path(&self, outline: &Outline) {
        self.0.borrow_mut().fill_path(outline);
    }
    pub fn fill_path_even_odd(&self, outline: &Outline) {
        self.0.borrow_mut().fill_path_even_odd(outline);
    }
    pub fn stroke(&self) {
        self.0.borrow_mut().stroke();
    }
    pub fn stroke_path(&self, outline: &Outline) {
        self.0.borrow_mut().stroke_path(outline);
    }
    pub fn clip(&self) {
        self.0.borrow_mut().clip();
    }
    pub fn clip_path(&self, outline: &Outline) {
        self.0.borrow_mut().clip_path(outline);
    }
    pub fn fill_rect(&self, x: f64, y: f64, w: f64, h: f64) {
        self.0.borrow_mut().fill_rect(x, y, w, h);
    }
    pub fn stroke_rect(&self, x: f64, y: f64, w: f64, h: f64) {
        self.0.borrow_mut().stroke_rect(x, y, w, h);
    }
    pub fn clear_rect(&self, x: f64, y: f64, w: f64, h: f64) {
        self.0.borrow_mut().clear_rect(x, y, w, h);
    }
    /// `max` condenses wider text. `None` leaves it as it is.
    pub fn fill_text(&self, text: &str, x: f64, y: f64, max: impl Into<Option<f64>>) {
        self.0.borrow_mut().fill_text(text, x, y, max);
    }
    pub fn stroke_text(&self, text: &str, x: f64, y: f64, max: impl Into<Option<f64>>) {
        self.0.borrow_mut().stroke_text(text, x, y, max);
    }
    pub fn measure_text(&self, text: &str) -> TextMetrics {
        self.0.borrow().measure_text(text)
    }
    pub fn draw_image(&self, image: &Image, x: f64, y: f64) {
        self.0.borrow_mut().draw_image(image, x, y);
    }
    pub fn draw_image_sized(&self, image: &Image, x: f64, y: f64, w: f64, h: f64) {
        self.0.borrow_mut().draw_image_sized(image, x, y, w, h);
    }
    /// Put a surface under everything drawn later, in pixels, see
    /// `Surface::lay`. Not part of a trace.
    pub fn lay(&self, from: &Surface, [x, y, w, h]: [f64; 4]) {
        self.0.borrow_mut().surface.lay(from, Rect { x, y, w, h });
    }
    /// The pixels, when nothing is drawn any more.
    pub fn into_surface(self) -> Surface {
        #[cfg(feature = "trace")]
        {
            // The trace is kept when the rest is dropped, so the surface
            // cannot be moved out.
            let mut inner = self.0.into_inner();
            let (w, h) = (inner.width(), inner.height());
            trace::dropped(w, h, &mut inner.trace);
            inner.trace.on = false;
            std::mem::replace(&mut inner.surface, Surface::new(1, 1))
        }
        #[cfg(not(feature = "trace"))]
        self.0.into_inner().surface
    }
    /// The part `from` of an image into the rectangle `to`.
    pub fn draw_image_part(&self, image: &Image, from: [f64; 4], to: [f64; 4]) {
        self.0.borrow_mut().draw_image_part(image, from, to);
    }
    /// Straight RGBA of a rectangle, clear outside of the canvas.
    pub fn read(&self, x: i32, y: i32, w: usize, h: usize) -> Vec<u8> {
        self.0.borrow().read(x, y, w, h)
    }
    /// Replaces pixels with straight RGBA in rows of `w`, regardless of
    /// transform and clip.
    pub fn write_pixels(&self, data: &[u8], x: i32, y: i32, w: usize) {
        self.0.borrow_mut().write_pixels(data, x, y, w);
    }
    pub fn close_path(&self) {
        self.0.borrow_mut().close_path();
    }
    pub fn move_to(&self, x: f64, y: f64) {
        self.0.borrow_mut().move_to(x, y);
    }
    pub fn line_to(&self, x: f64, y: f64) {
        self.0.borrow_mut().line_to(x, y);
    }
    pub fn bezier_curve_to(&self, a: f64, b: f64, c: f64, d: f64, x: f64, y: f64) {
        self.0.borrow_mut().bezier_curve_to(a, b, c, d, x, y);
    }
    pub fn quadratic_curve_to(&self, a: f64, b: f64, x: f64, y: f64) {
        self.0.borrow_mut().quadratic_curve_to(a, b, x, y);
    }
    pub fn arc(&self, x: f64, y: f64, r: f64, from: f64, to: f64) {
        self.0.borrow_mut().arc(x, y, r, from, to);
    }
    pub fn arc_ccw(&self, x: f64, y: f64, r: f64, from: f64, to: f64, ccw: bool) {
        self.0.borrow_mut().arc_ccw(x, y, r, from, to, ccw);
    }
    pub fn ellipse(&self, x: f64, y: f64, rx: f64, ry: f64, turn: f64, from: f64, to: f64) {
        self.0.borrow_mut().ellipse(x, y, rx, ry, turn, from, to);
    }
    pub fn ellipse_ccw(&self, x: f64, y: f64, rx: f64, ry: f64, turn: f64, from: f64, to: f64, ccw: bool) {
        self.0.borrow_mut().ellipse_ccw(x, y, rx, ry, turn, from, to, ccw);
    }
    pub fn arc_to(&self, a: f64, b: f64, c: f64, d: f64, r: f64) {
        self.0.borrow_mut().arc_to(a, b, c, d, r);
    }
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64) {
        self.0.borrow_mut().rect(x, y, w, h);
    }
    pub fn round_rect(&self, x: f64, y: f64, w: f64, h: f64, radii: impl Into<Radii>) {
        self.0.borrow_mut().round_rect(x, y, w, h, radii);
    }
}
#[cfg(feature = "trace")]
impl Pen {
    /// A pen for a comparison. It writes down the calls and draws nothing.
    pub fn traced(self) -> Self {
        self.0.borrow_mut().trace.dry = true;
        self.measured_as_web()
    }
    /// Measures text and reads pixels as the recorded web code did.
    pub fn measured_as_web(self) -> Self {
        {
            let trace = &mut self.0.borrow_mut().trace;
            (trace.on, trace.made) = (true, None);
        }
        self
    }
    pub fn calls(&self) -> Vec<serde_json::Value> {
        self.0.borrow().trace.calls.clone()
    }
}

#[cfg(feature = "trace")]
impl Drop for Inner {
    fn drop(&mut self) {
        let (w, h) = (self.width(), self.height());
        trace::dropped(w, h, &mut self.trace);
    }
}

/// The state behind a pen.
struct Inner {
    surface: Surface,
    /// Added after every letter.
    spacing: f64,
    state: State,
    stack: Vec<State>,
    /// Device coordinates: points keep the transform of their own time.
    path: surface::Path,
    #[cfg(feature = "trace")]
    pub(crate) trace: Trace,
}
const SANS: Stack = &["sans-serif"];

impl Inner {
    #[cfg_attr(feature = "trace", track_caller)]
    fn on(mut surface: Surface) -> Self {
        surface.smooth_text(true);
        Self {
            surface,
            spacing: 0.,
            state: State {
                fill: Color::BLACK.into(),
                line: Color::BLACK.into(),
                stroke: Stroke::default(),
                font: Font::new(SANS, 400, 10.),
                align: Align::Left,
                baseline: Baseline::Alphabetic,
                alpha: 1.,
                blend: Blend::SourceOver,
                shadow: (0., 0., 0., Color::CLEAR),
                #[cfg(feature = "trace")]
                clips: 0,
            },
            stack: Vec::new(),
            path: surface::Path::default(),
            #[cfg(feature = "trace")]
            trace: Trace::begin(),
        }
    }
    fn width(&self) -> f64 {
        self.surface.width as f64
    }
    fn height(&self) -> f64 {
        self.surface.height as f64
    }
    /// The present picture, to be drawn into another one or repeated.
    fn image(&self) -> Image {
        self.surface.image()
    }

    fn save(&mut self) {
        self.stack.push(self.state.clone());
        self.surface.save();
    }
    fn restore(&mut self) {
        if let Some(s) = self.stack.pop() {
            self.state = s;
            self.surface.restore();
        }
    }
    fn transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.surface.concat(Matrix::new(a, b, c, d, e, f));
    }
    fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.surface.set_matrix(Matrix::new(a, b, c, d, e, f));
    }
    fn translate(&mut self, x: f64, y: f64) {
        self.surface.concat(Matrix::translate(x, y));
    }
    fn scale(&mut self, x: f64, y: f64) {
        self.surface.concat(Matrix::scale(x, y));
    }
    fn rotate(&mut self, t: f64) {
        self.surface.concat(Matrix::rotate(t));
    }

    fn set_fill_style(&mut self, v: impl Into<Paint>) {
        self.state.fill = v.into();
    }
    fn set_stroke_style(&mut self, v: impl Into<Paint>) {
        self.state.line = v.into();
    }
    fn set_line_width(&mut self, v: f64) {
        if v.is_finite() && v > 0. {
            self.state.stroke.width = v;
        }
    }
    fn set_line_cap(&mut self, v: Cap) {
        self.state.stroke.cap = v as i32;
    }
    fn set_line_join(&mut self, v: Join) {
        self.state.stroke.join = v as i32;
    }
    fn set_miter_limit(&mut self, v: f64) {
        self.state.stroke.miter = v;
    }
    fn set_line_dash(&mut self, dash: &[f64]) {
        self.state.stroke.dash = if dash.len() % 2 == 1 { dash.repeat(2) } else { dash.to_vec() };
    }
    fn set_line_dash_offset(&mut self, v: f64) {
        self.state.stroke.phase = v;
    }
    fn set_font(&mut self, v: Font) {
        self.state.font = v;
    }
    fn set_text_align(&mut self, v: Align) {
        self.state.align = v;
    }
    fn set_text_baseline(&mut self, v: Baseline) {
        self.state.baseline = v;
    }
    fn set_global_alpha(&mut self, v: f64) {
        self.state.alpha = v;
        self.surface.alpha(v);
    }
    fn global_alpha(&self) -> f64 {
        self.state.alpha
    }
    fn set_blend(&mut self, v: Blend) {
        self.state.blend = v;
        self.surface.blend(v.name());
    }
    /// Offset and blur are pixels of the canvas, whatever the transform.
    fn set_shadow(&mut self, x: f64, y: f64, blur: f64, color: Color) {
        self.state.shadow = (x, y, blur, color);
        self.surface.shadow(x, y, blur, color);
    }
    fn set_shadow_color(&mut self, v: Color) {
        let (x, y, blur, _) = self.state.shadow;
        self.set_shadow(x, y, blur, v);
    }
    fn set_shadow_blur(&mut self, v: f64) {
        let (x, y, _, color) = self.state.shadow;
        self.set_shadow(x, y, v, color);
    }
    fn set_shadow_offset_x(&mut self, v: f64) {
        let (_, y, blur, color) = self.state.shadow;
        self.set_shadow(v, y, blur, color);
    }
    fn set_shadow_offset_y(&mut self, v: f64) {
        let (x, _, blur, color) = self.state.shadow;
        self.set_shadow(x, v, blur, color);
    }

    fn begin_path(&mut self) {
        self.path = surface::Path::default();
        #[cfg(feature = "trace")]
        self.trace.path.clear();
    }
    segments!(path, |p: &Self| p.surface.matrix);

    /// The paint in device coordinates, for a path which already is.
    fn placed(&self, paint: &Paint) -> surface::Paint {
        let m = self.surface.matrix;
        match &paint.0 {
            surface::Paint::Gradient(g) => surface::Paint::Gradient(Arc::new(surface::Gradient { matrix: m, ..(**g).clone() })),
            surface::Paint::Pattern(i, _) => surface::Paint::Pattern(i.clone(), m),
            solid => solid.clone(),
        }
    }
    fn fill(&mut self) {
        self.fill_with(false);
    }
    fn fill_even_odd(&mut self) {
        self.fill_with(true);
    }
    fn fill_with(&mut self, even_odd: bool) {
        self.draw(if even_odd { "fillEvenOdd" } else { "fill" }, Shape::Current, false);
        if self.dry() {
            return;
        }
        let (paint, m) = (self.placed(&self.state.fill), self.surface.matrix);
        self.surface.set_matrix(Matrix::ONE);
        self.surface.fill(&self.path, &paint, even_odd);
        self.surface.set_matrix(m);
    }
    fn fill_path(&mut self, outline: &Outline) {
        self.draw("fill", Shape::Outline(outline), false);
        if self.dry() {
            return;
        }
        self.surface.fill(&outline.path, &self.state.fill.0, false);
    }
    fn fill_path_even_odd(&mut self, outline: &Outline) {
        self.draw("fillEvenOdd", Shape::Outline(outline), false);
        if self.dry() {
            return;
        }
        self.surface.fill(&outline.path, &self.state.fill.0, true);
    }
    fn stroke(&mut self) {
        self.draw("stroke", Shape::Current, true);
        if self.dry() {
            return;
        }
        if let Some(back) = self.surface.matrix.inverse() {
            let path = self.path.transformed(back);
            self.surface.stroke(&path, &self.state.line.0, &self.state.stroke);
        }
    }
    fn stroke_path(&mut self, outline: &Outline) {
        self.draw("stroke", Shape::Outline(outline), true);
        if self.dry() {
            return;
        }
        self.surface.stroke(&outline.path, &self.state.line.0, &self.state.stroke);
    }
    fn clip(&mut self) {
        self.draw("clip", Shape::Current, false);
        if self.dry() {
            return;
        }
        let m = self.surface.matrix;
        self.surface.set_matrix(Matrix::ONE);
        self.surface.clip(&self.path, false);
        self.surface.set_matrix(m);
    }
    fn clip_path(&mut self, outline: &Outline) {
        self.draw("clip", Shape::Outline(outline), false);
        if self.dry() {
            return;
        }
        self.surface.clip(&outline.path, false);
    }
    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.draw("fillRect", Shape::Numbers(&[x, y, w, h]), false);
        if self.dry() {
            return;
        }
        self.surface.fill_rect(Rect { x, y, w, h }, &self.state.fill.0);
    }
    fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.draw("strokeRect", Shape::Numbers(&[x, y, w, h]), true);
        if self.dry() {
            return;
        }
        let mut path = surface::Path::default();
        path.rect(Matrix::ONE, Rect { x, y, w, h });
        self.surface.stroke(&path, &self.state.line.0, &self.state.stroke);
    }
    fn clear_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.draw("clearRect", Shape::Numbers(&[x, y, w, h]), false);
        if self.dry() {
            return;
        }
        self.surface.clear(Rect { x, y, w, h });
    }

    /// `max` condenses wider text. `None` leaves it as it is.
    fn fill_text(&mut self, text: &str, x: f64, y: f64, max: impl Into<Option<f64>>) {
        self.write(text, x, y, max.into(), false);
    }
    fn stroke_text(&mut self, text: &str, x: f64, y: f64, max: impl Into<Option<f64>>) {
        self.write(text, x, y, max.into(), true);
    }
    fn write(&mut self, text: &str, x: f64, y: f64, max: Option<f64>, outlined: bool) {
        self.draw(if outlined { "strokeText" } else { "fillText" }, Shape::Text(text, x, y, max), outlined);
        if self.dry() {
            return;
        }
        let limit = max.unwrap_or(f64::INFINITY);
        if !(x.is_finite() && y.is_finite()) || limit.is_nan() || limit <= 0. {
            return;
        }
        let spec = self.state.font.spec();
        let shape = font::words(&spec, &clean(text));
        let gap = self.spacing;
        let width = f64::from(shape.width()) + gap * (shape.pen.len() - 1) as f64;
        let k = if width > limit { limit / width } else { 1. };
        let x = x - width * k * self.state.align.share();
        let y = y + shift(&spec, self.state.baseline);
        let m = self.surface.matrix;
        let (mut tx, mut ty) = (x, y);
        if k != 1. {
            self.surface.concat(Matrix::new(k, 0., 0., 1., x, y));
            (tx, ty) = (0., 0.);
        }
        if outlined {
            let path = surface::outline(&shape, tx, ty, gap);
            self.surface.stroke(&path, &self.state.line.0, &self.state.stroke);
        } else {
            self.surface.text(&shape, tx, ty, gap, &self.state.fill.0);
        }
        self.surface.set_matrix(m);
    }
    fn measure_text(&self, text: &str) -> TextMetrics {
        #[cfg(feature = "trace")]
        if self.trace.on {
            return trace::estimate(self.state.font.size, text);
        }
        let spec = self.state.font.spec();
        let shape = font::words(&spec, &clean(text));
        let gaps = self.spacing * (shape.pen.len() - 1) as f64;
        let width = f64::from(shape.width()) + gaps;
        let dx = width * self.state.align.share();
        let dy = shift(&spec, self.state.baseline);
        let ink = shape
            .runs
            .iter()
            .filter_map(font::Run::ink)
            .reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
            .unwrap_or_default();
        TextMetrics {
            width,
            actual_bounding_box_left: dx - ink[0],
            actual_bounding_box_right: ink[2] - dx + (gaps - self.spacing).min(gaps.max(0.)),
            actual_bounding_box_ascent: -ink[1] - dy,
            actual_bounding_box_descent: ink[3] + dy,
        }
    }

    fn draw_image(&mut self, image: &Image, x: f64, y: f64) {
        self.draw_image_sized(image, x, y, image.width() as f64, image.height() as f64);
    }
    fn draw_image_sized(&mut self, image: &Image, x: f64, y: f64, w: f64, h: f64) {
        let whole = [0., 0., image.width() as f64, image.height() as f64];
        self.draw_image_part(image, whole, [x, y, w, h]);
    }
    /// The part `from` of an image into the rectangle `to`.
    fn draw_image_part(&mut self, image: &Image, from: [f64; 4], to: [f64; 4]) {
        self.draw("drawImage", Shape::Image(image, from, to), false);
        if self.dry() {
            return;
        }
        let rect = |[x, y, w, h]: [f64; 4]| Rect { x, y, w, h };
        let (part, to) = (rect(from), rect(to));
        if to.w == 0. || to.h == 0. || part.w <= 0. || part.h <= 0. {
            return;
        }
        if from == [0., 0., image.width() as f64, image.height() as f64] {
            self.surface.image_in(image, to, 3);
        } else {
            self.surface.image_part(image, part, to, 3);
        }
    }

    /// Straight RGBA of a rectangle, clear outside of the canvas.
    fn read(&self, x: i32, y: i32, w: usize, h: usize) -> Vec<u8> {
        #[cfg(feature = "trace")]
        if self.trace.on {
            return vec![0; w * h * 4];
        }
        self.surface.read(x, y, w, h)
    }
    /// Replaces pixels with straight RGBA in rows of `w`, regardless of
    /// transform and clip.
    fn write_pixels(&mut self, data: &[u8], x: i32, y: i32, w: usize) {
        self.draw("putImageData", Shape::Pixels(data, x, y, w), false);
        if self.dry() {
            return;
        }
        self.surface.write(data, x, y, w);
    }

    #[cfg(feature = "trace")]
    fn note(&mut self, name: &str, args: &[f64]) {
        if self.trace.on {
            let step = trace::step(name, args, self.surface.matrix);
            self.trace.path.push(step);
        }
    }
    #[cfg(not(feature = "trace"))]
    #[inline(always)]
    fn note(&mut self, _: &str, _: &[f64]) {}
    /// Only the trace is wanted.
    #[cfg(feature = "trace")]
    fn dry(&self) -> bool {
        self.trace.dry
    }
    #[cfg(not(feature = "trace"))]
    #[inline(always)]
    fn dry(&self) -> bool {
        false
    }
    #[cfg(feature = "trace")]
    fn draw(&mut self, name: &'static str, shape: Shape, line: bool) {
        self.trace.draw(name, shape, line, &mut self.state, self.surface.matrix);
    }
    #[cfg(not(feature = "trace"))]
    #[inline(always)]
    fn draw(&mut self, _: &'static str, _: Shape, _: bool) {}
}

/// What a traced call draws.
#[cfg_attr(not(feature = "trace"), allow(dead_code))]
pub(crate) enum Shape<'a> {
    Current,
    Outline(&'a Outline),
    Numbers(&'a [f64]),
    Text(&'a str, f64, f64, Option<f64>),
    Image(&'a Image, [f64; 4], [f64; 4]),
    Pixels(&'a [u8], i32, i32, usize),
}

impl Align {
    fn share(self) -> f64 {
        match self {
            Align::Left => 0.,
            Align::Center => 0.5,
            Align::Right => 1.,
        }
    }
}

/// Canvas turns every white space into a plain space.
fn clean(text: &str) -> std::borrow::Cow<'_, str> {
    const SPACE: [char; 5] = ['\t', '\n', '\r', '\u{b}', '\u{c}'];
    if text.contains(SPACE) { text.replace(SPACE, " ").into() } else { text.into() }
}
/// Distance from the requested baseline down to the alphabetic one.
fn shift(spec: &Spec, baseline: Baseline) -> f64 {
    super::context::shift(spec, baseline as u8)
}
