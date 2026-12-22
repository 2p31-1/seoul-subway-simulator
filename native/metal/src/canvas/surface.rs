//! A premultiplied RGBA bitmap and the drawing operations on it.
use super::{
    color::Color,
    ffi::*,
    font::{Font, Run, Shape},
};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Image(pub Cf);
impl Image {
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let source = Cf::own(unsafe {
            CGImageSourceCreateWithData(data(bytes).0, std::ptr::null())
        })?;
        Cf::own(unsafe { CGImageSourceCreateImageAtIndex(source.0, 0, std::ptr::null()) }).map(Self)
    }
    pub fn width(&self) -> usize {
        unsafe { CGImageGetWidth(self.0.0) }
    }
    pub fn height(&self) -> usize {
        unsafe { CGImageGetHeight(self.0.0) }
    }
}

pub struct Path(pub Cf);
impl Default for Path {
    fn default() -> Self {
        Self(Cf::own(unsafe { CGPathCreateMutable() }).unwrap())
    }
}
/// Bezier handle length for a quarter circle.
const KAPPA: f64 = 0.552_284_749_830_793_6;
impl Path {
    pub fn empty(&self) -> bool {
        unsafe { CGPathIsEmpty(self.0.0) }
    }
    pub fn bounds(&self) -> Rect {
        unsafe { CGPathGetBoundingBox(self.0.0) }
    }
    pub fn at(&self) -> (f64, f64) {
        let p = unsafe { CGPathGetCurrentPoint(self.0.0) };
        (p.x, p.y)
    }
    /// Length of all segments, curves within about a thousandth.
    pub fn length(&self) -> f64 {
        struct Walk {
            total: f64,
            at: Point,
            start: Point,
        }
        unsafe extern "C" fn step(walk: *mut std::ffi::c_void, e: *const Element) {
            let (walk, e) = unsafe { (&mut *walk.cast::<Walk>(), &*e) };
            let p = |i: usize| unsafe { *e.points.add(i) };
            let from = walk.at;
            let mut go = |to: Point| {
                walk.total += (to.x - walk.at.x).hypot(to.y - walk.at.y);
                walk.at = to;
            };
            match e.kind {
                0 => {
                    walk.at = p(0);
                    walk.start = p(0);
                }
                1 => go(p(0)),
                2 | 3 => {
                    let n = if e.kind == 2 { 2 } else { 3 };
                    for i in 1..=32 {
                        let t = f64::from(i) / 32.;
                        let mut c = [from, p(0), p(1), if n == 3 { p(2) } else { p(1) }];
                        for k in (1..=n).rev() {
                            for j in 0..k {
                                c[j].x += (c[j + 1].x - c[j].x) * t;
                                c[j].y += (c[j + 1].y - c[j].y) * t;
                            }
                        }
                        go(c[0]);
                    }
                }
                _ => {
                    let start = walk.start;
                    go(start);
                }
            }
        }
        let mut walk = Walk {
            total: 0.,
            at: Point::default(),
            start: Point::default(),
        };
        unsafe { CGPathApply(self.0.0, (&raw mut walk).cast(), step) };
        walk.total
    }
    pub fn transformed(&self, m: Matrix) -> Self {
        Self(Cf::own(unsafe { CGPathCreateMutableCopyByTransformingPath(self.0.0, &m) }).unwrap())
    }
    /// This shape with its edge, a stroke of this width.
    fn widened(self, width: f64) -> Option<Self> {
        if width <= 0. {
            return Some(self);
        }
        let stroke = |p: &Self| Some(Self(Cf::own(unsafe { CGPathCreateCopyByStrokingPath(p.0.0, std::ptr::null(), width, 0, 0, 4.) })?));
        let mut edge = stroke(&self)?;
        // Where the two turn in opposite ways they would cancel out. The
        // outlines of TrueType fonts turn the other way than those of others.
        if edge.turning() * self.turning() < 0. {
            let mirror = Matrix::scale(1., -1.);
            edge = stroke(&self.transformed(mirror))?.transformed(mirror);
        }
        let mut out = Path::default();
        out.add(&self, Matrix::ONE);
        out.add(&edge, Matrix::ONE);
        Some(out)
    }
    /// The sign tells which way the outlines turn: twice the area of their
    /// corners, with the control points of the curves.
    fn turning(&self) -> f64 {
        unsafe extern "C" fn step(walk: *mut std::ffi::c_void, e: *const Element) {
            let ((sum, at, start), e) = unsafe { (&mut *walk.cast::<(f64, Point, Point)>(), &*e) };
            let mut go = |p: Point| {
                *sum += at.x * p.y - p.x * at.y;
                *at = p;
            };
            match e.kind {
                0 => {
                    go(*start);
                    *start = unsafe { *e.points };
                    *at = *start;
                }
                4.. => go(*start),
                n => (0..n as usize).for_each(|i| go(unsafe { *e.points.add(i) })),
            }
        }
        let mut walk = (0., Point::default(), Point::default());
        unsafe { CGPathApply(self.0.0, (&raw mut walk).cast(), step) };
        walk.0
    }
    pub fn add(&mut self, other: &Path, m: Matrix) {
        unsafe { CGPathAddPath(self.0.0, &m, other.0.0) }
    }
    pub fn move_to(&mut self, m: Matrix, x: f64, y: f64) {
        unsafe { CGPathMoveToPoint(self.0.0, &m, x, y) }
    }
    pub fn line_to(&mut self, m: Matrix, x: f64, y: f64) {
        if self.empty() {
            return self.move_to(m, x, y);
        }
        unsafe { CGPathAddLineToPoint(self.0.0, &m, x, y) }
    }
    pub fn curve_to(&mut self, m: Matrix, [a, b, c, d, x, y]: [f64; 6]) {
        if self.empty() {
            self.move_to(m, a, b);
        }
        unsafe { CGPathAddCurveToPoint(self.0.0, &m, a, b, c, d, x, y) }
    }
    pub fn quad_to(&mut self, m: Matrix, [cx, cy, x, y]: [f64; 4]) {
        if self.empty() {
            self.move_to(m, cx, cy);
        }
        let (px, py) = self.at();
        let (ex, ey) = m.apply(x, y);
        let (qx, qy) = m.apply(cx, cy);
        let third = |a: f64, b: f64| a + (b - a) * 2. / 3.;
        self.curve_to(
            Matrix::ONE,
            [
                third(px, qx),
                third(py, qy),
                third(ex, qx),
                third(ey, qy),
                ex,
                ey,
            ],
        );
    }
    pub fn close(&mut self) {
        if !self.empty() {
            unsafe { CGPathCloseSubpath(self.0.0) }
        }
    }
    pub fn rect(&mut self, m: Matrix, r: Rect) {
        self.move_to(m, r.x, r.y);
        self.line_to(m, r.x + r.w, r.y);
        self.line_to(m, r.x + r.w, r.y + r.h);
        self.line_to(m, r.x, r.y + r.h);
        self.close();
        self.move_to(m, r.x, r.y);
    }
    /// Radii clockwise from the top left corner as (horizontal, vertical).
    pub fn round_rect(&mut self, m: Matrix, r: Rect, radii: [[f64; 2]; 4]) {
        let Rect { x, y, w, h } = r;
        // Shrink all corners together when two of them would overlap.
        let mut k: f64 = 1.;
        for (side, a, b, axis) in [(w, 0, 1, 0), (h, 1, 2, 1), (w, 2, 3, 0), (h, 3, 0, 1)] {
            let sum = radii[a][axis] + radii[b][axis];
            if sum > side.abs() {
                k = k.min(side.abs() / sum);
            }
        }
        let [a, b, c, d] = radii.map(|v| [v[0] * k * w.signum(), v[1] * k * h.signum()]);
        let n = 1. - KAPPA;
        self.move_to(m, x + a[0], y);
        self.line_to(m, x + w - b[0], y);
        self.curve_to(
            m,
            [x + w - b[0] * n, y, x + w, y + b[1] * n, x + w, y + b[1]],
        );
        self.line_to(m, x + w, y + h - c[1]);
        self.curve_to(
            m,
            [
                x + w,
                y + h - c[1] * n,
                x + w - c[0] * n,
                y + h,
                x + w - c[0],
                y + h,
            ],
        );
        self.line_to(m, x + d[0], y + h);
        self.curve_to(
            m,
            [x + d[0] * n, y + h, x, y + h - d[1] * n, x, y + h - d[1]],
        );
        self.line_to(m, x, y + a[1]);
        self.curve_to(m, [x, y + a[1] * n, x + a[0] * n, y, x + a[0], y]);
        self.close();
    }
    /// Elliptical arc which first joins the current subpath, as in canvas.
    pub fn ellipse(&mut self, m: Matrix, e: Ellipse) {
        let Ellipse {
            x,
            y,
            rx,
            ry,
            turn,
            from,
            to,
            ccw,
        } = e;
        let tau = std::f64::consts::TAU;
        let mut sweep = if ccw { from - to } else { to - from };
        sweep = if sweep >= tau {
            tau
        } else {
            sweep.rem_euclid(tau)
        };
        let sweep = if ccw { -sweep } else { sweep };
        let local = m
            .then(Matrix::translate(x, y))
            .then(Matrix::rotate(turn))
            .then(Matrix::scale(rx, ry));
        self.line_to(local, from.cos(), from.sin());
        let n = (sweep.abs() / (std::f64::consts::FRAC_PI_2 + 1e-9)).ceil() as usize;
        let step = sweep / n.max(1) as f64;
        let k = 4. / 3. * (step / 4.).tan();
        for i in 0..n {
            let (s0, c0) = (from + step * i as f64).sin_cos();
            let (s1, c1) = (from + step * (i + 1) as f64).sin_cos();
            self.curve_to(
                local,
                [c0 - k * s0, s0 + k * c0, c1 + k * s1, s1 - k * c1, c1, s1],
            );
        }
    }
    pub fn arc_to(&mut self, m: Matrix, [x1, y1, x2, y2, r]: [f64; 5]) {
        if self.empty() {
            self.move_to(m, x1, y1);
        }
        let (px, py) = self.at();
        let Some(back) = m.inverse() else { return };
        let (x0, y0) = back.apply(px, py);
        let (ax, ay, bx, by) = (x0 - x1, y0 - y1, x2 - x1, y2 - y1);
        let (la, lb) = (ax.hypot(ay), bx.hypot(by));
        let cross = ax * by - ay * bx;
        if la == 0. || lb == 0. || cross.abs() < 1e-9 || r == 0. {
            return self.line_to(m, x1, y1);
        }
        let angle = ((ax * bx + ay * by) / la / lb).clamp(-1., 1.).acos();
        let t = r / (angle / 2.).tan();
        let (sx, sy) = (x1 + ax / la * t, y1 + ay / la * t);
        let (ex, ey) = (x1 + bx / lb * t, y1 + by / lb * t);
        let side = cross.signum();
        let (cx, cy) = (sx - ay / la * r * -side, sy + ax / la * r * -side);
        self.ellipse(
            m,
            Ellipse {
                x: cx,
                y: cy,
                rx: r,
                ry: r,
                turn: 0.,
                from: (sy - cy).atan2(sx - cx),
                to: (ey - cy).atan2(ex - cx),
                ccw: cross > 0.,
            },
        );
    }
}

