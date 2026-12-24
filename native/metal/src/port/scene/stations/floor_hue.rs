//! The hue of the platform floors of the lines west of the Han.
use crate::geom::color;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, ProfilePoint, Sweep};

/// Sweeps with a colour moved towards red and away from blue.
pub struct Hued<'a> {
    b: &'a Batch,
    red: f64,
    blue: f64,
}
/// The cool light from above turned the stone bluer than the walls. On
/// photographs both have one hue on Line 9 (494, 734, 7379, 39123), and the
/// granite of the Goldline is a warm beige (404, 520, 522, 523). The slate of
/// the airport railway has no blue in it (24980, 24642).
pub fn hued<'a>(b: &'a Batch, line: &str, nine: bool, fit: bool) -> Hued<'a> {
    let [red, blue] = match line {
        _ if WEB_LOOK => [1., 1.],
        _ if nine => [1.03, 0.9],
        "Km" if fit => [1.13, 0.9],
        "Ke" if fit => [1.02, 0.87],
        _ => [1., 1.],
    };
    Hued { b, red, blue }
}
/// Granite with a visible grain, which blurs the lamps: Line 9 (730, 737) and
/// the Goldline (519, 522, 523, 35407).
pub fn grained(line: &str, nine: bool) -> bool {
    !WEB_LOOK && (nine || line == "Km")
}
impl Hued<'_> {
    #[allow(clippy::too_many_arguments)]
    pub fn sweep_with(&self, key: Mat, a: f64, z: f64, points: &[ProfilePoint], paint: u32, tile: f64, step: f64, o: Sweep) {
        let mut paint = color(paint);
        paint.r *= self.red;
        paint.b *= self.blue;
        self.b.sweep_with(key, a, z, points, paint, tile, step, o);
    }
}
