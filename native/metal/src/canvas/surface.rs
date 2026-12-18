//! A premultiplied RGBA bitmap and the drawing operations on it.
use super::{
    color::Color,
    ffi::*,
    font::{Run, Shape},
};
use std::rc::Rc;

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
    Gradient(Rc<Gradient>),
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
    shadowed: Vec<bool>,
    shadow: bool,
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
            shadowed: Vec::new(),
            shadow: false,
        }
    }
    /// The heavier glyphs macOS draws by default. A page can turn them off
    /// with `-webkit-font-smoothing`, a canvas outside the page cannot.
    pub fn smooth_text(&mut self, on: bool) {
        unsafe {
            CGContextSetAllowsFontSmoothing(self.ctx.0, on);
            CGContextSetShouldSmoothFonts(self.ctx.0, on);
        }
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
        self.shadowed.push(self.shadow);
        unsafe { CGContextSaveGState(self.ctx.0) }
    }
    pub fn restore(&mut self) {
        if let Some(m) = self.saved.pop() {
            self.matrix = m;
            self.shadow = self.shadowed.pop().unwrap();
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
            unsafe { CGContextEndTransparencyLayer(self.ctx.0) }
        }
        self.restore();
    }
    pub fn concat(&mut self, m: Matrix) {
        self.matrix = self.matrix.then(m);
        unsafe { CGContextConcatCTM(self.ctx.0, m) }
    }
    pub fn set_matrix(&mut self, m: Matrix) {
        if let Some(back) = self.matrix.inverse() {
            unsafe { CGContextConcatCTM(self.ctx.0, back.then(m)) };
            self.matrix = m;
        }
    }
    pub fn alpha(&mut self, a: f64) {
        unsafe { CGContextSetAlpha(self.ctx.0, a) }
    }
    pub fn blend(&mut self, name: &str) {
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
        self.shadow = color.visible() && (x != 0. || y != 0. || blur != 0.);
        unsafe {
            if self.shadow {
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
        unsafe {
            CGContextSaveGState(self.ctx.0);
            if self.shadow {
                CGContextBeginTransparencyLayer(self.ctx.0, std::ptr::null());
            }
            CGContextBeginPath(self.ctx.0);
            clip(self.ctx.0);
            self.flood(paint);
            if self.shadow {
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
            CGContextClearRect(self.ctx.0, r);
            CGContextRestoreGState(self.ctx.0);
        }
    }
    /// Coverage in 0..=255 per device pixel, multiplied by one colour.
    pub fn mask(&mut self, x: i32, y: i32, w: usize, h: usize, coverage: &[u8], c: Color) {
        let mut tile = Surface::new(w, h);
        let [r, g, b, a] = c.0;
        for (p, &v) in tile.pixels.chunks_exact_mut(4).zip(coverage) {
            let k = a * f32::from(v);
            p.copy_from_slice(&[r * k, g * k, b * k, k].map(|v| v.round() as u8));
        }
        let image = tile.image();
        let m = self.matrix;
        self.set_matrix(Matrix::ONE);
        self.image_in(
            &image,
            Rect {
                x: f64::from(x),
                y: f64::from(y),
                w: w as f64,
                h: h as f64,
            },
            0,
        );
        self.set_matrix(m);
    }
    /// Draw a whole image. Quality 0 is nearest neighbour, 3 the default.
    pub fn image_in(&mut self, image: &Image, r: Rect, quality: i32) {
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
            let dx = (dx * 4. + 0.5).floor() / 4.;
            let dy = (dy + 0.5).floor();
            return Point {
                x: (dx - m.e) / m.a,
                y: (dy - m.f) / m.d,
            };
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
        self.fill_color(c);
        unsafe {
            CGContextSetTextMatrix(self.ctx.0, Matrix::new(1., 0., 0., -1., 0., 0.));
            if run.font.embolden {
                self.stroke_color(c);
                CGContextSetLineWidth(self.ctx.0, run.font.size / 24.);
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
            if run.font.embolden {
                CGContextSetTextDrawingMode(self.ctx.0, 0);
            }
        }
    }
    /// `spacing` is added after every character.
    pub fn text(&mut self, shape: &Shape, x: f64, y: f64, spacing: f64, paint: &Paint) {
        match paint {
            Paint::Solid(c) => {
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
    pub fn base(&self) -> Matrix {
        self.base
    }
}

/// Outline of a text, for strokes and gradient fills.
pub fn outline(shape: &Shape, x: f64, y: f64, spacing: f64) -> Path {
    let mut path = Path::default();
    for run in &shape.runs {
        for (((&glyph, &gx), &gy), &i) in run.glyphs.iter().zip(&run.x).zip(&run.y).zip(&run.source) {
            if let Some(p) = Cf::own(unsafe {
                CTFontCreatePathForGlyph(run.font.ct.0, glyph, std::ptr::null())
            }) {
                let m = Matrix::new(1., 0., 0., -1., x + f64::from(gx) + spacing * i as f64, y - f64::from(gy));
                path.add(&Path(p), m);
            }
        }
    }
    path
}
