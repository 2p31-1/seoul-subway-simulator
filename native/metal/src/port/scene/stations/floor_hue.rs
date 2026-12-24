//! The hue of the platform floors of the lines west of the Han.
use crate::geom::color;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, ProfilePoint, Sweep};
use crate::scene::platform_finish::{GRAIN_PAVING, PLANK_PAVING};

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
/// The finish of a ticket hall.
#[derive(Clone, Copy)]
pub struct HallHue {
    pub stone: Mat,
    pub floor: u32,
    /// Light on the floor and on the ceiling, against that of the other lines.
    pub ground: f64,
    pub roof: f64,
    /// How clearly the floor shows the lamps, see `mirror_lamp`.
    pub shine: f64,
}
/// The halls of Line 9 have the granite of its platforms. Beside a column the
/// floor is nearly as bright and the ceiling three quarters as bright (30230,
/// 23474, 27394, 29928, 40857 and 30259). The lamps show in it as distinct
/// spots, with a blur from the grain.
pub fn hall(line: &str, id: &str) -> Option<HallHue> {
    let granite = HallHue { stone: GRAIN_PAVING, floor: 0xf0ebe0, ground: 1.25, roof: 0.74, shine: 2. };
    match id {
        _ if WEB_LOOK || !line.starts_with("K9") => None,
        // The lamps are but a pale haze on the slate there (19277, 25715).
        "935" => Some(HallHue { stone: PLANK_PAVING, ground: 1.1, shine: 1., ..granite }),
        _ => Some(granite),
    }
}
/// How clearly the platforms of two lines show the lamps, see
/// `mirror_lamp`. The slate of the airport railway is matt at Seoul Station, Gongdeok and Hongik Univ. (24980,
/// 26714, 25801, 29383, 36555) and shows only a few faint spots at
/// Digital Media City (24642), where even the weakest mirror drew bright bands.
/// On the granite of the Goldline the lamps are blurred too (519, 522, 523).
pub fn own_shine(line: &str, id: &str) -> Option<f64> {
    match (line, id) {
        _ if WEB_LOOK => None,
        ("Ke", "A01" | "A02" | "A03" | "A04") => Some(0.),
        ("Km", _) => Some(1.),
        _ => None,
    }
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