#[derive(Clone, Copy)]
pub struct Ellipse {
    pub x: f64,
    pub y: f64,
    pub rx: f64,
    pub ry: f64,
    pub turn: f64,
    pub from: f64,
    pub to: f64,
    pub ccw: bool,
}

#[derive(Clone, Debug)]
pub struct Gradient {
    /// x, y and radius of both ends. Linear gradients leave the radii at -1.
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub stops: Vec<(f64, Color)>,
    /// CSS interpolates premultiplied colours, canvas does not.
    pub premultiplied: bool,
    pub matrix: Matrix,
}
impl Gradient {
    fn native(&self, space: Ref) -> Option<Cf> {
        let mut stops = self.stops.clone();
        if stops.is_empty() {
            return None;
        }
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut fine = Vec::with_capacity(stops.len());
        for pair in stops.windows(2) {
            let ((p, a), (q, b)) = (pair[0], pair[1]);
            fine.push((p, a));
            if self.premultiplied && a.0[3] != b.0[3] && q > p {
                if a.0[3] == 0. {
                    fine.push((p, b.alpha(0.)));
                } else if b.0[3] == 0. {
                    fine.push((q, a.alpha(0.)));
                } else if a.0[..3] != b.0[..3] {
                    for i in 1..8 {
                        let t = i as f32 / 8.;
                        fine.push((p + (q - p) * f64::from(t), a.mix(b, t)));
                    }
                }
            }
        }
        fine.push(*stops.last().unwrap());
        let parts: Vec<f64> = fine.iter().flat_map(|s| s.1.0.map(f64::from)).collect();
        let at: Vec<f64> = fine.iter().map(|s| s.0.clamp(0., 1.)).collect();
        Cf::own(unsafe {
            CGGradientCreateWithColorComponents(space, parts.as_ptr(), at.as_ptr(), at.len())
        })
    }
}

#[derive(Clone)]
pub enum Paint {
    Solid(Color),
    Gradient(Arc<Gradient>),
    /// Repeated in both directions from the origin of the matrix.
    Pattern(Image, Matrix),
}

#[derive(Clone, Debug)]
pub struct Stroke {
    pub width: f64,
    /// CoreGraphics codes: butt, round, square and miter, round, bevel.
    pub cap: i32,
    pub join: i32,
    pub miter: f64,
    pub dash: Vec<f64>,
    pub phase: f64,
}
impl Default for Stroke {
    fn default() -> Self {
        Self {
            width: 1.,
            cap: 0,
            join: 0,
            miter: 10.,
            dash: Vec::new(),
            phase: 0.,
        }
    }
}

/// Premultiplied, last component alpha.
const FORMAT: u32 = 1;

/// Synthetic bold of Skia: the outline grows by this share of the size.
fn extra(size: f64) -> f64 {
    let k = ((size - 9.) / 27.).clamp(0., 1.);
    size * (1. / 24. + (1. / 32. - 1. / 24.) * k)
}

/// What Chromium makes of the coverage CoreGraphics gives a black glyph, for
/// four ranges of the text's luminance. Measured with one glyph run in both.
#[rustfmt::skip]
const WEIGHT: [(u8, [u8; 4]); 32] = [
    (0, [0, 0, 0, 0]), (8, [7, 8, 10, 14]), (16, [14, 17, 21, 27]), (24, [21, 25, 31, 40]),
    (32, [28, 33, 41, 52]), (40, [36, 42, 52, 65]), (48, [43, 50, 62, 77]), (56, [50, 59, 72, 89]),
    (64, [58, 67, 82, 101]), (72, [65, 76, 92, 112]), (80, [73, 85, 102, 123]), (88, [80, 94, 112, 134]),
    (96, [88, 102, 122, 145]), (104, [96, 111, 132, 155]), (112, [103, 120, 142, 164]), (120, [111, 129, 152, 174]),
    (128, [119, 138, 161, 183]), (136, [126, 146, 169, 190]), (144, [135, 156, 179, 199]), (152, [142, 164, 187, 206]),
    (160, [151, 174, 197, 214]), (168, [159, 182, 204, 219]), (176, [169, 192, 213, 226]), (184, [176, 200, 219, 231]),
    (192, [184, 208, 226, 236]), (200, [194, 217, 233, 241]), (208, [202, 225, 238, 244]), (216, [213, 233, 243, 248]),
    (224, [221, 240, 247, 250]), (232, [233, 247, 251, 253]), (240, [242, 251, 253, 254]), (244, [255, 255, 255, 255]),
];
fn weight(level: usize) -> [u8; 256] {
    let mut out = [255; 256];
    for pair in WEIGHT.windows(2) {
        let ((a, x), (b, y)) = (pair[0], pair[1]);
        let (x, y) = (f32::from(x[level]), f32::from(y[level]));
        for v in a..=b {
            out[usize::from(v)] = (x + (y - x) * f32::from(v - a) / f32::from(b - a)).round() as u8;
        }
    }
    out
}

/// The same for an outline filled without CoreGraphics' thicker strokes.
/// Text above 192 leaves such coverage alone, which gives the inverse.
fn bare_weight(level: usize) -> [u8; 256] {
    let (table, light) = (weight(level), weight(3));
    // Several inputs reach 255. A full pixel stays full.
    std::array::from_fn(|v| if v == 255 { 255 } else { table[light.iter().position(|&w| usize::from(w) >= v).unwrap_or(255)] })
}

/// CoreGraphics of iOS does not thicken text, so it is done here.
const THICKENS: bool = cfg!(target_os = "macos");

/// Pixels by which CoreGraphics of macOS widens the strokes of smoothed text,
/// the same in all directions. Measured with squares in 36 sizes, also under
/// uneven scales and turned: only the area of the em in pixels counts. It also
/// lifts the glyph by half of it, so that the feet stay on their row.
fn smoothing(size: f64, m: Matrix) -> f64 {
    (0.0116 * size * m.det().abs().sqrt()).min(0.6)
}

/// How `stamps` draws glyphs.
#[derive(Clone, Copy)]
enum Look<'a> {
    /// The synthetic bold of Skia.
    Bold,
    /// Only the stroke of the edge.
    Edge(&'a Stroke),
    /// What smoothed text of macOS looks like.
    Smooth,
}

/// Which of the four luminance ranges a text colour is in.
fn level(c: Color) -> usize {
    let [r, g, b, _] = c.0;
    (((0.2126 * r + 0.7152 * g + 0.0722 * b) * 255.) as usize / 64).min(3)
}

/// CoreGraphics of macOS 27.0 mixes up the colours of translucent drawings
/// which run at the same time, also in different contexts: eight threads
/// filling half transparent shapes got 230 of 32000 in part wrong. Opaque ones
/// are safe, and so is one translucent drawing at a time.
static TRANSLUCENT: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// What a drawing is blended with, kept by `save`.
#[derive(Clone, Copy, Default)]
struct Mix {
    shadow: bool,
    /// All colours are translucent.
    dim: bool,
    /// Another mode than painting over.
    blend: bool,
}

