//! 2D drawing for signs and displays. Only the outline so far; the methods
//! follow with the canvas port.

/// A finished picture of premade size.
#[derive(Debug, Default)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
}
/// The drawing side. Implemented by CoreGraphics in the app and by a list
/// of commands in comparisons with the web.
pub trait Canvas2d {
    fn set_fill_style(&mut self, color: &str);
    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64);
}
/// `canvasMap(w, h, draw)` of materials.ts, without the drawing yet.
pub fn canvas_map(w: f64, h: f64, _draw: impl FnOnce(&mut dyn Canvas2d, f64, f64)) -> crate::texture::Texture {
    let mut out = crate::texture::Texture::canvas(Canvas { width: w as u32, height: h as u32 });
    out.srgb = true;
    out.anisotropy = 8.;
    out
}
