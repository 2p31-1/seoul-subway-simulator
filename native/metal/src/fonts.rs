//! Pretendard ships with both apps (`native/fonts`, OFL 1.1). Station-sign
//! faces stay local installs and are never redistributed.
use ab_glyph::{Font, FontArc};
use glam::Vec3;
use std::path::PathBuf;
use std::sync::OnceLock;

/// `<resources>/fonts` in either app bundle, else the checkout's
/// `native/fonts` for binaries run from `target/`.
fn bundle_dir() -> Option<PathBuf> {
    if let Some(root) = crate::resource_dir() {
        return Some(root.join("fonts"));
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    // A broken app bundle must not silently load a nearby checkout.
    if dir.ends_with("Contents/MacOS") {
        return Some(dir.join("../Resources/fonts"));
    }
    let cwd = std::env::current_dir().ok();
    exe.ancestors()
        .chain(cwd.iter().flat_map(|d| d.ancestors()))
        .map(|base| base.join("native/fonts"))
        .find(|d| d.is_dir())
}

fn bundled(name: &str) -> Option<FontArc> {
    let face = FontArc::try_from_vec(std::fs::read(bundle_dir()?.join(name)).ok()?).ok()?;
    (face.glyph_id('한').0 != 0).then_some(face)
}

#[cfg(any(target_os = "ios", all(test, target_os = "macos")))]
mod coretext;

// iOS has no user font folders and the sandbox hides system font paths.
#[cfg(not(target_os = "ios"))]
fn installed(names: &[&str]) -> Option<FontArc> {
    let user = std::env::home_dir().map(|p| p.join("Library/Fonts"));
    for name in names {
        for dir in user
            .iter()
            .cloned()
            .chain([std::path::PathBuf::from("/Library/Fonts")])
        {
            if let Ok(data) = std::fs::read(dir.join(name))
                && let Ok(font) = FontArc::try_from_vec(data)
            {
                return Some(font);
            }
        }
    }
    None
}

#[cfg(target_os = "ios")]
fn installed(_: &[&str]) -> Option<FontArc> {
    None
}

// One backing buffer for all weights. The TTC's public Regular, Medium and
// Bold faces are 0, 2 and 6; odd indices are private variants with other metrics.
#[cfg(not(target_os = "ios"))]
fn neo(index: u32) -> Option<FontArc> {
    static TTC: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    let data = TTC.get_or_init(|| std::fs::read("/System/Library/Fonts/AppleSDGothicNeo.ttc").ok());
    let face = ab_glyph::FontRef::try_from_slice_and_index(data.as_deref()?, index).ok()?;
    (face.glyph_id('한').0 != 0).then(|| FontArc::new(face))
}

// The same public faces by PostScript name, each a separate rebuilt file.
#[cfg(target_os = "ios")]
fn neo(index: u32) -> Option<FontArc> {
    let name = match index {
        0 => "AppleSDGothicNeo-Regular",
        2 => "AppleSDGothicNeo-Medium",
        6 => "AppleSDGothicNeo-Bold",
        _ => return None,
    };
    let face = FontArc::try_from_vec(coretext::face(name)?).ok()?;
    (face.glyph_id('한').0 != 0).then_some(face)
}

fn system() -> &'static FontArc {
    static FACE: OnceLock<FontArc> = OnceLock::new();
    FACE.get_or_init(|| {
        let face = neo(0);
        #[cfg(not(target_os = "ios"))]
        let face = face.or_else(|| {
            let data = std::fs::read("/System/Library/Fonts/Supplemental/AppleGothic.ttf").ok()?;
            FontArc::try_from_vec(data).ok()
        });
        face.expect("A Korean system font is required")
    })
}

pub enum Weight {
    Regular,
    Medium,
    Bold,
}
impl Weight {
    pub fn face(self) -> &'static FontArc {
        static REGULAR: OnceLock<FontArc> = OnceLock::new();
        static MEDIUM: OnceLock<FontArc> = OnceLock::new();
        static BOLD: OnceLock<FontArc> = OnceLock::new();
        match self {
            Self::Regular => REGULAR.get_or_init(|| {
                bundled("Pretendard-Regular.ttf")
                    .or_else(|| installed(&["Pretendard-Regular.ttf"]))
                    .unwrap_or_else(|| system().clone())
            }),
            Self::Medium => MEDIUM.get_or_init(|| {
                bundled("Pretendard-Medium.ttf")
                    .or_else(|| installed(&["Pretendard-Medium.ttf", "Pretendard-Regular.ttf"]))
                    .or_else(|| neo(2))
                    .unwrap_or_else(|| Self::Regular.face().clone())
            }),
            Self::Bold => BOLD.get_or_init(|| {
                bundled("Pretendard-Bold.ttf")
                    .or_else(|| installed(&["Pretendard-Bold.ttf", "Pretendard-SemiBold.ttf"]))
                    .or_else(|| neo(6))
                    .unwrap_or_else(|| Self::Medium.face().clone())
            }),
        }
    }
}

// Station-name lettering: selection rules and span merging are shared with
// build.rs, which bakes whole station names into artwork (see names.rs).
mod bake;
mod names;
mod rules;
#[cfg(test)]
mod station_tests;
#[cfg(test)]
use ab_glyph::ScaleFont;
#[allow(unused_imports)]
pub use names::{Art, led, station_art};
#[cfg(test)]
pub use names::{LOG, baked, baked_leds, requested, requested_leds};
pub use rules::{INSCRIPTION, PLATE_MAIN, PLATE_SMALL, Style, korail_plates, station_style};