pub struct Surface {
    ctx: Cf,
    pixels: Box<[u8]>,
    pub width: usize,
    pub height: usize,
    pub matrix: Matrix,
    base: Matrix,
    saved: Vec<Matrix>,
    layers: Vec<usize>,
    space: Cf,
    mixes: Vec<Mix>,
    mix: Mix,
    pub heavy: bool,
    /// Shows a canvas. Its letters match those of the browser without the
    /// small step away from the edge of a pixel, see `origin`.
    canvas: bool,
    /// No alpha channel: clearing paints black.
    pub(crate) opaque: bool,
}
impl Surface {
    pub fn new(width: usize, height: usize) -> Self {
        let (width, height) = (width.clamp(1, 16384), height.clamp(1, 16384));
        let mut pixels = vec![0u8; width * height * 4].into_boxed_slice();
        let space = srgb();
        let ctx = Cf::own(unsafe {
            CGBitmapContextCreate(
                pixels.as_mut_ptr().cast(),
                width,
                height,
                8,
                width * 4,
                space.0,
                FORMAT,
            )
        })
        .expect("bitmap context");
        let base = Matrix::new(1., 0., 0., -1., 0., height as f64);
        unsafe {
            CGContextConcatCTM(ctx.0, base);
            CGContextSetAllowsFontSmoothing(ctx.0, false);
            CGContextSetShouldSmoothFonts(ctx.0, false);
            CGContextSetAllowsFontSubpixelPositioning(ctx.0, true);
            CGContextSetShouldSubpixelPositionFonts(ctx.0, true);
            CGContextSetAllowsFontSubpixelQuantization(ctx.0, false);
            CGContextSetShouldSubpixelQuantizeFonts(ctx.0, false);
            CGContextSetTextMatrix(ctx.0, Matrix::new(1., 0., 0., -1., 0., 0.));
            CGContextSetInterpolationQuality(ctx.0, 3);
        }
        Self {
            ctx,
            pixels,
            width,
            height,
            matrix: Matrix::ONE,
            base,
            saved: Vec::new(),
            layers: Vec::new(),
            space,
            mixes: Vec::new(),
            mix: Mix::default(),
            heavy: false,
            canvas: false,
            opaque: false,
        }
    }
    /// The picture of a canvas, which is always drawn as a whole.
    pub fn as_canvas(&mut self) {
        self.canvas = true;
    }
    /// The heavier glyphs macOS draws by default. A page can turn them off
    /// with `-webkit-font-smoothing`, a canvas outside the page cannot.
    pub fn smooth_text(&mut self, on: bool) {
        self.heavy = on;
        unsafe {
            CGContextSetAllowsFontSmoothing(self.ctx.0, on);
            CGContextSetShouldSmoothFonts(self.ctx.0, on);
        }
    }
    pub fn opaque(width: usize, height: usize) -> Self {
        let mut out = Self::new(width, height);
        out.opaque = true;
        out.clear(Rect { x: 0., y: 0., w: out.width as f64, h: out.height as f64 });
        out
    }
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }
    pub fn image(&self) -> Image {
        Image(Cf::own(unsafe { CGBitmapContextCreateImage(self.ctx.0) }).expect("bitmap image"))
    }

    pub fn save(&mut self) {
        self.saved.push(self.matrix);
        self.mixes.push(self.mix);
        unsafe { CGContextSaveGState(self.ctx.0) }
    }
    pub fn restore(&mut self) {
        if let Some(m) = self.saved.pop() {
            self.matrix = m;
            self.mix = self.mixes.pop().unwrap();
            unsafe { CGContextRestoreGState(self.ctx.0) }
        }
    }
    /// After `save`: gather what follows and composite it as one picture.
    pub fn begin_layer(&mut self, alpha: f64) {
        self.layers.push(self.saved.len());
        unsafe {
            CGContextSetAlpha(self.ctx.0, alpha);
            CGContextBeginTransparencyLayer(self.ctx.0, std::ptr::null());
        }
    }
    /// `restore`, ending the layer which began at this level.
    pub fn restore_layer(&mut self) {
        if self.layers.last() == Some(&self.saved.len()) {
            self.layers.pop();
            let _turn = self.turn(0.);
            unsafe { CGContextEndTransparencyLayer(self.ctx.0) }
        }
        self.restore();
    }
    pub fn concat(&mut self, m: Matrix) {
        self.matrix = self.matrix.then(m);
        unsafe { CGContextConcatCTM(self.ctx.0, m) }
    }
    pub fn set_matrix(&mut self, m: Matrix) {
        let Some(back) = self.matrix.inverse() else { return };
        let mut step = back.then(m);
        let turned = |m: Matrix| [m.a, m.b, m.c, m.d];
        if turned(m) == turned(self.matrix) {
            [step.a, step.b, step.c, step.d] = [1., 0., 0., 1.];
        }
        unsafe { CGContextConcatCTM(self.ctx.0, step) };
        self.matrix = m;
        // The way back from another scale ends a little beside 1. Glyphs are
        // only hinted, as in the browser, when the scale is exact.
        if m.b == 0. && m.c == 0. {
            for _ in 0..3 {
                let now = unsafe { CGContextGetCTM(self.ctx.0) };
                let (x, y) = (m.a * self.base.a, m.d * self.base.d);
                if now.a == x && now.d == y || now.a == 0. || now.d == 0. {
                    break;
                }
                unsafe { CGContextConcatCTM(self.ctx.0, Matrix::new(x / now.a, 0., 0., y / now.d, 0., 0.)) };
            }
        }
    }
    /// Hold this while drawing with a colour of this opacity.
    fn turn(&self, alpha: f32) -> Option<std::sync::MutexGuard<'static, ()>> {
        let m = self.mix;
        (alpha < 1. || m.shadow || m.dim || m.blend).then(|| TRANSLUCENT.lock().unwrap_or_else(|e| e.into_inner()))
    }
    pub fn alpha(&mut self, a: f64) {
        self.mix.dim = a < 1.;
        unsafe { CGContextSetAlpha(self.ctx.0, a) }
    }
    pub fn blend(&mut self, name: &str) {
        self.mix.blend = name != "source-over";
        let mode = match name {
            "multiply" => 1,
            "screen" => 2,
            "overlay" => 3,
            "darken" => 4,
            "lighten" => 5,
            "copy" => 17,
            "source-in" => 18,
            "source-out" => 19,
            "source-atop" => 20,
            "destination-over" => 21,
            "destination-in" => 22,
            "destination-out" => 23,
            "destination-atop" => 24,
            "xor" => 25,
            "lighter" => 27,
            _ => 0,
        };
        unsafe { CGContextSetBlendMode(self.ctx.0, mode) }
    }
    /// Offsets and blur are in device pixels, as canvas defines them.
    pub fn shadow(&mut self, x: f64, y: f64, blur: f64, color: Color) {
        self.mix.shadow = color.visible() && (x != 0. || y != 0. || blur != 0.);
        unsafe {
            if self.mix.shadow {
                let parts = color.0.map(f64::from);
                let color = Cf::own(CGColorCreate(self.space.0, parts.as_ptr())).unwrap();
                CGContextSetShadowWithColor(self.ctx.0, x, -y, blur, color.0);
            } else {
                CGContextSetShadowWithColor(self.ctx.0, 0., 0., 0., std::ptr::null());
            }
        }
    }

    fn fill_color(&self, c: Color) {
        let [r, g, b, a] = c.0.map(f64::from);
        unsafe { CGContextSetRGBFillColor(self.ctx.0, r, g, b, a) }
    }
    fn stroke_color(&self, c: Color) {
        let [r, g, b, a] = c.0.map(f64::from);
        unsafe { CGContextSetRGBStrokeColor(self.ctx.0, r, g, b, a) }
    }

    /// Flood the clip with a gradient or a pattern.
    fn flood(&mut self, paint: &Paint) {
        match paint {
            Paint::Solid(_) => (),
            Paint::Gradient(g) => {
                let Some(native) = g.native(self.space.0) else {
                    return;
                };
                let point = |p: [f64; 3]| Point { x: p[0], y: p[1] };
                unsafe {
                    CGContextConcatCTM(self.ctx.0, g.matrix);
                    if g.from[2] < 0. {
                        CGContextDrawLinearGradient(
                            self.ctx.0,
                            native.0,
                            point(g.from),
                            point(g.to),
                            3,
                        );
                    } else {
                        CGContextDrawRadialGradient(
                            self.ctx.0,
                            native.0,
                            point(g.from),
                            g.from[2],
                            point(g.to),
                            g.to[2],
                            3,
                        );
                    }
                }
            }
            Paint::Pattern(image, m) => {
                let (w, h) = (image.width() as f64, image.height() as f64);
                unsafe {
                    CGContextConcatCTM(self.ctx.0, *m);
                    CGContextConcatCTM(self.ctx.0, Matrix::new(1., 0., 0., -1., 0., h));
                    CGContextDrawTiledImage(self.ctx.0, Rect { x: 0., y: 0., w, h }, image.0.0);
                }
            }
        }
    }
    fn clipped(&mut self, paint: &Paint, clip: impl FnOnce(Ref)) {
        let _turn = self.turn(0.);
        unsafe {
            CGContextSaveGState(self.ctx.0);
            if self.mix.shadow {
                CGContextBeginTransparencyLayer(self.ctx.0, std::ptr::null());
            }
            CGContextBeginPath(self.ctx.0);
            clip(self.ctx.0);
            self.flood(paint);
            if self.mix.shadow {
                CGContextEndTransparencyLayer(self.ctx.0);
            }
            CGContextRestoreGState(self.ctx.0);
        }
    }

    /// The path is in the current user space.
    pub fn fill(&mut self, path: &Path, paint: &Paint, even_odd: bool) {
        if path.empty() {
            return;
        }
        match paint {
            Paint::Solid(c) => {
                if !c.visible() {
                    return;
                }
                self.fill_color(*c);
                let _turn = self.turn(c.0[3]);
                unsafe {
                    CGContextBeginPath(self.ctx.0);
                    CGContextAddPath(self.ctx.0, path.0.0);
                    if even_odd {
                        CGContextEOFillPath(self.ctx.0)
                    } else {
                        CGContextFillPath(self.ctx.0)
                    }
                }
            }
            _ => self.clipped(paint, |ctx| unsafe {
                CGContextAddPath(ctx, path.0.0);
                if even_odd {
                    CGContextEOClip(ctx)
                } else {
                    CGContextClip(ctx)
                }
            }),
        }
    }
    pub fn fill_rect(&mut self, r: Rect, paint: &Paint) {
        match paint {
            Paint::Solid(c) => {
                if c.visible() {
                    self.fill_color(*c);
                    let _turn = self.turn(c.0[3]);
                    unsafe { CGContextFillRect(self.ctx.0, r) }
                }
            }
            _ => self.clipped(paint, |ctx| unsafe { CGContextClipToRect(ctx, r) }),
        }
    }
    fn pen(&self, stroke: &Stroke) {
        unsafe {
            CGContextSetLineWidth(self.ctx.0, stroke.width);
            CGContextSetLineCap(self.ctx.0, stroke.cap);
            CGContextSetLineJoin(self.ctx.0, stroke.join);
            CGContextSetMiterLimit(self.ctx.0, stroke.miter);
            CGContextSetLineDash(
                self.ctx.0,
                stroke.phase,
                stroke.dash.as_ptr(),
                stroke.dash.len(),
            );
        }
    }
    pub fn stroke(&mut self, path: &Path, paint: &Paint, stroke: &Stroke) {
        if path.empty() || stroke.width <= 0. {
            return;
        }
        self.pen(stroke);
        match paint {
            Paint::Solid(c) => {
                if c.visible() {
                    self.stroke_color(*c);
                    let _turn = self.turn(c.0[3]);
                    unsafe {
                        CGContextBeginPath(self.ctx.0);
                        CGContextAddPath(self.ctx.0, path.0.0);
                        CGContextStrokePath(self.ctx.0);
                    }
                }
            }
            _ => self.clipped(paint, |ctx| unsafe {
                CGContextAddPath(ctx, path.0.0);
                CGContextReplacePathWithStrokedPath(ctx);
                CGContextClip(ctx);
            }),
        }
    }
    pub fn clip(&mut self, path: &Path, even_odd: bool) {
        unsafe {
            CGContextBeginPath(self.ctx.0);
            CGContextAddPath(self.ctx.0, path.0.0);
            if path.empty() {
                CGContextClipToRect(self.ctx.0, Rect::default());
            } else if even_odd {
                CGContextEOClip(self.ctx.0)
            } else {
                CGContextClip(self.ctx.0)
            }
        }
    }
    pub fn clip_rect(&mut self, r: Rect) {
        unsafe { CGContextClipToRect(self.ctx.0, r) }
    }
    pub fn clear(&mut self, r: Rect) {
        unsafe {
            CGContextSaveGState(self.ctx.0);
            CGContextSetShadowWithColor(self.ctx.0, 0., 0., 0., std::ptr::null());
            if self.opaque {
                CGContextSetBlendMode(self.ctx.0, 17);
                CGContextSetAlpha(self.ctx.0, 1.);
                CGContextSetRGBFillColor(self.ctx.0, 0., 0., 0., 1.);
                CGContextFillRect(self.ctx.0, r);
            } else {
                CGContextClearRect(self.ctx.0, r);
            }
            CGContextRestoreGState(self.ctx.0);
        }
    }
    /// Coverage in 0..=255 per device pixel, multiplied by one colour.
    pub fn mask(&mut self, x: i32, y: i32, w: usize, h: usize, coverage: &[u8], c: Color) {
        self.stamp(&Self::tinted(w, h, coverage, c), x, y);
    }
    /// One colour with a coverage for each pixel.
    pub fn tinted(w: usize, h: usize, coverage: &[u8], c: Color) -> Image {
        let mut tile = Surface::new(w, h);
        let [r, g, b, a] = c.0;
        let shade = |v: usize| {
            let k = a * v as f32;
            [r * k, g * k, b * k, k].map(|v| v.round() as u8)
        };
        let shades: [[u8; 4]; 256] = std::array::from_fn(shade);
        for (p, &v) in tile.pixels.as_chunks_mut::<4>().0.iter_mut().zip(coverage) {
            *p = shades[usize::from(v)];
        }
        tile.image()
    }
    /// Put all of an opaque surface into a rectangle of pixels, regardless of
    /// transform and clip. Takes a fraction of the time of `image_in` when
    /// the size changes, and interpolates between neighbours only.
    pub fn lay(&mut self, from: &Surface, to: Rect) {
        let span = |at: f64, side: f64, limit: usize| {
            let end = |v: f64| (v - 0.5).ceil().clamp(0., limit as f64) as usize;
            end(at)..end(at + side)
        };
        let (across, down) = (span(to.x, to.w, self.width), span(to.y, to.h, self.height));
        if across.is_empty() || down.is_empty() {
            return;
        }
        // The pixels before and after each place, and 1/256 of the way between.
        let steps = |range: std::ops::Range<usize>, at: f64, side: f64, n: usize| -> Vec<(usize, usize, u32)> {
            let k = n as f64 / side;
            let place = |i: usize| {
                let v = ((i as f64 + 0.5 - at) * k - 0.5).clamp(0., (n - 1) as f64);
                let i = (v * 256. + 0.5) as usize;
                (i / 256, (i / 256 + 1).min(n - 1), (i % 256) as u32)
            };
            range.map(place).collect()
        };
        let columns = steps(across.clone(), to.x, to.w, from.width);
        let rows = steps(down.clone(), to.y, to.h, from.height);
        let plain = columns.iter().all(|c| c.2 == 0) && columns.last().unwrap().0 - columns[0].0 == columns.len() - 1;
        let long = columns.len() * 4;
        let source = |y: usize| &from.pixels[y * from.width * 4..][..from.width * 4];
        let stretched = |row: &[u8], out: &mut [u8]| {
            if plain {
                return out.copy_from_slice(&row[columns[0].0 * 4..][..long]);
            }
            let row = row.as_chunks::<4>().0;
            for (o, &(a, b, f)) in out.as_chunks_mut::<4>().0.iter_mut().zip(&columns) {
                // Two channels at once, with room for a product between them.
                let (a, b) = (u32::from_le_bytes(row[a]), u32::from_le_bytes(row[b]));
                let mix = |a: u32, b: u32| (((a & 0xff00ff) * (256 - f) + (b & 0xff00ff) * f + 0x800080) >> 8) & 0xff00ff;
                *o = (mix(a, b) | mix(a >> 8, b >> 8) << 8).to_le_bytes();
            }
        };
        let blend = |out: &mut [u8], p: &[u8], q: &[u8], f: u32| {
            for ((o, &p), &q) in out.iter_mut().zip(p).zip(q) {
                *o = ((u32::from(p) * (256 - f) + u32::from(q) * f + 128) >> 8) as u8;
            }
        };
        // Stretching a row costs more than blending two. A smaller picture
        // needs two new rows for most of its own, so blend these first.
        if to.h < from.height as f64 && !plain {
            let (low, high) = (columns[0].0 * 4, (columns.last().unwrap().1 + 1) * 4);
            let mut row = vec![0u8; from.width * 4];
            for (y, (a, b, f)) in down.zip(rows) {
                blend(&mut row[low..high], &source(a)[low..high], &source(b)[low..high], f);
                stretched(&row, &mut self.pixels[(y * self.width + across.start) * 4..][..long]);
            }
            return;
        }
        // The last two rows, which the next one mostly needs again.
        let mut kept = [(usize::MAX, vec![0u8; long]), (usize::MAX, vec![0u8; long])];
        for (y, (a, b, f)) in down.zip(rows) {
            let out = &mut self.pixels[(y * self.width + across.start) * 4..][..long];
            if f == 0 && plain {
                stretched(source(a), out);
                continue;
            }
            if kept[0].0 != a {
                kept.swap(0, 1);
            }
            for (slot, want) in kept.iter_mut().zip([a, b]) {
                if slot.0 != want {
                    stretched(source(want), &mut slot.1);
                    slot.0 = want;
                }
            }
            blend(out, &kept[0].1, &kept[1].1, f);
        }
    }
    /// Fill clear pixels (left, top, right, bottom) with a gradient that runs
    /// straight across or down, in device pixels. A few rows or columns of it
    /// are drawn and repeated, which takes a tenth of the time of `fill`.
    /// False, with nothing done, for other gradients.
    pub fn wash(&mut self, [l, t, r, b]: [i32; 4], g: &Gradient) -> bool {
        const THIN: usize = 4;
        // The angles of CSS leave a little beside the axis.
        let [down, across] = [0, 1].map(|i| (g.from[i] - g.to[i]).abs() < 1e-6);
        if g.from[2] >= 0. || g.matrix != Matrix::ONE || !down && !across || l < 0 || t < 0 || l >= r || t >= b || r as usize > self.width || b as usize > self.height {
            return false;
        }
        let (w, h) = ((r - l) as usize, (b - t) as usize);
        let mut strip = if down { Self::new(THIN, h) } else { Self::new(w, THIN) };
        let mut moved = g.clone();
        moved.matrix = Matrix::translate(-f64::from(l), -f64::from(t));
        let mut all = Path::default();
        all.rect(Matrix::ONE, Rect { x: 0., y: 0., w: strip.width as f64, h: strip.height as f64 });
        strip.fill(&all, &Paint::Gradient(std::sync::Arc::new(moved)), false);
        let from = strip.pixels.as_chunks::<4>().0;
        let rows = self.pixels.as_chunks_mut::<4>().0.chunks_exact_mut(self.width);
        for (y, row) in rows.skip(t as usize).take(h).enumerate() {
            let row = &mut row[l as usize..r as usize];
            if down { row.fill(from[y * THIN]) } else { row.copy_from_slice(&from[..w]) }
        }
        true
    }
    /// Draw a picture pixel by pixel, whatever the transform is.
    pub fn stamp(&mut self, image: &Image, x: i32, y: i32) {
        let m = self.matrix;
        self.set_matrix(Matrix::ONE);
        let at = Rect { x: f64::from(x), y: f64::from(y), w: image.width() as f64, h: image.height() as f64 };
        self.image_in(image, at, 0);
        self.set_matrix(m);
    }
    /// The picture covers as many pixels as it has, without turning. Between
    /// these nothing can be interpolated.
    fn plain(&self, image: &Image, r: Rect) -> bool {
        let m = self.matrix;
        let whole = |v: f64| (v - v.round()).abs() < 1e-6;
        let (x, y) = m.apply(r.x, r.y);
        let same = |side: f64, pixels: usize| (side - pixels as f64).abs() < 1e-6;
        m.b == 0. && m.c == 0. && whole(x) && whole(y) && same(r.w * m.a, image.width()) && same(r.h * m.d, image.height())
    }
    /// Draw a whole image. Quality 0 is nearest neighbour, 3 the default.
    pub fn image_in(&mut self, image: &Image, r: Rect, quality: i32) {
        // It costs several times as much, even where it changes nothing.
        let quality = if self.plain(image, r) { 0 } else { quality };
        let _turn = self.turn(1.);
        unsafe {
            CGContextSaveGState(self.ctx.0);
            CGContextSetInterpolationQuality(self.ctx.0, if quality == 0 { 1 } else { quality });
            CGContextConcatCTM(
                self.ctx.0,
                Matrix::new(1., 0., 0., -1., 0., 2. * r.y + r.h),
            );
            CGContextDrawImage(self.ctx.0, r, image.0.0);
            CGContextRestoreGState(self.ctx.0);
        }
    }
    pub fn image_part(&mut self, image: &Image, part: Rect, r: Rect, quality: i32) {
        let part = Cf::own(unsafe { CGImageCreateWithImageInRect(image.0.0, part) });
        if let Some(part) = part {
            self.image_in(&Image(part), r, quality);
        }
    }

    /// Snap a glyph origin like Skia: whole pixels down, quarters across.
    fn origin(&self, x: f64, y: f64) -> Point {
        let m = self.matrix;
        if m.b == 0. && m.c == 0. && m.a != 0. && m.d != 0. {
            let (dx, dy) = m.apply(x, y);
            // CoreGraphics looks up the quarter below. Stay clear of its edge,
            // where the rounding of earlier transforms would decide. By more
            // than 1/256 px the glyphs would lose their hinting.
            let clear = if self.heavy || self.canvas { 0. } else { CLEAR };
            let dx = (dx * 4. + 0.5).floor() / 4. + clear;
            // Its axis points up.
            let dy = (dy + 0.5).floor() - clear;
            return Point {
                x: (dx - m.e) / m.a,
                y: (dy - m.f) / m.d,
            };
        }
        // Upright text: the same with the axes exchanged.
        if m.a.abs() < 1e-9 && m.d.abs() < 1e-9 && self.heavy && m.b != 0. && m.c != 0. {
            let (dx, dy) = m.apply(x, y);
            return Point {
                x: ((dy * 4. + 0.5).floor() / 4. - m.f) / m.b,
                y: ((dx + 0.5).floor() - m.e) / m.c,
            };
        }
        // Turned text has quarters in both directions.
        if let Some(back) = m.inverse().filter(|_| self.heavy) {
            let (dx, dy) = m.apply(x, y);
            let snap = |v: f64| (v * 4. + 0.5).floor() / 4.;
            let (x, y) = back.apply(snap(dx), snap(dy));
            return Point { x, y };
        }
        Point { x, y }
    }
    /// Draw part of a shaped text with its pen at (x, y).
    pub fn glyphs(&mut self, run: &Run, part: std::ops::Range<usize>, x: f64, y: f64, gap: impl Fn(usize) -> f64, c: Color) {
        if !c.visible() || part.is_empty() {
            return;
        }
        let at: Vec<Point> = part
            .clone()
            .map(|i| {
                self.origin(
                    x + f64::from(run.x[i]) + gap(run.source[i]),
                    y - f64::from(run.y[i]),
                )
            })
            .collect();
        let coloured = unsafe { CTFontGetSymbolicTraits(run.font.ct.0) } & (1 << 13) != 0;
        if !self.heavy || coloured {
            self.plain_glyphs(run, part, &at, c);
        } else {
            self.heavy_glyphs(run, part, &at, c);
        }
    }
    /// Smoothed text as Chromium draws it: a black mask, whose coverage then
    /// depends on the luminance of the colour.
    fn heavy_glyphs(&mut self, run: &Run, part: std::ops::Range<usize>, at: &[Point], c: Color) {
        if run.font.embolden {
            return self.stamps(run, part, at, Look::Bold, c);
        }
        if !THICKENS || run.font.boost > 0. {
            return self.stamps(run, part, at, Look::Smooth, c);
        }
        let glyphs = &run.glyphs[part.clone()];
        let mut ink = vec![Rect::default(); glyphs.len()];
        unsafe { CTFontGetBoundingRectsForGlyphs(run.font.ct.0, 0, glyphs.as_ptr(), ink.as_mut_ptr(), glyphs.len() as isize) };
        let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
        for (p, r) in at.iter().zip(&ink).filter(|(_, r)| r.w > 0. && r.h > 0.) {
            for (x, y) in [(r.x, r.y), (r.x + r.w, r.y), (r.x, r.y + r.h), (r.x + r.w, r.y + r.h)] {
                let (x, y) = self.matrix.apply(p.x + x, p.y - y);
                low = [low[0].min(x), low[1].min(y)];
                high = [high[0].max(x), high[1].max(y)];
            }
        }
        // Room for the heavier strokes.
        let low = [(low[0].floor() - 2.).max(0.), (low[1].floor() - 2.).max(0.)];
        let high = [(high[0].ceil() + 2.).min(self.width as f64), (high[1].ceil() + 2.).min(self.height as f64)];
        if !(low[0] < high[0] && low[1] < high[1]) {
            return;
        }
        let (w, h) = ((high[0] - low[0]) as usize, (high[1] - low[1]) as usize);
        let mut tile = Surface::new(w, h);
        let m = self.matrix;
        tile.set_matrix(Matrix::new(m.a, m.b, m.c, m.d, m.e - low[0], m.f - low[1]));
        tile.smooth_text(true);
        tile.plain_glyphs(run, part, at, Color::BLACK);
        let table = weight(level(c));
        let coverage: Vec<u8> = tile.pixels.chunks_exact(4).map(|p| table[usize::from(p[3])]).collect();
        self.mask(low[0] as i32, low[1] as i32, w, h, &coverage, c);
    }
    /// Glyphs filled as outlines: thickened ones, or only their stroke. Like
    /// Skia this rasterises each glyph by itself and keeps the result:
    /// CoreGraphics takes long over such outlines, and is coarser when a text
    /// is one path.
    fn stamps(&mut self, run: &Run, part: std::ops::Range<usize>, at: &[Point], look: Look, c: Color) {
        let m = self.matrix;
        let style = match look {
            Look::Edge(s) => [s.width.to_bits(), s.miter.to_bits(), (s.cap * 4 + s.join) as u64],
            _ => [0; 3],
        };
        // Origins are snapped to quarters, but for rounding errors.
        let whole = |v: f64| (v + 1. / 1024.).floor();
        let rest = |v: f64| ((v - whole(v)) * 256.).round() / 256.;
        let mut made = run.font.stamps.borrow_mut();
        if made.len() > 1024 {
            made.clear();
        }
        let mut place = Vec::with_capacity(at.len());
        let (mut low, mut high) = ([i32::MAX; 2], [i32::MIN; 2]);
        for (&glyph, p) in run.glyphs[part].iter().zip(at) {
            let (x, y) = m.apply(p.x, p.y);
            let turn = Matrix { e: rest(x), f: rest(y), ..m };
            let key = (glyph, [turn.a, turn.b, turn.c, turn.d, turn.e, turn.f].map(f64::to_bits), style);
            let stamp = made.entry(key).or_insert_with(|| Stamp::new(&run.font, glyph, look, turn));
            if stamp.width == 0 {
                continue;
            }
            let (left, top) = (whole(x) as i32 + stamp.left, whole(y) as i32 + stamp.top);
            low = [low[0].min(left), low[1].min(top)];
            high = [high[0].max(left + stamp.width as i32), high[1].max(top + (stamp.coverage.len() / stamp.width) as i32)];
            place.push((left, top, key));
        }
        let low = low.map(|v| v.max(0));
        let high = [high[0].min(self.width as i32), high[1].min(self.height as i32)];
        if !(low[0] < high[0] && low[1] < high[1]) {
            return;
        }
        let (w, h) = ((high[0] - low[0]) as usize, (high[1] - low[1]) as usize);
        let mut coverage = vec![0u8; w * h];
        for (left, top, key) in place {
            let stamp = &made[&key];
            for (v, row) in (top - low[1]..).zip(stamp.coverage.chunks_exact(stamp.width)) {
                if !(0..h as i32).contains(&v) {
                    continue;
                }
                for (u, &c) in (left - low[0]..).zip(row) {
                    if c > 0 && (0..w as i32).contains(&u) {
                        let p = &mut coverage[v as usize * w + u as usize];
                        let rest = (255 - u32::from(*p)) * (255 - u32::from(c));
                        *p = (255 - (rest + 127) / 255) as u8;
                    }
                }
            }
        }
        let table = if let Look::Smooth = look { weight(level(c)) } else { bare_weight(level(c)) };
        coverage.iter_mut().for_each(|v| *v = table[usize::from(*v)]);
        self.mask(low[0], low[1], w, h, &coverage, c);
    }
    fn plain_glyphs(&mut self, run: &Run, part: std::ops::Range<usize>, at: &[Point], c: Color) {
        self.fill_color(c);
        let _turn = self.turn(c.0[3]);
        unsafe {
            CGContextSetTextMatrix(self.ctx.0, Matrix::new(1., 0., 0., -1., 0., 0.));
            let edge = if run.font.embolden { extra(run.font.size) } else { run.font.boost };
            if edge > 0. {
                self.stroke_color(c);
                CGContextSetLineWidth(self.ctx.0, edge);
                // Not the caps, joins and dashes of the last drawing.
                CGContextSetLineCap(self.ctx.0, 0);
                CGContextSetLineJoin(self.ctx.0, 0);
                CGContextSetMiterLimit(self.ctx.0, 4.);
                CGContextSetLineDash(self.ctx.0, 0., std::ptr::null(), 0);
                CGContextSetTextDrawingMode(self.ctx.0, 2);
            }
            // CTFontDrawGlyphs takes positions in text space.
            let flipped: Vec<Point> = at.iter().map(|p| Point { x: p.x, y: -p.y }).collect();
            CTFontDrawGlyphs(
                run.font.ct.0,
                run.glyphs[part].as_ptr(),
                flipped.as_ptr(),
                flipped.len(),
                self.ctx.0,
            );
            if edge > 0. {
                CGContextSetTextDrawingMode(self.ctx.0, 0);
            }
        }
    }
    /// `spacing` is added after every character.
    pub fn text(&mut self, shape: &Shape, x: f64, y: f64, spacing: f64, paint: &Paint) {
        // Skia draws very large glyphs as outlines.
        let zoom = self.matrix.det().abs().sqrt();
        let tall = self.heavy && shape.runs.iter().any(|r| r.font.size * zoom > 256.);
        match paint {
            Paint::Solid(c) if !tall => {
                for run in &shape.runs {
                    self.glyphs(run, 0..run.glyphs.len(), x, y, |i| spacing * i as f64, *c);
                }
            }
            _ => {
                let path = outline(shape, x, y, spacing);
                self.fill(&path, paint, false);
            }
        }
    }
    /// The edge of a text. Skia makes masks of these like of filled glyphs,
    /// so that they stand on the same parts of a pixel.
    pub fn stroke_text(&mut self, shape: &Shape, x: f64, y: f64, spacing: f64, paint: &Paint, stroke: &Stroke) {
        let zoom = self.matrix.det().abs().sqrt();
        match paint {
            Paint::Solid(c) if self.heavy && stroke.width > 0. && stroke.dash.is_empty() && shape.runs.iter().all(|r| r.font.size * zoom <= 256.) => {
                if !c.visible() {
                    return;
                }
                for run in &shape.runs {
                    let at: Vec<Point> = (run.x.iter().zip(&run.y).zip(&run.source))
                        .map(|((&gx, &gy), &i)| self.origin(x + f64::from(gx) + spacing * i as f64, y - f64::from(gy)))
                        .collect();
                    self.stamps(run, 0..run.glyphs.len(), &at, Look::Edge(stroke), *c);
                }
            }
            _ => self.stroke(&outline(shape, x, y, spacing), paint, stroke),
        }
    }
    pub fn base(&self) -> Matrix {
        self.base
    }
    /// Straight alpha RGBA of a rectangle, clear outside the bitmap.
    pub fn read(&self, x: i32, y: i32, w: usize, h: usize) -> Vec<u8> {
        if self.opaque && (x, y) == (0, 0) && (w, h) == (self.width, self.height) {
            return self.pixels.to_vec();
        }
        let (width, height) = (self.width as i32, self.height as i32);
        if self.opaque && x >= 0 && y >= 0 && x + w as i32 <= width && y + h as i32 <= height {
            let mut out = Vec::with_capacity(w * h * 4);
            for row in self.pixels.chunks_exact(self.width * 4).skip(y as usize).take(h) {
                out.extend_from_slice(&row[x as usize * 4..][..w * 4]);
            }
            return out;
        }
        let mut out = vec![0; w * h * 4];
        let (left, right) = (x.max(0), (x + w as i32).min(width));
        if left >= right {
            return out;
        }
        for v in y.max(0)..(y + h as i32).min(height) {
            let from = &self.pixels[(v * width + left) as usize * 4..(v * width + right) as usize * 4];
            let to = &mut out[((v - y) as usize * w + (left - x) as usize) * 4..];
            for (q, p) in to.as_chunks_mut::<4>().0.iter_mut().zip(from.as_chunks::<4>().0) {
                let a = u32::from(p[3]);
                match a {
                    0 => {}
                    // Dividing by the whole of it gives the same number back.
                    255 => *q = *p,
                    _ => {
                        for k in 0..3 {
                            q[k] = ((u32::from(p[k]) * 255 + a / 2) / a).min(255) as u8;
                        }
                        q[3] = p[3];
                    }
                }
            }
        }
        out
    }
    /// Replaces pixels with straight RGBA in rows of `w`.
    pub fn write(&mut self, data: &[u8], x: i32, y: i32, w: usize) {
        let (width, height) = (self.width as i32, self.height as i32);
        for (n, p) in data.chunks_exact(4).enumerate() {
            let (u, v) = (x + (n % w) as i32, y + (n / w) as i32);
            if !(0..width).contains(&u) || !(0..height).contains(&v) {
                continue;
            }
            let s = ((v * width + u) * 4) as usize;
            let a = u32::from(p[3]);
            let q = &mut self.pixels[s..s + 4];
            for k in 0..3 {
                q[k] = ((u32::from(p[k]) * a + 127) / 255) as u8;
            }
            q[3] = p[3];
        }
    }
}

