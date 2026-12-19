//! Signs, maps and displays, drawn by `seoul-canvas` with CoreGraphics.
use crate::texture::Texture;
pub use seoul_canvas::pen::{
    Align, Baseline, Bitmap, Blend, Cap, Font, Gradient, Join, Outline, Paint, Pen, Radii, Stack, TextMetrics, css, hex, rgba,
};
pub use seoul_canvas::{color::Color as Ink, surface::Image as Picture};

/// A finished picture behind a texture.
pub type Canvas = Bitmap;

/// `font` and `latin` of materials.ts.
pub const JAPANESE: Stack = &["Noto Sans JP Variable", "Yu Gothic UI", "sans-serif"];
pub const LATIN: Stack = &["Inter Variable", "Arial", "sans-serif"];

/// `canvasMap(w, h, draw)` of materials.ts.
#[track_caller]
pub fn canvas_map(w: f64, h: f64, draw: impl FnOnce(&Pen, f64, f64)) -> Texture {
    let pen = Pen::new(w, h);
    draw(&pen, w, h);
    let mut out = Texture::canvas(pen.finish());
    out.srgb = true;
    out.anisotropy = 8.;
    out
}
