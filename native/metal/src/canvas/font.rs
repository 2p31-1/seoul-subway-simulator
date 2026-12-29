//! Font selection, metrics and shaping with the rules of the web build:
//! a family list, the weights of CSS and one fallback face per character.
use super::ffi::*;
use std::{
    sync::atomic::{AtomicU64, Ordering},
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::{Arc, LazyLock, Mutex},
};

const INTER: &[u8] = include_bytes!("fonts/inter-latin.woff2");
const INTER_EXT: &[u8] = include_bytes!("fonts/inter-latin-ext.woff2");
const BARLOW: &[u8] = include_bytes!("fonts/barlow-condensed.woff2");

// unicode-range of the @fontsource style sheets.
fn latin(c: u32) -> bool {
    matches!(c, 0..=0xff | 0x131 | 0x152..=0x153 | 0x2bb..=0x2bc | 0x2c6 | 0x2da | 0x2dc | 0x304
        | 0x308 | 0x329 | 0x2000..=0x206f | 0x20ac | 0x2122 | 0x2191 | 0x2193 | 0x2212 | 0x2215
        | 0xfeff | 0xfffd)
}
fn latin_ext(c: u32) -> bool {
    matches!(c, 0x100..=0x2ba | 0x2bd..=0x2c5 | 0x2c7..=0x2cc | 0x2ce..=0x2d7 | 0x2dd..=0x2ff
        | 0x1d00..=0x1dbf | 0x1e00..=0x1e9f | 0x1ef2..=0x1eff | 0x2020 | 0x20a0..=0x20ab
        | 0x20ad..=0x20c0 | 0x2113 | 0x2c60..=0x2c7f | 0xa720..=0xa7ff)
}

/// One face of a family list, independent of the size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct FaceId(usize);

struct Face {
    descriptor: Cf,
    covers: Option<fn(u32) -> bool>,
    /// Draw a second, offset copy: the requested weight is missing.
    embolden: bool,
    /// Grow the strokes by this share of the size, see `missing_weight`.
    boost: f64,
}

/// A face at one size.
#[derive(Debug)]
pub struct Font {
    pub ct: Cf,
    pub size: f64,
    pub embolden: bool,
    /// Pixels by which the strokes of a lighter face are widened.
    pub boost: f64,
    classic: bool,
    /// Rounded like the line metrics of Chromium.
    pub ascent: f32,
    pub descent: f32,
    pub gap: f32,
    em: std::cell::OnceCell<(f64, f64)>,
    /// Glyphs drawn as outlines by their transform, with the place in a
    /// pixel, and by the stroke of their edge.
    pub(crate) stamps: RefCell<HashMap<(Glyph, [u64; 6], [u64; 3]), super::surface::Stamp>>,
}