/// Pixels, see `Surface::origin`.
const CLEAR: f64 = 1e-6;

/// A glyph and its stroked edge as one shape.
fn thicker(font: Ref, glyph: Glyph, width: f64) -> Option<Path> {
    let thin = Cf::own(unsafe { CTFontCreatePathForGlyph(font, glyph, std::ptr::null()) })?;
    Some(Path(thin).widened(width)?.transformed(Matrix::new(1., 0., 0., -1., 0., 0.)))
}
/// Only the edge of a glyph.
fn edged(font: Ref, glyph: Glyph, s: &Stroke) -> Option<Path> {
    let thin = Cf::own(unsafe { CTFontCreatePathForGlyph(font, glyph, std::ptr::null()) })?;
    let edge = Cf::own(unsafe { CGPathCreateCopyByStrokingPath(thin.0, std::ptr::null(), s.width, s.cap, s.join, s.miter) })?;
    let mut out = Path::default();
    out.add(&Path(edge), Matrix::new(1., 0., 0., -1., 0., 0.));
    Some(out)
}
/// Coverage of a glyph filled as an outline, around its origin.
#[derive(Debug)]
pub struct Stamp {
    left: i32,
    top: i32,
    width: usize,
    coverage: Vec<u8>,
}
impl Stamp {
    fn new(font: &Font, glyph: Glyph, look: Look, m: Matrix) -> Self {
        let blank = Self { left: 0, top: 0, width: 0, coverage: vec![] };
        let mut m = m;
        let path = match look {
            // The edge of a widened glyph, which is filled over its inner half.
            Look::Edge(s) => edged(font.ct.0, glyph, &Stroke { width: s.width + font.boost, ..s.clone() }),
            Look::Bold => thicker(font.ct.0, glyph, extra(font.size)),
            Look::Smooth => {
                // Pixels count, not the units of the canvas.
                let widen = smoothing(font.size, m);
                let up = Matrix { f: m.f - widen / 2., ..m };
                let path = thicker(font.ct.0, glyph, font.boost).and_then(|p| p.transformed(up).widened(widen));
                m = Matrix::ONE;
                path
            }
        };
        let Some(path) = path.filter(|p| !p.empty()) else { return blank };
        let r = path.bounds();
        let corners = [(r.x, r.y), (r.x + r.w, r.y), (r.x, r.y + r.h), (r.x + r.w, r.y + r.h)].map(|(x, y)| m.apply(x, y));
        let span = |pick: fn(&(f64, f64)) -> f64| {
            let all = corners.iter().map(pick);
            (all.clone().fold(f64::MAX, f64::min).floor() - 1., all.fold(f64::MIN, f64::max).ceil() + 1.)
        };
        let ((left, right), (top, bottom)) = (span(|p| p.0), span(|p| p.1));
        let mut tile = Surface::new((right - left) as usize, (bottom - top) as usize);
        tile.set_matrix(Matrix { e: m.e - left, f: m.f - top, ..m });
        tile.fill(&path, &Paint::Solid(Color::BLACK), false);
        let coverage = tile.pixels.chunks_exact(4).map(|p| p[3]).collect();
        Self { left: left as i32, top: top as i32, width: tile.width, coverage }
    }
}

