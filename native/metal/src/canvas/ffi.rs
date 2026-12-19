//! The parts of CoreGraphics, CoreText and ImageIO used for 2D drawing.
#![allow(non_upper_case_globals, non_snake_case)]
use std::ffi::c_void;

pub type Ref = *const c_void;
pub type Glyph = u16;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range {
    pub start: isize,
    pub len: isize,
}
/// Columns (a, b), (c, d) and the translation, as in CSS and canvas.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}
impl Matrix {
    pub const ONE: Self = Self::new(1., 0., 0., 1., 0., 0.);
    pub const fn new(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Self {
        Self { a, b, c, d, e, f }
    }
    pub const fn translate(x: f64, y: f64) -> Self {
        Self::new(1., 0., 0., 1., x, y)
    }
    pub const fn scale(x: f64, y: f64) -> Self {
        Self::new(x, 0., 0., y, 0., 0.)
    }
    pub fn rotate(t: f64) -> Self {
        let (s, c) = t.sin_cos();
        Self::new(c, s, -s, c, 0., 0.)
    }
    /// Apply `inner` first, then self.
    pub fn then(self, inner: Self) -> Self {
        let (m, n) = (self, inner);
        Self::new(
            m.a * n.a + m.c * n.b,
            m.b * n.a + m.d * n.b,
            m.a * n.c + m.c * n.d,
            m.b * n.c + m.d * n.d,
            m.a * n.e + m.c * n.f + m.e,
            m.b * n.e + m.d * n.f + m.f,
        )
    }
    pub fn det(self) -> f64 {
        self.a * self.d - self.b * self.c
    }
    pub fn inverse(self) -> Option<Self> {
        let k = self.det();
        if k == 0. || !k.is_finite() {
            return None;
        }
        let (a, b, c, d) = (self.d / k, -self.b / k, -self.c / k, self.a / k);
        Some(Self::new(
            a,
            b,
            c,
            d,
            -(a * self.e + c * self.f),
            -(b * self.e + d * self.f),
        ))
    }
    pub fn apply(self, x: f64, y: f64) -> (f64, f64) {
        (
            self.a * x + self.c * y + self.e,
            self.b * x + self.d * y + self.f,
        )
    }
}

/// One segment of a path: move, line, quadratic, cubic, close.
#[repr(C)]
pub struct Element {
    pub kind: i32,
    pub points: *const Point,
}

/// An owned CoreFoundation object.
#[derive(Debug)]
pub struct Cf(pub Ref);
// SAFETY: CoreFoundation counts references atomically, and an object which
// may change, such as a bitmap, is reached through its one owner only.
unsafe impl Send for Cf {}
impl Cf {
    /// Take ownership of a +1 reference.
    pub fn own(r: Ref) -> Option<Self> {
        // Not then_some: a null value would be dropped, and released.
        (!r.is_null()).then(|| Self(r))
    }
    pub fn keep(r: Ref) -> Option<Self> {
        if r.is_null() {
            return None;
        }
        unsafe { CFRetain(r) };
        Some(Self(r))
    }
}
impl Clone for Cf {
    fn clone(&self) -> Self {
        unsafe { CFRetain(self.0) };
        Self(self.0)
    }
}
impl Drop for Cf {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    pub static kCFTypeDictionaryKeyCallBacks: c_void;
    pub static kCFTypeDictionaryValueCallBacks: c_void;
    pub static kCFTypeArrayCallBacks: c_void;
    pub fn CFRetain(r: Ref) -> Ref;
    pub fn CFRelease(r: Ref);
    pub fn CFStringCreateWithCharacters(a: Ref, chars: *const u16, n: isize) -> Ref;
    pub fn CFStringGetLength(s: Ref) -> isize;
    pub fn CFStringGetCharacters(s: Ref, range: Range, buffer: *mut u16);
    pub fn CFNumberCreate(a: Ref, kind: isize, value: *const c_void) -> Ref;
    pub fn CFNumberGetValue(n: Ref, kind: isize, value: *mut c_void) -> bool;
    pub fn CFDataGetBytePtr(d: Ref) -> *const u8;
    pub fn CFDataGetLength(d: Ref) -> isize;
    pub fn CFDataCreate(a: Ref, bytes: *const u8, n: isize) -> Ref;
    pub fn CFDictionaryCreate(
        a: Ref,
        keys: *const Ref,
        values: *const Ref,
        n: isize,
        k: *const c_void,
        v: *const c_void,
    ) -> Ref;
    pub fn CFDictionaryGetValue(d: Ref, key: Ref) -> Ref;
    pub fn CFArrayCreate(a: Ref, values: *const Ref, n: isize, k: *const c_void) -> Ref;
    pub fn CFArrayGetCount(a: Ref) -> isize;
    pub fn CFArrayGetValueAtIndex(a: Ref, i: isize) -> Ref;
    pub fn CFAttributedStringCreate(a: Ref, s: Ref, attributes: Ref) -> Ref;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    pub static kCGColorSpaceSRGB: Ref;
    pub fn CGColorSpaceCreateWithName(name: Ref) -> Ref;
    pub fn CGBitmapContextCreate(
        data: *mut c_void,
        w: usize,
        h: usize,
        bits: usize,
        row: usize,
        space: Ref,
        info: u32,
    ) -> Ref;
    pub fn CGBitmapContextCreateImage(c: Ref) -> Ref;
    pub fn CGContextSaveGState(c: Ref);
    pub fn CGContextRestoreGState(c: Ref);
    pub fn CGContextConcatCTM(c: Ref, m: Matrix);
    pub fn CGContextSetRGBFillColor(c: Ref, r: f64, g: f64, b: f64, a: f64);
    pub fn CGContextSetRGBStrokeColor(c: Ref, r: f64, g: f64, b: f64, a: f64);
    pub fn CGContextSetAlpha(c: Ref, a: f64);
    pub fn CGContextSetBlendMode(c: Ref, mode: i32);
    pub fn CGContextSetLineWidth(c: Ref, w: f64);
    pub fn CGContextSetLineCap(c: Ref, v: i32);
    pub fn CGContextSetLineJoin(c: Ref, v: i32);
    pub fn CGContextSetMiterLimit(c: Ref, v: f64);
    pub fn CGContextSetLineDash(c: Ref, phase: f64, lengths: *const f64, n: usize);
    pub fn CGContextSetShadowWithColor(c: Ref, w: f64, h: f64, blur: f64, color: Ref);
    pub fn CGContextBeginPath(c: Ref);
    pub fn CGContextAddPath(c: Ref, p: Ref);
    pub fn CGContextFillPath(c: Ref);
    pub fn CGContextEOFillPath(c: Ref);
    pub fn CGContextStrokePath(c: Ref);
    pub fn CGContextReplacePathWithStrokedPath(c: Ref);
    pub fn CGContextClip(c: Ref);
    pub fn CGContextEOClip(c: Ref);
    pub fn CGContextClipToRect(c: Ref, r: Rect);
    pub fn CGContextClipToMask(c: Ref, r: Rect, mask: Ref);
    pub fn CGContextFillRect(c: Ref, r: Rect);
    pub fn CGContextClearRect(c: Ref, r: Rect);
    pub fn CGContextDrawImage(c: Ref, r: Rect, image: Ref);
    pub fn CGContextDrawTiledImage(c: Ref, r: Rect, image: Ref);
    pub fn CGContextSetInterpolationQuality(c: Ref, q: i32);
    pub fn CGContextBeginTransparencyLayer(c: Ref, info: Ref);
    pub fn CGContextEndTransparencyLayer(c: Ref);
    pub fn CGContextSetTextMatrix(c: Ref, m: Matrix);
    pub fn CGContextSetTextDrawingMode(c: Ref, mode: i32);
    pub fn CGContextSetShouldSmoothFonts(c: Ref, v: bool);
    pub fn CGContextGetCTM(c: Ref) -> Matrix;
    pub fn CGContextSetAllowsFontSmoothing(c: Ref, v: bool);
    pub fn CGContextSetShouldSubpixelPositionFonts(c: Ref, v: bool);
    pub fn CGContextSetAllowsFontSubpixelPositioning(c: Ref, v: bool);
    pub fn CGContextSetShouldSubpixelQuantizeFonts(c: Ref, v: bool);
    pub fn CGContextSetAllowsFontSubpixelQuantization(c: Ref, v: bool);
    pub fn CGContextDrawLinearGradient(c: Ref, g: Ref, a: Point, b: Point, options: u32);
    pub fn CGContextDrawRadialGradient(
        c: Ref,
        g: Ref,
        a: Point,
        ra: f64,
        b: Point,
        rb: f64,
        options: u32,
    );
    pub fn CGGradientCreateWithColorComponents(
        space: Ref,
        components: *const f64,
        locations: *const f64,
        n: usize,
    ) -> Ref;
    pub fn CGColorCreate(space: Ref, components: *const f64) -> Ref;
    pub fn CGPathCreateMutable() -> Ref;
    pub fn CGPathCreateCopyByStrokingPath(p: Ref, m: *const Matrix, width: f64, cap: i32, join: i32, miter: f64) -> Ref;
    pub fn CGPathCreateMutableCopyByTransformingPath(p: Ref, m: *const Matrix) -> Ref;
    pub fn CGPathMoveToPoint(p: Ref, m: *const Matrix, x: f64, y: f64);
    pub fn CGPathAddLineToPoint(p: Ref, m: *const Matrix, x: f64, y: f64);
    pub fn CGPathAddCurveToPoint(
        p: Ref,
        m: *const Matrix,
        a: f64,
        b: f64,
        c: f64,
        d: f64,
        x: f64,
        y: f64,
    );
    pub fn CGPathCloseSubpath(p: Ref);
    pub fn CGPathAddPath(p: Ref, m: *const Matrix, q: Ref);
    pub fn CGPathAddRect(p: Ref, m: *const Matrix, r: Rect);
    pub fn CGPathApply(p: Ref, info: *mut c_void, f: unsafe extern "C" fn(*mut c_void, *const Element));
    pub fn CGPathIsEmpty(p: Ref) -> bool;
    pub fn CGPathGetBoundingBox(p: Ref) -> Rect;
    pub fn CGPathGetCurrentPoint(p: Ref) -> Point;
    pub fn CGImageGetWidth(i: Ref) -> usize;
    pub fn CGImageGetHeight(i: Ref) -> usize;
    pub fn CGImageCreateWithImageInRect(i: Ref, r: Rect) -> Ref;
}

#[link(name = "CoreText", kind = "framework")]
unsafe extern "C" {
    pub static kCTFontAttributeName: Ref;
    pub static kCTFontNameAttribute: Ref;
    pub static kCTFontFamilyNameAttribute: Ref;
    pub static kCTFontVariationAttribute: Ref;
    pub static kCTFontFeatureSettingsAttribute: Ref;
    pub static kCTFontOpenTypeFeatureTag: Ref;
    pub static kCTFontOpenTypeFeatureValue: Ref;
    pub static kCTFontTraitsAttribute: Ref;
    pub static kCTFontWeightTrait: Ref;
    pub static kCTFontSymbolicTrait: Ref;
    pub static kCTForegroundColorFromContextAttributeName: Ref;
    pub static kCTLanguageAttributeName: Ref;
    pub fn CTFontManagerCreateFontDescriptorFromData(data: Ref) -> Ref;
    pub fn CTFontDescriptorCreateWithAttributes(attributes: Ref) -> Ref;
    pub fn CTFontDescriptorCreateCopyWithAttributes(d: Ref, attributes: Ref) -> Ref;
    pub fn CTFontDescriptorCreateMatchingFontDescriptors(d: Ref, mandatory: Ref) -> Ref;
    pub fn CTFontDescriptorCopyAttribute(d: Ref, name: Ref) -> Ref;
    pub fn CTFontCreateWithFontDescriptor(d: Ref, size: f64, m: *const Matrix) -> Ref;
    pub fn CTFontCreateForString(font: Ref, s: Ref, range: Range) -> Ref;
    pub fn CTFontCopyFamilyName(f: Ref) -> Ref;
    pub fn CTFontCopyPostScriptName(f: Ref) -> Ref;
    pub fn CTFontCopyTable(f: Ref, tag: u32, options: u32) -> Ref;
    pub fn CTFontGetAscent(f: Ref) -> f64;
    pub fn CTFontGetDescent(f: Ref) -> f64;
    pub fn CTFontGetLeading(f: Ref) -> f64;
    pub fn CTFontGetXHeight(f: Ref) -> f64;
    pub fn CTFontGetSymbolicTraits(f: Ref) -> u32;
    pub fn CTFontGetGlyphsForCharacters(
        f: Ref,
        chars: *const u16,
        glyphs: *mut Glyph,
        n: isize,
    ) -> bool;
    pub fn CTFontGetBoundingRectsForGlyphs(
        f: Ref,
        orientation: u32,
        glyphs: *const Glyph,
        rects: *mut Rect,
        n: isize,
    ) -> Rect;
    pub fn CTFontCreatePathForGlyph(f: Ref, glyph: Glyph, m: *const Matrix) -> Ref;
    pub fn CTFontDrawGlyphs(f: Ref, glyphs: *const Glyph, at: *const Point, n: usize, c: Ref);
    pub fn CTLineCreateWithAttributedString(s: Ref) -> Ref;
    pub fn CTLineGetGlyphRuns(l: Ref) -> Ref;
    pub fn CTRunGetGlyphCount(r: Ref) -> isize;
    pub fn CTRunGetGlyphs(r: Ref, range: Range, out: *mut Glyph);
    pub fn CTRunGetPositions(r: Ref, range: Range, out: *mut Point);
    pub fn CTRunGetAdvances(r: Ref, range: Range, out: *mut Point);
    pub fn CTRunGetStringIndices(r: Ref, range: Range, out: *mut isize);
    pub fn CTRunGetAttributes(r: Ref) -> Ref;
}

#[link(name = "ImageIO", kind = "framework")]
unsafe extern "C" {
    pub fn CGImageSourceCreateWithData(data: Ref, options: Ref) -> Ref;
    pub fn CGImageSourceCreateImageAtIndex(s: Ref, i: usize, options: Ref) -> Ref;
}

const FLOAT64: isize = 13;
const SINT32: isize = 3;

pub fn string(s: &str) -> Cf {
    let utf: Vec<u16> = s.encode_utf16().collect();
    Cf::own(unsafe {
        CFStringCreateWithCharacters(std::ptr::null(), utf.as_ptr(), utf.len() as isize)
    })
    .unwrap()
}
pub fn text(s: Ref) -> String {
    let n = unsafe { CFStringGetLength(s) };
    let mut utf = vec![0; n as usize];
    unsafe { CFStringGetCharacters(s, Range { start: 0, len: n }, utf.as_mut_ptr()) };
    String::from_utf16_lossy(&utf)
}
pub fn real(v: f64) -> Cf {
    Cf::own(unsafe { CFNumberCreate(std::ptr::null(), FLOAT64, (&raw const v).cast()) }).unwrap()
}
pub fn int(v: i32) -> Cf {
    Cf::own(unsafe { CFNumberCreate(std::ptr::null(), SINT32, (&raw const v).cast()) }).unwrap()
}
pub fn to_real(n: Ref) -> Option<f64> {
    let mut v = 0f64;
    (!n.is_null() && unsafe { CFNumberGetValue(n, FLOAT64, (&raw mut v).cast()) }).then_some(v)
}
pub fn data(bytes: &[u8]) -> Cf {
    Cf::own(unsafe { CFDataCreate(std::ptr::null(), bytes.as_ptr(), bytes.len() as isize) })
        .unwrap()
}
pub fn dictionary(pairs: &[(Ref, &Cf)]) -> Cf {
    let keys: Vec<Ref> = pairs.iter().map(|p| p.0).collect();
    let values: Vec<Ref> = pairs.iter().map(|p| p.1.0).collect();
    Cf::own(unsafe {
        CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            keys.len() as isize,
            &raw const kCFTypeDictionaryKeyCallBacks,
            &raw const kCFTypeDictionaryValueCallBacks,
        )
    })
    .unwrap()
}
pub fn array(items: &[&Cf]) -> Cf {
    let values: Vec<Ref> = items.iter().map(|v| v.0).collect();
    Cf::own(unsafe {
        CFArrayCreate(
            std::ptr::null(),
            values.as_ptr(),
            values.len() as isize,
            &raw const kCFTypeArrayCallBacks,
        )
    })
    .unwrap()
}
/// Borrowed elements of a CFArray.
pub fn elements(a: Ref) -> impl Iterator<Item = Ref> {
    let n = if a.is_null() {
        0
    } else {
        unsafe { CFArrayGetCount(a) }
    };
    (0..n).map(move |i| unsafe { CFArrayGetValueAtIndex(a, i) })
}
pub fn srgb() -> Cf {
    Cf::own(unsafe { CGColorSpaceCreateWithName(kCGColorSpaceSRGB) }).unwrap()
}
