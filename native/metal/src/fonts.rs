//! Use local faces without redistributing font files with the app.
use ab_glyph::{Font, FontArc, FontRef, ScaleFont};
use glam::Vec3;
use std::sync::OnceLock;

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

// One backing buffer for all weights. The TTC's public Regular, Medium and
// Bold faces are 0, 2 and 6; odd indices are private variants with other metrics.
fn neo(index: u32) -> Option<FontArc> {
    static TTC: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    let data = TTC.get_or_init(|| std::fs::read("/System/Library/Fonts/AppleSDGothicNeo.ttc").ok());
    let face = FontRef::try_from_slice_and_index(data.as_deref()?, index).ok()?;
    (face.glyph_id('한').0 != 0).then(|| FontArc::new(face))
}

fn system() -> &'static FontArc {
    static FACE: OnceLock<FontArc> = OnceLock::new();
    FACE.get_or_init(|| {
        neo(0)
            .or_else(|| {
                let data =
                    std::fs::read("/System/Library/Fonts/Supplemental/AppleGothic.ttf").ok()?;
                FontArc::try_from_vec(data).ok()
            })
            .expect("A Korean system font is required")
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
                installed(&["Pretendard-Regular.ttf"]).unwrap_or_else(|| system().clone())
            }),
            Self::Medium => MEDIUM.get_or_init(|| {
                installed(&["Pretendard-Medium.ttf", "Pretendard-Regular.ttf"])
                    .or_else(|| neo(2))
                    .unwrap_or_else(|| Self::Regular.face().clone())
            }),
            Self::Bold => BOLD.get_or_init(|| {
                installed(&["Pretendard-Bold.ttf", "Pretendard-SemiBold.ttf"])
                    .or_else(|| neo(6))
                    .unwrap_or_else(|| Self::Medium.face().clone())
            }),
        }
    }
}

pub fn seoul() -> &'static FontArc {
    static SEOUL: OnceLock<FontArc> = OnceLock::new();
    SEOUL.get_or_init(|| {
        installed(&["SeoulNamsanB.ttf", "SeoulNamsanM.ttf"])
            .unwrap_or_else(|| Weight::Bold.face().clone())
    })
}

pub fn korail_sign(code: &str, tunnel: bool) -> bool {
    (code.starts_with("K1") && !tunnel)
        || matches!(
            code.as_bytes().get(1),
            Some(b'c' | b'd' | b'f' | b'h' | b'i')
        )
}

pub fn station(code: &str, tunnel: bool) -> &'static FontArc {
    static KORAIL: OnceLock<FontArc> = OnceLock::new();
    if korail_sign(code, tunnel) {
        KORAIL.get_or_init(|| {
            installed(&["Korail B.ttf", "Korail M.ttf", "KORAIL.ttf"])
                .unwrap_or_else(|| Weight::Bold.face().clone())
        })
    } else if matches!(code.as_bytes().get(1), Some(b'1'..=b'8')) {
        seoul()
    } else {
        Weight::Bold.face()
    }
}

// Center the visible ink, not the font's line box. Merge matching horizontal
// spans vertically so straight stems don't cost a quad per pixel row.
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
    let face = if text.chars().all(|ch| face.glyph_id(ch).0 != 0) {
        face
    } else {
        system()
    };
    let font = face.as_scaled(size);
    let mut pen = 0.;
    let mut lo = glam::Vec2::splat(f32::INFINITY);
    let mut hi = -lo;
    let mut glyphs = Vec::new();
    for ch in text.chars() {
        let mut glyph = font.scaled_glyph(ch);
        glyph.position.x = pen;
        pen += font.h_advance(glyph.id);
        if let Some(shape) = font.outline_glyph(glyph) {
            let b = shape.px_bounds();
            lo = lo.min(glam::vec2(b.min.x, b.min.y));
            hi = hi.max(glam::vec2(b.max.x, b.max.y));
            glyphs.push(shape);
        }
    }
    if glyphs.is_empty() {
        return;
    }
    let mid = (lo + hi) * 0.5;
    let k = (w / (hi.x - lo.x)).min(h / (hi.y - lo.y));
    for g in glyphs {
        let b = g.px_bounds();
        let stride = b.width() as usize + 1;
        let rows = b.height() as usize;
        let mut ink = vec![false; stride * rows];
        g.draw(|x, y, a| ink[y as usize * stride + x as usize] = a > 0.34);
        for y in 0..rows {
            let mut x = 0;
            while x < stride {
                if !ink[y * stride + x] {
                    x += 1;
                    continue;
                }
                let start = x;
                while ink[y * stride + x] {
                    x += 1;
                }
                let mut end = y + 1;
                while end < rows {
                    let row = &mut ink[end * stride..][..stride];
                    if row[x] || (start > 0 && row[start - 1]) || !row[start..x].iter().all(|v| *v)
                    {
                        break;
                    }
                    row[start..x].fill(false);
                    end += 1;
                }
                let p = origin
                    + right * ((b.min.x + start as f32 - mid.x) * k)
                    + up * ((mid.y - b.min.y - y as f32) * k);
                let q = p + right * ((x - start) as f32 * k);
                let down = -up * ((end - y) as f32 * k);
                m.quad(p + down, q + down, q, p, color);
            }
        }
    }
}