/// Outline of a text, for strokes and gradient fills.
pub fn outline(shape: &Shape, x: f64, y: f64, spacing: f64) -> Path {
    let mut path = Path::default();
    for run in &shape.runs {
        for (((&glyph, &gx), &gy), &i) in run.glyphs.iter().zip(&run.x).zip(&run.y).zip(&run.source) {
            if let Some(p) = thicker(run.font.ct.0, glyph, run.font.boost) {
                path.add(&p, Matrix::new(1., 0., 0., 1., x + f64::from(gx) + spacing * i as f64, y - f64::from(gy)));
            }
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surfaces_are_laid_into_each_other() {
        let mut from = Surface::new(40, 30);
        let noise = |i: usize| (i * 7919 % 251) as u8;
        for (i, p) in from.pixels.chunks_exact_mut(4).enumerate() {
            p.copy_from_slice(&[noise(i), noise(i + 9), noise(i * 3), 255]);
        }
        let of = |s: &Surface, x: usize, y: usize| <[u8; 4]>::try_from(&s.pixels[(y * s.width + x) * 4..][..4]).unwrap();
        // In its own size, also where it reaches over the edge.
        let mut to = Surface::new(50, 20);
        to.lay(&from, Rect { x: 12., y: -6., w: 40., h: 30. });
        for y in 0..20 {
            for x in 0..50 {
                let wanted = if x < 12 { [0; 4] } else { of(&from, x - 12, y + 6) };
                assert_eq!(of(&to, x, y), wanted, "{x} {y}");
            }
        }
        // Twice as large: three quarters of the near pixel and one of the next.
        let mut to = Surface::new(80, 60);
        to.lay(&from, Rect { x: 0., y: 0., w: 80., h: 60. });
        for (x, y) in [(5, 8), (30, 41), (77, 50)] {
            for k in 0..4 {
                let near = |x: usize, y: usize| f64::from(of(&from, x, y)[k]);
                let (i, j) = (x / 2, y / 2);
                let side = |v: usize, i: usize| if v % 2 == 0 { i - 1 } else { i + 1 };
                let (u, v) = (side(x, i), side(y, j));
                let wanted = 0.5625 * near(i, j) + 0.1875 * (near(u, j) + near(i, v)) + 0.0625 * near(u, v);
                assert!((f64::from(of(&to, x, y)[k]) - wanted).abs() <= 1.5, "{x} {y} {k}");
            }
        }
        // Smaller, and partly outside.
        let mut to = Surface::new(30, 20);
        to.lay(&from, Rect { x: -3.25, y: 2.5, w: 26., h: 19.5 });
        for (x, y) in [(0, 3), (9, 11), (21, 19)] {
            let place = |v: usize, at: f64| ((v as f64 + 0.5 - at) / 0.65 - 0.5).max(0.);
            let (u, v) = (place(x, -3.25), place(y, 2.5));
            let (i, j) = (u as usize, v as usize);
            let (f, g) = (u.fract(), v.fract());
            for k in 0..4 {
                let near = |x: usize, y: usize| f64::from(of(&from, x.min(39), y.min(29))[k]);
                let row = |y: usize| near(i, y) * (1. - f) + near(i + 1, y) * f;
                let wanted = row(j) * (1. - g) + row(j + 1) * g;
                assert!((f64::from(of(&to, x, y)[k]) - wanted).abs() <= 2.5, "{x} {y} {k}");
            }
        }
    }
    /// Eight threads with a surface each, against what one alone draws.
    #[test]
    fn threads_keep_their_colours() {
        let draw = |n: usize| -> u64 {
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut h = DefaultHasher::new();
            for turn in 0..250 {
                let mut s = Surface::new(220, 150);
                let part = |k: usize| ((n * 61 + turn * 37 + k * 91) % 256) as f32 / 255.;
                let c = |k: usize, a: f32| Paint::Solid(Color([part(k), part(k + 1), part(k + 2), a]));
                let mut ring = Path::default();
                ring.round_rect(Matrix::ONE, Rect { x: 8., y: 8., w: 190., h: 120. }, [[15.; 2]; 4]);
                ring.round_rect(Matrix::ONE, Rect { x: 10., y: 10., w: 186., h: 116. }, [[13.; 2]; 4]);
                s.fill(&ring, &c(0, 1.), false);
                s.fill(&ring, &c(3, 0.5), true);
                s.fill_rect(Rect { x: 20.5, y: 20., w: 60., h: 50. }, &c(6, 0.3));
                s.stroke(&ring, &c(9, 0.7), &Stroke { width: 3., cap: 1, join: 1, miter: 4., dash: Vec::new(), phase: 0. });
                s.save();
                s.alpha(0.4);
                s.fill_rect(Rect { x: 90., y: 30., w: 70.5, h: 40. }, &c(12, 1.));
                s.image_in(&s.image(), Rect { x: 40.5, y: 70., w: 90., h: 50. }, 3);
                s.restore();
                s.save();
                s.shadow(3., 5., 8., Color([part(5), part(6), part(7), 0.5]));
                s.fill(&ring, &c(15, 1.), true);
                s.restore();
                s.save();
                s.begin_layer(0.6);
                s.fill_rect(Rect { x: 100., y: 80., w: 60., h: 40. }, &c(18, 0.8));
                s.restore_layer();
                s.pixels().hash(&mut h);
            }
            h.finish()
        };
        let alone: Vec<u64> = (0..8).map(draw).collect();
        for _ in 0..4 {
            let together: Vec<u64> = std::thread::scope(|s| {
                let all: Vec<_> = (0..8).map(|n| s.spawn(move || draw(n))).collect();
                all.into_iter().map(|t| t.join().unwrap()).collect()
            });
            assert_eq!(together, alone);
        }
    }
    /// Icons and other scaled drawings leave the transform as it was.
    #[test]
    fn scales_return_exactly() {
        let mut s = Surface::new(300, 200);
        for k in [1., 2., 3.] {
            for (i, zoom) in [25. / 24., 17. / 24., 0.97, 1.3, 11.5 / 24.].into_iter().cycle().take(400).enumerate() {
                let place = Matrix::new(k, 0., 0., k, i as f64 * 0.37, 41.834 + i as f64 * 0.11);
                s.set_matrix(place);
                let now = unsafe { CGContextGetCTM(s.ctx.0) };
                assert_eq!((now.a, now.b, now.c, now.d), (k, 0., 0., -k), "{i}");
                s.set_matrix(place.then(Matrix::new(zoom, 0., 0., zoom, 7.3, 9.1)));
            }
        }
    }
    /// What `image_in` relies on when it saves the interpolation.
    #[test]
    fn whole_pixels_need_no_interpolation() {
        let mut from = Surface::new(64, 48);
        for (i, p) in from.pixels.chunks_exact_mut(4).enumerate() {
            let a = (i * 31 % 256) as u8;
            p.copy_from_slice(&[a / 2, a / 3, a, a]);
        }
        let image = from.image();
        let mut to = Surface::new(80, 70);
        to.set_matrix(Matrix::new(2., 0., 0., 2., 4., 6.));
        to.image_in(&image, Rect { x: 1.5, y: 2., w: 32., h: 24. }, 3);
        for y in 0..48 {
            let row = |s: &Surface, x: usize, y: usize| s.pixels[(y * s.width + x) * 4..][..64 * 4].to_vec();
            assert_eq!(row(&to, 7, y + 10), row(&from, 0, y), "{y}");
        }
    }
    #[test]
    fn light_text_is_heavier_than_dark_text() {
        let dark = weight(0);
        let light = weight(3);
        assert!((0..4).all(|k| weight(k)[0] == 0 && weight(k)[255] == 255 && weight(k).is_sorted()));
        assert_eq!((dark[104], light[104]), (96, 155));
        assert!((0..4).all(|k| bare_weight(k)[0] == 0 && bare_weight(k)[255] == 255 && bare_weight(k).is_sorted()));
        // Outlines keep the light curve out: white text has plain coverage.
        assert!(bare_weight(3).iter().enumerate().all(|(v, &w)| usize::from(w).abs_diff(v) < 13));
    }

    #[test]
    fn colours_are_divided_by_their_alpha() {
        let mut s = Surface::new(16, 16);
        let colours: Vec<u8> = (0..=255u8).flat_map(|a| [a.wrapping_mul(7), 200, a / 3, a]).collect();
        s.write(&colours, 0, 0, 16);
        for (x, y, w, h) in [(0, 0, 16, 16), (3, 2, 5, 9), (-2, -3, 9, 7), (12, 13, 9, 9), (20, 0, 3, 3), (-9, 4, 4, 4), (2, 30, 3, 3)] {
            let out = s.read(x, y, w, h);
            for (n, q) in out.as_chunks::<4>().0.iter().enumerate() {
                let (u, v) = (x + (n % w) as i32, y + (n / w) as i32);
                let inside = (0..16).contains(&u) && (0..16).contains(&v);
                let p = if inside { &s.pixels[((v * 16 + u) * 4) as usize..][..4] } else { &[0; 4] };
                let a = u32::from(p[3]);
                let straight = |c: u8| if a > 0 { ((u32::from(c) * 255 + a / 2) / a).min(255) as u8 } else { 0 };
                assert_eq!(*q, [straight(p[0]), straight(p[1]), straight(p[2]), p[3]], "{u} {v}");
            }
        }
    }

    #[test]
    fn the_edge_of_a_text_stands_on_whole_rows() {
        use crate::font::{Spec, words};
        let shape = words(&Spec::new(["Helvetica".to_string()].into(), 400., false, 40., false), "HT");
        let draw = |x: f64, y: f64| {
            let mut s = Surface::new(120, 80);
            s.smooth_text(true);
            let stroke = Stroke { width: 3., ..Stroke::default() };
            s.stroke_text(&shape, x, y, 0., &Paint::Solid(Color::BLACK), &stroke);
            s.read(0, 0, 120, 80)
        };
        let whole = draw(10., 50.);
        assert!(whole.iter().any(|v| *v == 255));
        // Like the filled text over it: quarters along a line, whole rows across.
        assert_eq!(whole, draw(10.1, 50.4));
        assert_ne!(whole, draw(10.25, 50.));
        assert_ne!(whole, draw(10., 50.6));
    }

    // What iOS draws, compared where CoreGraphics can do it itself.
    #[cfg(target_os = "macos")]
    #[test]
    fn strokes_are_widened_like_those_of_macos() {
        use crate::font::{Spec, words};
        let (w, h) = (900, 240);
        for (family, text) in [("Apple SD Gothic Neo", "옥수 하계동 용산구청"), ("Helvetica", "HOxegS 335 Wan")] {
            for size in [10., 15., 24., 40., 72.] {
                for m in [Matrix::new(1., 0., 0., 1., 0., 0.), Matrix::new(0.6, 0., 0., 1., 0., 0.)] {
                    let shape = words(&Spec::new([family.to_string()].into(), 700., false, size, false), text);
                    let draw = |look: Option<bool>| {
                        let mut s = Surface::new(w, h);
                        s.smooth_text(look != Some(false));
                        s.set_matrix(m);
                        for run in &shape.runs {
                            let at: Vec<Point> = run.x.iter().map(|&x| s.origin(8. + f64::from(x), 120.)).collect();
                            if look.is_some() {
                                s.plain_glyphs(run, 0..run.glyphs.len(), &at, Color::BLACK);
                            } else {
                                s.stamps(run, 0..run.glyphs.len(), &at, Look::Smooth, Color::BLACK);
                            }
                        }
                        s.pixels.chunks_exact(4).map(|p| p[3]).collect::<Vec<u8>>()
                    };
                    // The stamps went through the curve of black text.
                    let curve = weight(0);
                    let apple: Vec<u8> = draw(Some(true)).iter().map(|&v| curve[usize::from(v)]).collect();
                    let thin: Vec<u8> = draw(Some(false)).iter().map(|&v| curve[usize::from(v)]).collect();
                    let ours = draw(None);
                    let ink = |p: &[u8]| p.iter().map(|&v| f64::from(v)).sum::<f64>();
                    let off = |p: &[u8]| p.iter().zip(&apple).map(|(&a, &b)| f64::from(a.abs_diff(b))).sum::<f64>() / ink(&apple);
// Small letters are also fitted to the rows there.
                    let (more, apart) = if size < 20. { (0.04, 0.13) } else { (0.015, 0.03) };
                    let ratio = ink(&ours) / ink(&apple);
                    assert!((ratio - 1.).abs() < more && off(&ours) < apart, "{family} {size} {}: {ratio} {}", m.a, off(&ours));
                    // Otherwise there would be nothing to do.
                    assert!(ink(&thin) / ink(&apple) < 0.93);
                }
            }
        }
    }

    #[test]
    fn thickened_text_is_the_same_wherever_it_stands() {
        use crate::font::{Spec, words};
        let spec = Spec::new(["AppleMyungjo".to_string()].into(), 800., false, 29., false);
        let shape = words(&spec, "한양식당");
        if !shape.runs.iter().all(|r| r.font.embolden) {
            return; // The font is missing here.
        }
        let draw = |x: f64, y: f64, scale: f64| {
            let mut s = Surface::new(200, 90);
            s.smooth_text(true);
            s.set_matrix(Matrix::new(1., 0., 0., scale, x.floor(), y));
            s.text(&shape, x - x.floor(), 40., 0., &Paint::Solid(Color::BLACK));
            s.read(0, 0, 200, 90)
        };
        let alpha = |p: &[u8], x: usize, y: usize| p[(y * 200 + x) * 4 + 3];
        for scale in [1., 0.5] {
            let (here, there) = (draw(5.25, 2., scale), draw(26.25, 13., scale));
            assert!(here.iter().any(|v| *v > 200));
            for y in 0..75 {
                for x in 0..170 {
                    assert_eq!(alpha(&here, x, y), alpha(&there, x + 21, y + 11), "{x} {y}");
                }
            }
        }
        // Cut off at the edge of the canvas, the rest stays.
        let cut = draw(-20.75, 2., 1.);
        let whole = draw(5.25, 2., 1.);
        for y in 0..80 {
            for x in 0..150 {
                assert_eq!(alpha(&cut, x, y), alpha(&whole, x + 26, y));
            }
        }
    }

    #[test]
    fn a_part_is_read_as_it_is_in_the_whole() {
        for mut s in [Surface::opaque(7, 5), Surface::new(7, 5)] {
            let colours: Vec<u8> = (0..7 * 5).flat_map(|i| [i * 7, 200 - i, i, 255]).collect();
            s.write(&colours, 0, 0, 7);
            let whole = s.read(0, 0, 7, 5);
            assert_eq!(whole, colours);
            let part: Vec<u8> = (1..4).flat_map(|y| whole[(y * 7 + 2) * 4..][..4 * 4].to_vec()).collect();
            assert_eq!(s.read(2, 1, 4, 3), part);
            // Nothing lies beyond the edge.
            let edge = s.read(5, 4, 3, 2);
            assert_eq!(edge[..8], whole[(4 * 7 + 5) * 4..][..8]);
            assert!(edge[8..].iter().all(|v| *v == 0));
        }
    }
}
