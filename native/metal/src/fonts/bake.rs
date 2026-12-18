//! Turn a whole label into merged ink spans. Shared verbatim with build.rs:
//! the baked station names are exactly what `lettering` draws at run time
//! from an installed face, so artwork and fallback can never drift apart.
use ab_glyph::{Font, ScaleFont};

/// Ink box size in pixels and spans `[x0, y0, x1, y1]` (ends exclusive),
/// measured from the box's top left.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Label {
    pub width: u16,
    pub height: u16,
    pub spans: Vec<[u16; 4]>,
}

pub fn covers<F: Font>(face: &F, text: &str) -> bool {
    text.chars().all(|ch| face.glyph_id(ch).0 != 0)
}

// Center the visible ink, not the font's line box. Merge matching horizontal
// spans vertically so straight stems don't cost a quad per pixel row.
pub fn label<F: Font>(face: &F, text: &str, size: f32) -> Option<Label> {
    let font = face.as_scaled(size);
    let mut pen = 0.;
    let mut glyphs = Vec::new();
    let (mut lo, mut hi) = ([i32::MAX; 2], [i32::MIN; 2]);
    for ch in text.chars() {
        let mut glyph = font.scaled_glyph(ch);
        glyph.position.x = pen;
        pen += font.h_advance(glyph.id);
        if let Some(shape) = font.outline_glyph(glyph) {
            let b = shape.px_bounds();
            lo = [lo[0].min(b.min.x as i32), lo[1].min(b.min.y as i32)];
            hi = [hi[0].max(b.max.x as i32), hi[1].max(b.max.y as i32)];
            glyphs.push(shape);
        }
    }
    if glyphs.is_empty() {
        return None;
    }
    let (width, rows) = ((hi[0] - lo[0]) as usize, (hi[1] - lo[1]) as usize);
    // One spare column stops each run without a bounds check.
    let stride = width + 1;
    let mut ink = vec![false; stride * rows];
    for g in glyphs {
        let b = g.px_bounds();
        let (x0, y0) = (
            (b.min.x as i32 - lo[0]) as usize,
            (b.min.y as i32 - lo[1]) as usize,
        );
        g.draw(|x, y, a| {
            if a > 0.34 {
                ink[(y0 + y as usize) * stride + x0 + x as usize] = true;
            }
        });
    }
    let mut spans = Vec::new();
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
                if row[x] || (start > 0 && row[start - 1]) || !row[start..x].iter().all(|v| *v) {
                    break;
                }
                row[start..x].fill(false);
                end += 1;
            }
            spans.push([start, y, x, end].map(|v| v as u16));
        }
    }
    Some(Label {
        width: width as u16,
        height: rows as u16,
        spans,
    })
}

/// One 16×16 LED cell (bit x of row y) of a syllable, preserving the full
/// cell including final jamo (Korail Line 1 destination boards).
pub fn led_cell<F: Font>(face: &F, ch: char) -> [u16; 16] {
    let font = face.as_scaled(64.);
    let mut cell = [0; 16];
    if let Some(shape) = font.outline_glyph(font.scaled_glyph(ch)) {
        let b = shape.px_bounds();
        let scale = 16. / b.width().max(b.height());
        let mut coverage = [[0.; 16]; 16];
        shape.draw(|x, y, a| {
            let bin = |p: u32, span: f32| (8. + (p as f32 + 0.5 - span * 0.5) * scale) as usize;
            coverage[bin(y, b.height())][bin(x, b.width())] += a * scale * scale;
        });
        for (row, samples) in cell.iter_mut().zip(coverage) {
            for (x, a) in samples.into_iter().enumerate() {
                if a >= 0.32 {
                    *row |= 1 << x;
                }
            }
        }
    }
    cell
}