impl Style {
    /// The installed signage face, or the bold UI face where it is absent.
    pub fn face(self) -> &'static FontArc {
        static FACES: [OnceLock<FontArc>; 2] = [OnceLock::new(), OnceLock::new()];
        FACES[self as usize]
            .get_or_init(|| installed(self.files()).unwrap_or_else(|| Weight::Bold.face().clone()))
    }
}

pub fn seoul() -> &'static FontArc {
    Style::Seoul.face()
}

pub fn korail_sign(code: &str, tunnel: bool) -> bool {
    rules::korail_sign(code, tunnel)
}

pub fn station(code: &str, tunnel: bool) -> &'static FontArc {
    station_style(code, tunnel).map_or_else(|| Weight::Bold.face(), Style::face)
}

/// A station name in its signage style: the build-time artwork when this
/// exact name and size was baked, else `lettering` with the installed face
/// (or its fallback). Same box fit, color and orientation either way.
pub fn name(
    m: &mut crate::Mesh,
    style: Option<Style>,
    text: &str,
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    w: f32,
    h: f32,
    color: u32,
    size: f32,
) {
    match style {
        Some(style) => match station_art(style, size, text) {
            Some(art) => art.draw(m, origin, right, up, w, h, color),
            None => lettering(m, style.face(), text, origin, right, up, w, h, color, size),
        },
        None => {
            let face = Weight::Bold.face();
            lettering(m, face, text, origin, right, up, w, h, color, size)
        }
    }
}

/// One 16×16 LED cell of `ch` in `face` (Korail Line 1 boards).
pub fn led_cell(face: &FontArc, ch: char) -> [u16; 16] {
    bake::led_cell(face, ch)
}

// Center the visible ink, not the font's line box. One quad per merged
// horizontal ink run avoids a separate texture or text-rendering pipeline.
pub fn lettering(
    m: &mut crate::Mesh,
    face: &FontArc,
    text: &str,
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    w: f32,
    h: f32,
    color: u32,
    size: f32,
) {
    let face = if bake::covers(face, text) {
        face
    } else {
        system()
    };
    if let Some(label) = bake::label(face, text, size) {
        names::emit(
            m,
            label.width,
            label.height,
            label.spans.iter().copied(),
            origin,
            right,
            up,
            w,
            h,
            color,
        );
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    // The iOS path, exercised through macOS CoreText: a rebuilt face must
    // parse and draw Hangul like the TTC face it came from.
    #[test]
    fn coretext_rebuilds_korean_faces() {
        for name in [
            "AppleSDGothicNeo-Regular",
            "AppleSDGothicNeo-Medium",
            "AppleSDGothicNeo-Bold",
        ] {
            let face = FontArc::try_from_vec(coretext::face(name).unwrap()).unwrap();
            let id = face.glyph_id('한');
            assert_ne!(id.0, 0, "{name}");
            assert!(face.outline(id).is_some(), "{name}");
            assert!(face.as_scaled(40.).h_advance(id) > 10.);
        }
        assert!(coretext::face("NoSuchFace-Regular").is_none());
    }

    // The test binary sits under native/metal/target, so this reads the
    // tracked files the apps package, not ~/Library/Fonts.
    #[test]
    fn bundled_pretendard_draws_text() {
        let dir = bundle_dir().unwrap();
        assert!(dir.ends_with("native/fonts"), "{}", dir.display());
        let mut advances = Vec::new();
        for (name, weight) in [
            ("Pretendard-Regular.ttf", Weight::Regular),
            ("Pretendard-Medium.ttf", Weight::Medium),
            ("Pretendard-Bold.ttf", Weight::Bold),
        ] {
            let face = bundled(name).expect(name);
            // v1.3.9 has 14716 glyphs; older installed copies have fewer.
            assert_eq!(face.glyph_count(), 14716, "{name}");
            let used = weight.face();
            assert_eq!(used.glyph_count(), face.glyph_count(), "{name}");
            for ch in "서울역 Seoul 1234".chars().filter(|c| *c != ' ') {
                let id = face.glyph_id(ch);
                assert_ne!(id.0, 0, "{name} {ch}");
                assert!(face.outline(id).is_some(), "{name} {ch}");
                assert_eq!(used.glyph_id(ch), id, "{name} {ch}");
            }
            let scaled = face.as_scaled(40.);
            let w: f32 = "서울역"
                .chars()
                .map(|c| scaled.h_advance(face.glyph_id(c)))
                .sum();
            assert!(w > 60., "{name} {w}");
            let mut m = crate::Mesh::default();
            lettering(
                &mut m,
                used,
                "서울역",
                Vec3::ZERO,
                Vec3::X,
                Vec3::Y,
                1.,
                0.3,
                !0,
                40.,
            );
            assert!(m.indices.len() > 60, "{name}");
            advances.push(face.as_scaled(40.).h_advance(face.glyph_id('W')));
        }
        // Three distinct weights, not one face reused.
        assert!(advances[0] < advances[2], "{advances:?}");
    }
}
