//! Which station typeface a sign uses. Shared verbatim with build.rs so the
//! build-time station-name artwork follows the same selection as the scenery.

/// The two signage faces that are baked into whole station-name artwork.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Style {
    Seoul,
    Korail,
}

impl Style {
    #[allow(dead_code)]
    pub const ALL: [Self; 2] = [Self::Seoul, Self::Korail];

    /// Local font files tried in order; the first that parses wins.
    pub fn files(self) -> &'static [&'static str] {
        match self {
            Self::Seoul => &["SeoulNamsanB.ttf", "SeoulNamsanM.ttf"],
            Self::Korail => &["Korail B.ttf", "Korail M.ttf", "KORAIL.ttf"],
        }
    }
}

/// Korail surface Line 1 and the Korail-operated lines (Gyeongui-Jungang,
/// Suin-Bundang, Gyeongchun, Seohae, Gyeonggang).
pub fn korail_sign(code: &str, tunnel: bool) -> bool {
    (code.starts_with("K1") && !tunnel)
        || matches!(
            code.as_bytes().get(1),
            Some(b'c' | b'd' | b'f' | b'h' | b'i')
        )
}

/// None: neither face; the sign uses the ordinary bold UI face.
pub fn station_style(code: &str, tunnel: bool) -> Option<Style> {
    if korail_sign(code, tunnel) {
        Some(Style::Korail)
    } else if matches!(code.as_bytes().get(1), Some(b'1'..=b'8')) {
        Some(Style::Seoul)
    } else {
        None
    }
}

/// Line 1 stops that carry the blue Korail plates of korail_signs.rs.
/// Underground Gwangmyeong is Korail. Only the surface Seoul Station
/// platforms would be Korail at 133 (same distinction as koreanSigns.ts).
pub fn korail_plates(line: &str, code: &str, tunnel: bool) -> bool {
    matches!(line, "K1" | "K1S" | "K1D" | "K1G")
        && !matches!(code.parse::<u16>(), Ok(124..=132))
        && !(code == "133" && tunnel)
}

/// The stop lists a Korail plate at `code` reads its neighbours from
/// (korail_signs::board: Guro's faces belong to three services).
#[allow(dead_code)]
pub fn plate_paths<'a>(line: &'a str, code: &str) -> Vec<&'a str> {
    if code == "141" {
        vec!["K1S", "K1", "K1G", line]
    } else {
        vec![line]
    }
}

/// Glyph sizes (px) of the Korail plate's main and neighbour names.
pub const PLATE_MAIN: f32 = 25.;
pub const PLATE_SMALL: f32 = 17.;
/// Glyph size of the generic nameplates and station signs.
#[allow(dead_code)]
pub const NAMEPLATE: f32 = 24.;
/// Glyph size of the scene-specific `inscription` lettering.
pub const INSCRIPTION: f32 = 23.;