impl Font {
    /// Ascent, descent and gap of this font in `k` times the size.
    pub fn enlarged(&self, k: f32) -> [f32; 3] {
        let k = f64::from(k);
        let raw = unsafe { [CTFontGetAscent(self.ct.0), CTFontGetDescent(self.ct.0), CTFontGetLeading(self.ct.0)] };
        let (mut ascent, descent) = ((raw[0] * k).round(), (raw[1] * k).round());
        if self.classic {
            ascent += ((ascent + descent) * 0.15 + 0.5).floor();
        }
        [ascent, descent, raw[2] * k].map(|v| v as f32)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Spec {
    pub families: Arc<[String]>,
    pub weight: u16,
    pub italic: bool,
    /// Sixty-fourths of a pixel.
    size: u32,
    pub tabular: bool,
    /// Letters are set apart. Browsers then leave out what joins or adapts
    /// neighbours, such as the colon which Inter lifts between digits.
    spaced: bool,
}
impl Spec {
    pub fn new(families: Arc<[String]>, weight: f32, italic: bool, size: f32, tabular: bool) -> Self {
        Self {
            families,
            weight: weight.clamp(1., 1000.) as u16,
            italic,
            size: (size.max(0.) * 4096.).round() as u32,
            tabular,
            spaced: false,
        }
    }
    /// With this space between letters, in any unit.
    pub fn spaced(self, by: f64) -> Self {
        Self { spaced: by != 0., ..self }
    }
    pub fn size(&self) -> f64 {
        f64::from(self.size) / 4096.
    }
}

/// Glyphs of one face within a shaped text.
#[derive(Debug)]
pub struct Run {
    pub font: Rc<Font>,
    pub glyphs: Vec<Glyph>,
    /// Pen position relative to the start of the text.
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    /// Index of the character which produced the glyph.
    pub source: Vec<usize>,
}
#[derive(Debug)]
pub struct Shape {
    pub runs: Vec<Run>,
    /// Pen position before each character, with the total at the end.
    pub pen: Vec<f32>,
}
impl Shape {
    pub fn width(&self) -> f32 {
        *self.pen.last().unwrap()
    }
}

type FaceKey = (String, u16, bool);
/// Which faces there are and what they cover. One for all threads: CoreText
/// keeps about 270 KB for every font it has looked up substitutes for, even
/// when that font is gone, and scenes are made by ever new threads.
#[derive(Default)]
struct Faces {
    faces: Vec<Face>,
    family: HashMap<FaceKey, Vec<FaceId>>,
    glyph: HashMap<(FaceId, char), bool>,
    fallback: HashMap<(FaceId, char, u16), Option<FaceId>>,
    /// Of one family Chrome takes the face nearest to the weight it wants.
    named: HashMap<(String, u16), FaceId>,
    web: Option<[Cf; 3]>,
    /// What CoreText is asked with for a substitute, one per face.
    asked: HashMap<FaceId, Cf>,
}
static FACES: LazyLock<Mutex<Faces>> = LazyLock::new(Mutex::default);
/// PostScript names behind the family "Rail", bold and regular. Without them
/// its texts have the next family of their list.
static RAIL: Mutex<[String; 2]> = Mutex::new([String::new(), String::new()]);
static RAIL_EDITION: AtomicU64 = AtomicU64::new(0);
/// Fonts which are not installed are passed over.
pub fn set_rail(names: [&str; 2]) {
    let mut rail = RAIL.lock().unwrap_or_else(|e| e.into_inner());
    if *rail == names {
        return;
    }
    *rail = names.map(Into::into);
    drop(rail);
    FACES.lock().unwrap_or_else(|e| e.into_inner()).family.retain(|key, _| key.0 != "rail");
    RAIL_EDITION.fetch_add(1, Ordering::Release);
}
/// The fonts and laid out texts of a thread.
#[derive(Default)]
struct Library {
    fonts: HashMap<(FaceId, u32, bool, bool), Rc<Font>>,
    shapes: HashMap<(Spec, String, bool), Rc<Shape>>,
    /// `primary`의 답. 배치는 같은 글꼴을 낱말과 줄마다 다시 묻는다. 한 칸은 약 50바이트이고 `FIRSTS`개를 넘으면 비운다.
    first: HashMap<Spec, Rc<Font>>,
    /// Of `RAIL`, when the shapes were made.
    rail: u64,
}
/// Forgets what was laid out with other fonts of the family "Rail".
fn library<T>(call: impl FnOnce(&mut Library) -> T) -> T {
    LIBRARY.with_borrow_mut(|l| {
        let rail = RAIL_EDITION.load(Ordering::Acquire);
        if l.rail != rail {
            l.shapes.clear();
            l.first.clear();
            l.rail = rail;
        }
        call(l)
    })
}
thread_local! {
    static LIBRARY: RefCell<Library> = RefCell::default();
}

pub fn shape(spec: &Spec, text: &str) -> Rc<Shape> {
    library(|l| l.shape(spec, text, false))
}
/// Text of a canvas. Chromium lays out its words one by one there, so a
/// space is never kerned.
pub fn words(spec: &Spec, text: &str) -> Rc<Shape> {
    library(|l| l.shape(spec, text, true))
}
/// The first available face, whose metrics set the line box.
pub fn primary(spec: &Spec) -> Rc<Font> {
    library(|l| {
        if let Some(font) = l.first.get(spec) {
            return font.clone();
        }
        let font = l.look_up(spec);
        if l.first.len() >= FIRSTS {
            l.first.clear();
        }
        l.first.insert(spec.clone(), font.clone());
        font
    })
}
/// 스레드마다 `Library::first`에 두는 글꼴의 수.
const FIRSTS: usize = 256;

const NEO: &str = "Apple SD Gothic Neo";
/// The family of `signs`, in place of the Lucida Grande of macOS.
#[cfg(any(test, target_os = "ios"))]
const LUCIDA: &str = "seoul signs";
/// As a substitute Chrome takes its ExtraBold for 900 too, since macOS states
/// the same weight for the Heavy. Only a list with its name gets the Heavy.
const HEAVIEST: u16 = 800;

/// iOS has the Korean system font up to Bold. Widening its strokes by this
/// share of the size gives Korean letters the ink of the ExtraBold and Heavy
/// of macOS. The advances of all three are the same.
fn missing_weight(wanted: u16, face: u16) -> f64 {
    match wanted {
        _ if face != 700 => 0.,
        ..750 => 0.,
        750..850 => 0.010,
        850.. => 0.028,
    }
}

/// What macOS draws as plain signs, although the system offers a coloured
/// picture: Emoji_Presentation of Unicode is "no".
fn plain_sign(c: char) -> bool {
    !matches!(c as u32, 0x231a..=0x231b | 0x23e9..=0x23ec | 0x23f0 | 0x23f3 | 0x25fd..=0x25fe | 0x2614..=0x2615
        | 0x2648..=0x2653 | 0x267f | 0x2693 | 0x26a1 | 0x26aa..=0x26ab | 0x26bd..=0x26be | 0x26c4..=0x26c5
        | 0x26ce | 0x26d4 | 0x26ea | 0x26f2..=0x26f3 | 0x26f5 | 0x26fa | 0x26fd | 0x2705 | 0x270a..=0x270b
        | 0x2728 | 0x274c | 0x274e | 0x2753..=0x2755 | 0x2757 | 0x2795..=0x2797 | 0x27b0 | 0x27bf
        | 0x2b1b..=0x2b1c | 0x2b50 | 0x2b55 | 0x1f000..)
}
/// Where the signs are looked for, in the order of macOS.
const SIGNS: [&str; 5] = [NEO, "Hiragino Sans", "Menlo", "Zapf Dingbats", "Apple Symbols"];

/// A font file kept in the application.
pub(crate) fn descriptor(bytes: &[u8]) -> Cf {
    Cf::own(unsafe { CTFontManagerCreateFontDescriptorFromData(data(bytes).0) }).expect("CoreText could not read an embedded font")
}

impl Faces {
    fn add(&mut self, descriptor: Cf, covers: Option<fn(u32) -> bool>, embolden: bool) -> FaceId {
        self.faces.push(Face {
            descriptor,
            covers,
            embolden,
            boost: 0.,
        });
        FaceId(self.faces.len() - 1)
    }

    fn web(&mut self, index: usize) -> Cf {
        self.web
            .get_or_insert_with(|| {
                [INTER, INTER_EXT, BARLOW].map(descriptor)
            })[index]
            .clone()
    }

    /// Faces of one family name, or nothing when it is not installed.
    fn family(&mut self, name: &str, weight: u16, italic: bool) -> Vec<FaceId> {
        let key = (name.to_lowercase(), weight, italic);
        if let Some(found) = self.family.get(&key) {
            return found.clone();
        }
        let found = match key.0.as_str() {
            "inter variable" => [(0, latin as fn(u32) -> bool), (1, latin_ext)]
                .map(|(index, covers)| {
                    let axis = int(i32::from_be_bytes(*b"wght"));
                    let value = real(f64::from(weight.clamp(100, 900)));
                    let variation = dictionary(&[(axis.0, &value)]);
                    let attributes =
                        dictionary(&[(unsafe { kCTFontVariationAttribute }, &variation)]);
                    let base = self.web(index);
                    let d = Cf::own(unsafe {
                        CTFontDescriptorCreateCopyWithAttributes(base.0, attributes.0)
                    })
                    .unwrap();
                    self.add(d, Some(covers), false)
                })
                .to_vec(),
            "barlow condensed" => {
                let d = self.web(2);
                // Only the semibold is shipped. Chromium emboldens it from 700.
                vec![self.add(d, Some(latin), false)]
            }
            // @font-face rules of seoul/style.css resolve local files.
            "rail" => {
                let name = RAIL.lock().unwrap_or_else(|e| e.into_inner())[usize::from(weight < 600)].clone();
                self.local(&[&name])
            }
            "seoul" => self.local(if weight >= 600 {
                &["SeoulNamsanB", "SeoulNamsan B", "서울남산체 B"]
            } else {
                &["SeoulNamsanM", "SeoulNamsan M", "서울남산체 M"]
            }),
            #[cfg(any(test, target_os = "ios"))]
            LUCIDA => {
                let d = descriptor(&super::signs::font(weight >= 600));
                vec![self.add(d, None, false)]
            }
            "sans-serif" | "ui-sans-serif" => self.family("Helvetica", weight, italic),
            "serif" => self.family("Times", weight, italic),
            "monospace" => self.family("Courier", weight, italic),
            _ => self.installed(name, weight, italic).into_iter().collect(),
        };
        self.family.insert(key, found.clone());
        found
    }

    fn local(&mut self, names: &[&str]) -> Vec<FaceId> {
        for name in names {
            let attributes = dictionary(&[(unsafe { kCTFontNameAttribute }, &string(name))]);
            let d = Cf::own(unsafe { CTFontDescriptorCreateWithAttributes(attributes.0) }).unwrap();
            let font =
                Cf::own(unsafe { CTFontCreateWithFontDescriptor(d.0, 16., std::ptr::null()) });
            // CoreText substitutes a missing name. Accept only the real one.
            if font.is_some_and(|f| {
                Cf::own(unsafe { CTFontCopyPostScriptName(f.0) }).is_some_and(|n| text(n.0) == *name)
            }) {
                return vec![self.add(d, None, false)];
            }
        }
        Vec::new()
    }

    /// Nearest weight within an installed family by the CSS matching order.
    fn installed(&mut self, name: &str, weight: u16, italic: bool) -> Option<FaceId> {
        let attributes = dictionary(&[(unsafe { kCTFontFamilyNameAttribute }, &string(name))]);
        let query = Cf::own(unsafe { CTFontDescriptorCreateWithAttributes(attributes.0) })?;
        let key = [&string_ref(unsafe { kCTFontFamilyNameAttribute })];
        let mandatory = set(&key);
        let all = Cf::own(unsafe {
            CTFontDescriptorCreateMatchingFontDescriptors(query.0, mandatory.0)
        })?;
        let mut best: Option<(i32, u16, Ref)> = None;
        for d in elements(all.0) {
            let Some(traits) =
                Cf::own(unsafe { CTFontDescriptorCopyAttribute(d, kCTFontTraitsAttribute) })
            else {
                continue;
            };
            let number = |k| to_real(unsafe { CFDictionaryGetValue(traits.0, k) }).unwrap_or(0.);
            let flags = number(unsafe { kCTFontSymbolicTrait }) as u32;
            let mut face = css_weight(number(unsafe { kCTFontWeightTrait }));
            // ExtraBold and Heavy of the Korean system font state one weight.
            let heavy = |n: Cf| text(n.0).ends_with("-Heavy");
            if face == 800 && Cf::own(unsafe { CTFontDescriptorCopyAttribute(d, kCTFontNameAttribute) }).is_some_and(heavy) {
                face = 900;
            }
            let (w, f) = (i32::from(weight), i32::from(face));
            // Preferred direction first: lighter below 400, heavier above 500.
            let order = if w == f {
                0
            } else if (400..=500).contains(&w) {
                if f > w && f <= 500 { f - w } else if f < w { 1000 + w - f } else { 2000 + f - w }
            } else if w < 400 {
                if f < w { w - f } else { 1000 + f - w }
            } else if f > w {
                f - w
            } else {
                1000 + w - f
            };
            let slanted = flags & 1 != 0;
            let condensed = flags & (1 << 6) != 0;
            let order = order + if slanted == italic { 0 } else { 10000 } + i32::from(condensed) * 20000;
            if best.is_none_or(|b| order < b.0) {
                best = Some((order, face, d));
            }
        }
        let (_, face, d) = best?;
        let d = Cf::keep(d)?;
        let id = self.add(d, None, weight >= 600 && face < 600);
        if name.eq_ignore_ascii_case(NEO) {
            self.faces[id.0].boost = missing_weight(weight, face);
        }
        Some(id)
    }

    fn faces(&mut self, spec: &Spec) -> Vec<FaceId> {
        let mut list = Vec::new();
        for name in spec.families.iter() {
            list.extend(self.family(name, spec.weight, spec.italic));
        }
        if list.is_empty() {
            list = self.family("Times", spec.weight, spec.italic);
        }
        list
    }

    fn has(&mut self, id: FaceId, c: char) -> bool {
        if self.faces[id.0].covers.is_some_and(|f| !f(c as u32)) {
            return false;
        }
        if let Some(&v) = self.glyph.get(&(id, c)) {
            return v;
        }
        let font = Cf::own(unsafe {
            CTFontCreateWithFontDescriptor(self.faces[id.0].descriptor.0, 16., std::ptr::null())
        })
        .unwrap();
        let mut utf = [0; 2];
        let n = c.encode_utf16(&mut utf).len();
        let mut glyphs = [0; 2];
        let found = unsafe {
            CTFontGetGlyphsForCharacters(font.0, utf.as_ptr(), glyphs.as_mut_ptr(), n as isize)
        };
        self.glyph.insert((id, c), found);
        found
    }

    fn asked(&mut self, id: FaceId) -> Cf {
        let face = &self.faces[id.0];
        self.asked
            .entry(id)
            .or_insert_with(|| Cf::own(unsafe { CTFontCreateWithFontDescriptor(face.descriptor.0, 16., std::ptr::null()) }).unwrap())
            .clone()
    }

    /// Whether macOS draws this sign, which the face lacks, with Lucida Grande.
    #[cfg(any(test, target_os = "ios"))]
    fn lucida(&self, base: FaceId, c: char) -> bool {
        super::signs::has(c) && (self.sans(base) || self.name(base) == NEO)
    }
    fn name(&self, id: FaceId) -> String {
        let name = unsafe { CTFontDescriptorCopyAttribute(self.faces[id.0].descriptor.0, kCTFontFamilyNameAttribute) };
        Cf::own(name).map(|f| text(f.0)).unwrap_or_default()
    }
    /// Inter and Barlow, which come with the application, and two of macOS.
    fn sans(&self, id: FaceId) -> bool {
        self.faces[id.0].covers.is_some() || matches!(self.name(id).as_str(), "Helvetica" | "Arial")
    }
    /// System substitute for a character missing from the whole list. Chrome
    /// asks for it in steps of a hundred: 640 gets the semibold, not the bold.
    fn substitute(&mut self, base: FaceId, c: char, weight: u16) -> Option<FaceId> {
        let weight = (weight + 50) / 100 * 100;
        if let Some(&v) = self.fallback.get(&(base, c, weight)) {
            return v;
        }
        // Known without asking for the faces most signs use. The first question
        // to each face costs CoreText 15 to 30 ms, and a train has seven.
        // Serif faces get AppleMyungjo.
        if matches!(c, '\u{ac00}'..='\u{d7a3}')
            && self.sans(base)
            && let Some(&neo) = self.family(NEO, weight.min(HEAVIEST), false).first()
        {
            return Some(neo);
        }
        // All of them get the answer of the Korean system font, so ask once.
        if matches!(c, '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}')
            && self.sans(base)
            && let Some(&neo) = self.family(NEO, weight.min(HEAVIEST), false).first()
        {
            return self.substitute(neo, c, weight);
        }
        #[cfg(target_os = "ios")]
        if self.lucida(base, c) {
            return self.family(LUCIDA, weight, false).first().copied();
        }
        let font = self.asked(base);
        let s = string(&c.to_string());
        let range = Range {
            start: 0,
            len: c.len_utf16() as isize,
        };
        let other = Cf::own(unsafe { CTFontCreateForString(font.0, s.0, range) });
        let found = other.and_then(|f| {
            let family = text(Cf::own(unsafe { CTFontCopyFamilyName(f.0) })?.0);
            if family == NEO || family == ".Apple SD Gothic NeoI" {
                return self.family(NEO, weight.min(HEAVIEST), false).first().copied();
            }
            if family == "LastResort" {
                return None;
            }
            // iOS prefers the coloured pictures: ↔ between two bus stops.
            if cfg!(target_os = "ios") && family == "Apple Color Emoji" && plain_sign(c) {
                for name in SIGNS {
                    if let Some(&id) = self.family(name, weight.min(HEAVIEST), false).first()
                        && self.has(id, c)
                    {
                        return Some(id);
                    }
                }
            }
            // The Hiragino faces do not follow the scale of CSS. Chrome has the
            // one which goes with the Korean system font of the weight.
            let f = if family.starts_with("Hiragino Sans") {
                let neo = *self.family(NEO, weight.min(HEAVIEST), false).first()?;
                let font = self.asked(neo);
                Cf::own(unsafe { CTFontCreateForString(font.0, s.0, range) })?
            } else {
                f
            };
            let mut name = text(Cf::own(unsafe { CTFontCopyPostScriptName(f.0) })?.0);
            // iOS is asked with the Bold, but has this face of macOS.
            if cfg!(target_os = "ios") && weight >= 800 && name == "HiraginoSans-W6" {
                name = "HiraginoSans-W7".to_string();
            }
            if let Some(&id) = self.named.get(&(name.clone(), weight)) {
                return Some(id);
            }
            if !family.starts_with("Hiragino Sans")
                && let Some(id) = self.installed(&family, weight, false)
            {
                self.named.insert((name, weight), id);
                return Some(id);
            }
            let attributes = dictionary(&[(unsafe { kCTFontNameAttribute }, &string(&name))]);
            let d = Cf::own(unsafe { CTFontDescriptorCreateWithAttributes(attributes.0) })?;
            let id = self.add(d, None, false);
            self.named.insert((name, weight), id);
            Some(id)
        });
        self.fallback.insert((base, c, weight), found);
        found
    }
}
impl Library {
    /// The first face of the list, found by its names.
    fn look_up(&mut self, spec: &Spec) -> Rc<Font> {
        let mut all = FACES.lock().unwrap();
        let faces = all.faces(spec);
        self.font(&all, faces[0], spec)
    }
    fn font(&mut self, all: &Faces, id: FaceId, spec: &Spec) -> Rc<Font> {
        if let Some(font) = self.fonts.get(&(id, spec.size, spec.tabular, spec.spaced)) {
            return font.clone();
        }
        let face = &all.faces[id.0];
        let mut descriptor = face.descriptor.clone();
        if spec.tabular || spec.spaced {
            let feature = |tag: &str, value| {
                dictionary(&[
                    (unsafe { kCTFontOpenTypeFeatureTag }, &string(tag)),
                    (unsafe { kCTFontOpenTypeFeatureValue }, &int(value)),
                ])
            };
            let mut features = Vec::new();
            if spec.tabular {
                features.push(feature("tnum", 1));
            }
            if spec.spaced {
                features.extend(["calt", "liga", "clig"].map(|tag| feature(tag, 0)));
            }
            let features: Vec<&Cf> = features.iter().collect();
            let attributes = dictionary(&[(
                unsafe { kCTFontFeatureSettingsAttribute },
                &array(&features),
            )]);
            if let Some(d) = Cf::own(unsafe {
                CTFontDescriptorCreateCopyWithAttributes(descriptor.0, attributes.0)
            }) {
                descriptor = d;
            }
        }
        let size = spec.size();
        let ct = Cf::own(unsafe {
            CTFontCreateWithFontDescriptor(descriptor.0, size.max(1e-3), std::ptr::null())
        })
        .unwrap();
        // Blink enlarges the three classic Mac families to the line height
        // of their counterparts on other systems.
        let family = Cf::own(unsafe { CTFontCopyFamilyName(ct.0) }).map(|f| text(f.0));
        let classic = matches!(family.as_deref(), Some("Helvetica" | "Times" | "Courier"));
        let mut font = Font { ct, size, embolden: face.embolden, boost: face.boost * size, classic, ascent: 0., descent: 0., gap: 0., em: Default::default(), stamps: RefCell::default() };
        [font.ascent, font.descent, font.gap] = font.enlarged(1.);
        let font = Rc::new(font);
        self.fonts
            .insert((id, spec.size, spec.tabular, spec.spaced), font.clone());
        font
    }

    fn shape(&mut self, spec: &Spec, source: &str, words: bool) -> Rc<Shape> {
        let key = (spec.clone(), source.to_owned(), words);
        if let Some(s) = self.shapes.get(&key) {
            return s.clone();
        }
        let mut all = FACES.lock().unwrap();
        let faces = all.faces(spec);
        let chars: Vec<char> = source.chars().collect();
        let mut owner = Vec::with_capacity(chars.len());
        // Chrome keeps the substitutes it took for a script, and looks there
        // before it asks the system again: the Chinese face of a first letter
        // also draws the next one, which alone would have been Korean.
        let mut used: [Vec<FaceId>; 5] = Default::default();
        for (&c, script) in chars.iter().zip(scripts(&chars, words)) {
            if words && c == ' ' {
                used[Script::Signs as usize].clear();
            }
            let used = &mut used[script as usize];
            let found = faces.iter().chain(used.iter()).copied().find(|&f| all.has(f, c));
            owner.push(found.unwrap_or_else(|| {
                let other = all.substitute(faces[0], c, spec.weight);
                used.extend(other);
                other.unwrap_or(faces[0])
            }));
        }
        let mut shape = Shape {
            runs: Vec::new(),
            pen: Vec::with_capacity(chars.len() + 1),
        };
        let mut pen = 0.;
        let mut start = 0;
        while start < chars.len() {
            let mut end = start + 1;
            let split = |i: usize| words && (chars[i] == ' ') != (chars[start] == ' ');
            while end < chars.len() && owner[end] == owner[start] && !split(end) {
                end += 1;
            }
            let font = self.font(&all, owner[start], spec);
            pen = line(&font, &chars[start..end], start, pen, &mut shape);
            start = end;
        }
        shape.pen.push(pen);
        let shape = Rc::new(shape);
        if self.shapes.len() > 4096 {
            self.shapes.clear();
        }
        self.shapes.insert(key, shape.clone());
        shape
    }
}

/// What substitutes are kept apart for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Script {
    /// A word without letters. Nothing is kept for the next one.
    Signs,
    Other,
    Hangul,
    Kana,
    Han,
}
/// Signs, digits and spaces belong to the letters before them, or at the start
/// to those which follow. With `words` only within one word.
fn scripts(chars: &[char], words: bool) -> Vec<Script> {
    let of = |c: char| match c {
        '\u{1100}'..='\u{11ff}' | '\u{3131}'..='\u{318e}' | '\u{ac00}'..='\u{d7a3}' => Some(Script::Hangul),
        '\u{3041}'..='\u{3096}' | '\u{30a1}'..='\u{30fa}' => Some(Script::Kana),
        '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' => Some(Script::Han),
        c if c.is_alphabetic() => Some(Script::Other),
        _ => None,
    };
    let mut out = Vec::with_capacity(chars.len());
    for word in chars.split_inclusive(|&c| words && c == ' ') {
        let mut now = word.iter().find_map(|&c| of(c)).unwrap_or(Script::Signs);
        out.extend(word.iter().map(|&c| {
            now = of(c).unwrap_or(now);
            now
        }));
    }
    out
}

fn string_ref(r: Ref) -> Cf {
    Cf::keep(r).unwrap()
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeSetCallBacks: std::ffi::c_void;
    fn CFSetCreate(a: Ref, values: *const Ref, n: isize, k: *const std::ffi::c_void) -> Ref;
}
fn set(items: &[&Cf]) -> Cf {
    let values: Vec<Ref> = items.iter().map(|v| v.0).collect();
    Cf::own(unsafe {
        CFSetCreate(
            std::ptr::null(),
            values.as_ptr(),
            values.len() as isize,
            &raw const kCFTypeSetCallBacks,
        )
    })
    .unwrap()
}

/// CoreText weight trait to the CSS scale.
fn css_weight(trait_value: f64) -> u16 {
    const SCALE: [(f64, u16); 9] = [
        (-0.8, 100),
        (-0.6, 200),
        (-0.4, 300),
        (0., 400),
        (0.23, 500),
        (0.3, 600),
        (0.4, 700),
        (0.56, 800),
        (0.62, 900),
    ];
    SCALE
        .iter()
        .min_by(|a, b| {
            (a.0 - trait_value)
                .abs()
                .total_cmp(&(b.0 - trait_value).abs())
        })
        .unwrap()
        .1
}

fn line(font: &Rc<Font>, chars: &[char], first: usize, start: f32, out: &mut Shape) -> f32 {
    let source: String = chars.iter().collect();
    let attributes = dictionary(&[(unsafe { kCTFontAttributeName }, &font.ct)]);
    let attributed = Cf::own(unsafe {
        CFAttributedStringCreate(std::ptr::null(), string(&source).0, attributes.0)
    })
    .unwrap();
    let line = Cf::own(unsafe { CTLineCreateWithAttributedString(attributed.0) }).unwrap();
    // UTF-16 offset to character index.
    let mut index = Vec::with_capacity(chars.len());
    for (i, c) in chars.iter().enumerate() {
        index.resize(index.len() + c.len_utf16(), i);
    }
    let mut advance = vec![0f32; chars.len()];
    for run in elements(unsafe { CTLineGetGlyphRuns(line.0) }) {
        let n = unsafe { CTRunGetGlyphCount(run) } as usize;
        if n == 0 {
            continue;
        }
        let all = Range { start: 0, len: 0 };
        let mut glyphs = vec![0; n];
        let mut at = vec![Point::default(); n];
        let mut adv = vec![Point::default(); n];
        let mut indices = vec![0isize; n];
        unsafe {
            CTRunGetGlyphs(run, all, glyphs.as_mut_ptr());
            CTRunGetPositions(run, all, at.as_mut_ptr());
            CTRunGetAdvances(run, all, adv.as_mut_ptr());
            CTRunGetStringIndices(run, all, indices.as_mut_ptr());
        }
        let source: Vec<usize> = indices.iter().map(|&i| first + index[i as usize]).collect();
        for (s, a) in source.iter().zip(&adv) {
            advance[s - first] += a.x as f32;
        }
        out.runs.push(Run {
            font: font.clone(),
            glyphs,
            x: at.iter().map(|p| start + p.x as f32).collect(),
            y: at.iter().map(|p| p.y as f32).collect(),
            source,
        });
    }
    let mut pen = start;
    for a in advance {
        out.pen.push(pen);
        pen += a;
    }
    pen
}

impl Font {
    /// Ascent and descent of the em box, from the typographic metrics. The
    /// "middle" baseline of canvas lies halfway between them.
    pub fn em_box(&self) -> (f64, f64) {
        *self.em.get_or_init(|| self.read_em_box())
    }
    fn read_em_box(&self) -> (f64, f64) {
        let table = Cf::own(unsafe {
            CTFontCopyTable(self.ct.0, u32::from_be_bytes(*b"OS/2"), 0)
        });
        let read = table.and_then(|t| {
            let bytes = unsafe {
                std::slice::from_raw_parts(CFDataGetBytePtr(t.0), CFDataGetLength(t.0) as usize)
            };
            let at = |i: usize| Some(f64::from(i16::from_be_bytes(bytes.get(i..i + 2)?.try_into().ok()?)));
            Some((at(68)?, -at(70)?))
        });
        let (a, d) = match read {
            Some((a, d)) if a > 0. && a + d > 0. => (a, d),
            _ => (f64::from(self.ascent), f64::from(self.descent)),
        };
        // Kept in sixty-fourths of a pixel, like every length of a layout.
        let unit = |v: f64| (v * 64.).round() / 64.;
        let a = a * self.size / (a + d);
        (unit(a), unit(self.size - a))
    }
}

impl Run {
    /// Ink bounds (left, top, right, bottom), y downwards from the baseline.
    pub fn ink(&self) -> Option<[f64; 4]> {
        let mut rects = vec![Rect::default(); self.glyphs.len()];
        unsafe {
            CTFontGetBoundingRectsForGlyphs(
                self.font.ct.0,
                0,
                self.glyphs.as_ptr(),
                rects.as_mut_ptr(),
                rects.len() as isize,
            )
        };
        rects
            .iter()
            .zip(&self.x)
            .filter(|(r, _)| r.w > 0.)
            .map(|(r, &x)| {
                let x = f64::from(x) + r.x;
                [x, -(r.y + r.h), x + r.w, -r.y]
            })
            .reduce(|a, b| {
                [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(families: &[&str], weight: f32, size: f32) -> Spec {
        let list: Vec<String> = families.iter().map(|s| s.to_string()).collect();
        Spec::new(list.into(), weight, false, size, false)
    }

    #[test]
    fn spaced_letters_do_not_adapt_to_their_neighbours() {
        // Compared with Chrome 158, also with digits of one width.
        for tabular in [false, true] {
            for (text, at) in [("12:00", 2), ("1×", 1), ("(A)", 0)] {
                let glyph = |text: &str, at: usize, by| {
                    let spec = Spec::new(vec!["Inter Variable".to_string()].into(), 620., false, 14., tabular).spaced(by);
                    shape(&spec, text).runs[0].glyphs[at]
                };
                let alone = text.chars().nth(at).unwrap().to_string();
                assert_eq!(glyph(text, at, -0.35), glyph(&alone, 0, -0.35), "{text}");
                assert_ne!(glyph(text, at, 0.), glyph(&alone, 0, 0.), "{text}");
            }
        }
    }

    /// 적어 둔 글꼴은 이름으로 다시 찾은 것과 같은 하나다.
    #[test]
    fn a_first_face_is_the_one_its_names_give() {
        for families in [&["Inter Variable", NEO, "sans-serif"][..], &["Barlow Condensed"], &[NEO, "sans-serif"], &["없는 글꼴"]] {
            for (weight, size) in [(400., 13.), (640., 13.), (700., 20.5)] {
                for (tabular, by) in [(false, 0.), (true, 0.), (false, 0.08), (true, 0.08)] {
                    let list: Vec<String> = families.iter().map(|s| s.to_string()).collect();
                    // 같은 목록을 새로 만들어 물어도 같다.
                    let ask = || Spec::new(list.clone().into(), weight, false, size, tabular).spaced(by);
                    let first = primary(&ask());
                    assert!(Rc::ptr_eq(&first, &primary(&ask())));
                    assert!(Rc::ptr_eq(&first, &library(|l| l.look_up(&ask()))), "{families:?} {weight} {size}");
                }
            }
        }
        for i in 0..2 * FIRSTS {
            primary(&spec(&[NEO], 400., 10. + i as f32 / 64.));
        }
        assert!(library(|l| l.first.len()) <= FIRSTS);
    }

    #[test]
    fn every_korean_weight_has_its_face() {
        let name = |weight| {
            let face = primary(&spec(&[NEO], weight, 13.));
            text(Cf::own(unsafe { CTFontCopyPostScriptName(face.ct.0) }).unwrap().0)
        };
        let faces = [(400., "Regular"), (500., "Medium"), (590., "SemiBold"), (700., "Bold"), (800., "ExtraBold"), (900., "Heavy")];
        for (weight, face) in faces {
            assert_eq!(name(weight), format!("AppleSDGothicNeo-{face}"));
        }
    }

    // `substitute` relies on this.
    #[test]
    fn korean_syllables_are_drawn_with_gothic_neo() {
        {
            let mut l = FACES.lock().unwrap();
            for (name, weight) in [("Barlow Condensed", 600), ("Barlow Condensed", 800), ("Inter Variable", 400), ("Inter Variable", 800),
                ("Helvetica", 400), ("Helvetica", 700), ("Arial", 400), ("Arial", 900)]
            {
                let base = l.family(name, weight, false)[0];
                assert!(l.sans(base), "{name}");
                let font = Cf::own(unsafe { CTFontCreateWithFontDescriptor(l.faces[base.0].descriptor.0, 16., std::ptr::null()) }).unwrap();
                for c in ('\u{ac00}'..='\u{d7a3}').step_by(11) {
                    let other = Cf::own(unsafe { CTFontCreateForString(font.0, string(&c.to_string()).0, Range { start: 0, len: 1 }) }).unwrap();
                    assert_eq!(text(Cf::own(unsafe { CTFontCopyFamilyName(other.0) }).unwrap().0), NEO, "{name} {c}");
                }
            }
            let serif = l.family("Times", 700, false)[0];
            assert!(!l.sans(serif));
        }
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn macos_takes_lucida_grande_where_ios_takes_its_copy() {
        let mut l = FACES.lock().unwrap();
        for family in ["Helvetica", "Arial", "Inter Variable", "Barlow Condensed", NEO] {
            for (weight, face) in [(400, "LucidaGrande"), (500, "LucidaGrande"), (600, "LucidaGrande-Bold"), (700, "LucidaGrande-Bold"), (900, "LucidaGrande-Bold")] {
                let base = l.family(family, weight, false)[0];
                for c in "←↑→↓↵∙▶".chars().filter(|&c| !l.has(base, c)).collect::<Vec<_>>() {
                    assert!(l.lucida(base, c), "{family} {c}");
                    let other = l.substitute(base, c, weight).unwrap();
                    let font = l.asked(other);
                    assert_eq!(text(Cf::own(unsafe { CTFontCopyPostScriptName(font.0) }).unwrap().0), face, "{family} {weight} {c}");
                }
                assert!(!l.lucida(base, '↔'));
            }
        }
        let serif = l.family("Times", 400, false)[0];
        assert!(!l.lucida(serif, '▶'));
    }

    // measureText() of Chromium 14x on macOS for the same strings.
    #[test]
    fn hangul_falls_back_to_the_weight_chrome_takes() {
        // Compared with the pixels of Chrome 158.
        for (weight, face) in [(620., "SemiBold"), (640., "SemiBold"), (650., "Bold"), (700., "Bold"), (720., "Bold"), (450., "Medium"), (800., "ExtraBold"), (900., "ExtraBold")] {
            let shape = shape(&spec(&["Inter Variable", "sans-serif"], weight, 20.), "하");
            let name = text(Cf::own(unsafe { CTFontCopyPostScriptName(shape.runs[0].font.ct.0) }).unwrap().0);
            assert_eq!(name, format!("AppleSDGothicNeo-{face}"), "{weight}");
        }
    }
    // Faces found by comparing the pixels of Chrome 158, one browser per text.
    #[test]
    fn a_substitute_also_draws_the_letters_after_it() {
        let names = |family: &str, weight, words: &str| {
            let shape = super::words(&spec(&[family, "sans-serif"], weight, 20.), words);
            let mut out = vec![String::new(); words.chars().count()];
            for run in &shape.runs {
                let name = text(Cf::own(unsafe { CTFontCopyPostScriptName(run.font.ct.0) }).unwrap().0);
                let name = name.replace("AppleSDGothicNeo-", "").replace("HiraginoSans", "");
                run.source.iter().for_each(|&i| out[i] = name.clone());
            }
            out.join(" ")
        };
        for (family, weight, words, expected) in [
            ("sans-serif", 500., "换站", "GB-W6 GB-W6"),
            ("sans-serif", 500., "站换", "Medium GB-W6"),
            ("sans-serif", 400., "乗站", "-W3 -W3"),
            ("sans-serif", 800., "乗换", "-W7 GB-W6"),
            ("sans-serif", 700., "ナ换站", "Bold GB-W6 GB-W6"),
            ("sans-serif", 700., "가 ③ →", "Bold Helvetica-Bold Bold Helvetica-Bold LucidaGrande-Bold"),
            (NEO, 500., "换站", "GB-W6 Medium"),
            (NEO, 500., "乗换", "-W4 GB-W6"),
            (NEO, 700., "一换站", "Bold GB-W6 Bold"),
        ] {
            assert_eq!(names(family, weight, words), expected, "{family} {weight} {words}");
        }
    }
    #[test]
    fn widths_match_the_browser() {
        let inter = ["Inter Variable", NEO];
        for (families, weight, size, text, expected) in [
            (&["sans-serif"][..], 700., 15., "AVATAR Wave", 100.87646),
            (&["sans-serif"], 700., 15., "3호선", 34.29227),
            (&["sans-serif"], 400., 12., "옥수 정차 중", 58.56792),
            (&["sans-serif"], 900., 35., "335  옥수", 138.39423),
            (&["Inter Variable", "sans-serif"], 600., 42., "12:00:00", 181.5331),
            (&["Inter Variable", "sans-serif"], 600., 42., "AVATAR Wave", 286.9433),
            (&inter, 400., 12.5, "옥수 정차 중", 61.09375),
            (&inter, 400., 12.5, "→", 8.8125),
            (&inter, 400., 12.5, "↑", 10.42480),
            (&inter, 730., 21., "가속해 출발하세요", 150.18224),
            (&inter, 730., 21., "1×", 23.41734),
            (&inter, 730., 21., "12:00:00", 93.72327),
            (&["Arial", NEO], 800., 88., "335  옥수", 347.96265),
            (&["Barlow Condensed"], 600., 57., "AVATAR Wave", 262.31396),
            (&["Barlow Condensed"], 600., 57., "0", 25.64999),
            (&[NEO], 700., 20., "335  옥수", 76.81993),
            (&[NEO], 700., 20., "12:00:00", 80.83998),
        ] {
            let got = shape(&spec(families, weight, size), text).width();
            assert!(
                (got - expected).abs() < 0.05,
                "{families:?} {weight} {size} {text}: {got} for {expected}"
            );
        }
    }

    #[test]
    fn line_metrics_are_rounded_like_the_browser() {
        for (families, size, expected) in [
            (&["Inter Variable"][..], 12.5, (12., 3.)),
            (&["Inter Variable"], 42., (41., 10.)),
            (&["sans-serif"], 35., (32., 8.)),
            (&["Barlow Condensed"], 57., (57., 11.)),
            (&[NEO], 20., (18., 6.)),
            (&["Arial"], 88., (80., 19.)),
        ] {
            let f = primary(&spec(families, 400., size));
            assert_eq!((f.ascent, f.descent), expected, "{families:?} {size}");
        }
    }
}
