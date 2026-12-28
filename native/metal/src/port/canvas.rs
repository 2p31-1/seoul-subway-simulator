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

/// Draws one picture. A fault in it, such as a colour that cannot be read,
/// leaves the rest of the picture out and is noted by the panic hook; the trip
/// goes on. In tests it still fails.
pub fn guarded(draw: impl FnOnce()) {
    if cfg!(any(test, feature = "oracle")) {
        draw();
    } else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(draw));
    }
}
/// `canvasMap(w, h, draw)` of materials.ts.
#[track_caller]
pub fn canvas_map(w: f64, h: f64, draw: impl FnOnce(&Pen, f64, f64)) -> Texture {
    let pen = Pen::new(w, h);
    guarded(|| draw(&pen, w, h));
    let mut out = Texture::canvas(pen.finish());
    out.srgb = true;
    out.anisotropy = 8.;
    out
}
/// `canvas_map` for a table of which a trip shows only a few: nothing is drawn, and no
/// pixels are kept, before a model uses the map.
pub fn canvas_map_later(w: f64, h: f64, draw: impl FnOnce(&Pen, f64, f64) + Send + 'static) -> Texture {
    let mut out = Texture::later(w as usize, h as usize, move || {
        let pen = Pen::new(w, h);
        guarded(|| draw(&pen, w, h));
        pen.finish()
    });
    out.srgb = true;
    out.anisotropy = 8.;
    out
}
