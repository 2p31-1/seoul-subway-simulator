//! The hue of the platform floors of the lines west of the Han.
use crate::geom::color;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, ProfilePoint, Sweep};
use crate::scene::platform_finish::{GLOSS_PAVING, GRAIN_PAVING, MATT_PAVING, PLANK_PAVING, SOFT_PAVING, floor_finish};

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
/// The stone of the other halls and how clearly it shows the lamps, see
/// `mirror_lamp`. `tiled` where fired tiles are laid.
///
/// Lines 3 to 6 were judged hall by hall on photographs. Most have worn stone in
/// which the tubes are pale smears and the columns do not show (30074, 29412,
/// 30272, 23435, 26811, 31099). Tiles and rough slabs only turn paler far
/// off (29808, 30416, 30383, 32474, 42791). Few throw back the lamps as
/// spots: Wonheung (24956), Garak Market (24606), Police Hospital (32076), Ogeum
/// (32609), Onam (32446), Singiloncheon (42781), Gimpo Airport (29516) and Godeok
/// (26064). So it is on Line 2, but for Sangwangsimni (25345), Wangsimni (24929,
/// 30487) and the branch to Sinseol-dong (26921, 23387, 27398), and on Lines 7 and 8
/// (30372, 27855, 24693, 26825), whose new stations towards Byeollae are dull (18670,
/// 18674, 18686). That the city part of Line 1 has worn stone too is an estimate.
/// The airport railway has dull slate in town (24154, 24863).
pub fn hall_stone(line: &str, id: &str, tiled: bool) -> (Mat, f64) {
    const CRISP: [&str; 13] = ["207", "208", "211-1", "211-2", "211-3", "317", "350", "351", "352", "406", "454", "512", "552"];
    const DULL: [&str; 43] = [
        "201", "202", "215", "239", "804", "805", "808", "318", "319", "324", "325", "326", "327", "328", "329", "330", "332", "336", "338", "340", "341", "342", "344", "345", "410", "413", "414", "416", "417", "424",
        "427", "429", "430", "446", "447", "448", "450", "513", "521", "523", "540", "639", "646",
    ];
    let digit = line.as_bytes().get(1).copied().unwrap_or(b'0');
    let city = match digit {
        b'2'..=b'8' => true,
        b'1' => id.parse::<u32>().is_ok_and(|n| (124..=133).contains(&n)),
        _ => false,
    };
    if WEB_LOOK {
        return (GLOSS_PAVING, if matches!(digit, b'1'..=b'8') && floor_finish(line, id, false) != GLOSS_PAVING { 1. } else { 3. });
    }
    if tiled || city && DULL.contains(&id) || matches!((line, id), ("Ke", "A01" | "A02" | "A03" | "A04")) {
        (MATT_PAVING, 0.)
    } else if city && !CRISP.contains(&id) && floor_finish(line, id, false) != GLOSS_PAVING {
        (SOFT_PAVING, 1.)
    } else if digit == b'1' && floor_finish(line, id, false) != GLOSS_PAVING {
        (GLOSS_PAVING, 1.)
    } else {
        (GLOSS_PAVING, 3.)
    }
}
/// Colour of the ribbed slabs where the way through a hall is of stone and not
/// yellow: white in most (29830, 27884, 29412, 30074, 30376, 30393, 30400, 30409,
/// 30413, 31425, 32117, 42177), grey (29817, 23433) or pink (30398, 29823).
/// On Lines 2, 7 and 8 see 29695, 25638, 27855, 30372, 25403 and 24693. The
/// studs at the stairs and the exits are yellow there too (30376).
pub fn stone_way(line: &str, id: &str) -> Option<u32> {
    if WEB_LOOK || !matches!(line.as_bytes().get(1), Some(b'2'..=b'8')) {
        return None;
    }
    match id {
        "514" | "517" | "518" | "520" | "522" | "526" | "527" | "528" | "533" | "545" | "547" | "549" | "550" | "551" | "552" | "553" | "P550" | "P555" | "202" | "209" | "726" => Some(0xffffff),
        "328" | "435" | "436" => Some(0xf2efe8),
        "511" | "524" | "525" | "532" | "329" | "714" | "715" | "721" => Some(0xcfc8c2),
        "530" | "546" | "543" | "810" => Some(0xe4d3c0),
        "523" | "P549" | "P554" | "450" | "722" | "723" => Some(0xe3c8bb),
        _ => None,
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
