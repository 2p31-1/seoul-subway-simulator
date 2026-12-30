//! Housings of the arrival boards over the platforms, by line and station.
//!
//! Lamp boards were measured from the foot of a column beside them, with the
//! eye 1.55 m above the floor. Boards with panels are scaled by 46-inch panels,
//! 1.02 m wide, which is an assumption. It puts the undersides of 994, 1002,
//! 349, 344, 561 and 665 at 2.07–2.33 m for the same eye, and 42-inch panels
//! would make everything 9 % smaller. Numbers are photographs in the ledger.
use super::geometry::Batch;
use super::korean_signs::{address, is_korail};
use super::way::gap_at;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use std::f64::consts::PI;

const WHITE: u32 = 0xffffff;
/// Height over width of the texture, 1280 × 360.
const SHEET: f64 = 360. / 1280.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Lamps in three colours across the whole face.
    Lamps,
    /// One 16:9 panel.
    Single,
    /// Two 16:9 panels side by side.
    Twin,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardSize {
    pub kind: Kind,
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    /// Width of the lit face. Its height keeps the drawing in proportion.
    pub face: f64,
    /// Underside above the platform.
    pub low: f64,
    pub color: u32,
}

/// Korail, open air. Measured 1.23–1.36 × 0.46–0.48 m, underside 2.2–2.35 m:
/// 281 Anyang, 788 Kwangwoon Univ. 216 Darwol and 511 Gapyeong agree for an
/// underside of 2.35–2.6 m. Of the same shape are 31762, 31785 and 32683 on the
/// Gyeongui–Jungang Line. The depth is estimated from the ends in 281 and 31378.
const KORAIL_LAMPS: BoardSize =
    BoardSize { kind: Kind::Lamps, width: 1.34, height: 0.47, depth: 0.3, face: 1.16, low: 2.35, color: 0x2b2f32 };
/// Korail, under ground. 1.08–1.22 × 0.7–0.75 m, underside 2.07–2.32 m: 561
/// Taepyeong, 665 Imae, 947 Ori. Also 31208 Hongik Univ., 32837 Sogang Univ.,
/// 31068 Samsong and 32103 Indeogwon. The depth is estimated.
const KORAIL_PANEL: BoardSize =
    BoardSize { kind: Kind::Single, width: 1.15, height: 0.72, depth: 0.3, face: 1.02, low: 2.25, color: 0x1d2022 };
/// Later extensions of Seoul Metro and Incheon Transit. 1.1–1.25 × 0.63–0.72 m:
/// 302 Seongnam, 303 Jangja Lake Park. The depth is estimated.
const METRO_PANEL: BoardSize =
    BoardSize { kind: Kind::Single, width: 1.13, height: 0.67, depth: 0.14, face: 1.02, low: 2.3, color: 0x131719 };
/// Lines 1–4. 2.1–2.3 × 0.62–0.69 m, underside 2.25–2.35 m: both boards of 349
/// Sadang. Of the same shape are 31199, 31999 and 31215.
const METRO_TWIN: BoardSize =
    BoardSize { kind: Kind::Twin, width: 2.2, height: 0.69, depth: 0.2, face: 2.06, low: 2.3, color: 0x131719 };
/// Lines 5–8. 2.13–2.15 × 0.66–0.69 m: 344 Onsu, 813 Yeongdeungpo Market.
const SMRT_TWIN: BoardSize =
    BoardSize { kind: Kind::Twin, width: 2.14, height: 0.67, depth: 0.15, face: 2.06, low: 2.25, color: 0x131719 };
/// Line 9. 2.1–2.55 × 0.7–0.8 m: 729 Sinbanghwa, by the reflection of the board
/// in the platform doors, and 48 Sapyeong for the shape.
const NINE: BoardSize =
    BoardSize { kind: Kind::Twin, width: 2.36, height: 0.75, depth: 0.2, face: 2.24, low: 2.2, color: 0x1d2022 };
/// Shinbundang Line. 2.07–2.09 × 0.68 m, underside 2.25–2.32 m: 994 and 1002.
const SHINBUNDANG: BoardSize =
    BoardSize { kind: Kind::Twin, width: 2.08, height: 0.68, depth: 0.15, face: 2.04, low: 2.3, color: 0x131719 };
/// Airport Railroad and Incheon Line 1. Only the shape, 2.9–3.1 to 1, is in the
/// photographs (31206, 31367, 32422; 31987, 2174, 31461). The width assumes
/// 46-inch panels.
const REGIONAL_TWIN: BoardSize =
    BoardSize { kind: Kind::Twin, width: 2.12, height: 0.69, depth: 0.18, face: 2.04, low: 2.3, color: 0x131719 };
/// Tokyo, London and other lines keep a common board.
const COMMON: BoardSize =
    BoardSize { kind: Kind::Twin, width: 2.46, height: 0.657, depth: 0.17, face: 2.1, low: 2.24, color: 0x131719 };

/// Stations with one panel instead of the pair of the rest of their line:
/// Hanam Pungsan (8TEJ7PzVwC8), Sinnae (32851), Jinjeop and Onam (31454, 32448)
/// with Byeollae-byeolgaram, Kkachiul to Seongnam (31083, 31087, 31479, 31911,
/// 31915), and Byeollae to Amsa History Park with Namwirye (303, 31800).
fn one_panel(line: &str, station: &str) -> bool {
    let at = address(station);
    match line.get(..2) {
        Some("K4") => (405. ..=408.).contains(&at),
        Some("K5") => at == 556.,
        Some("K6") => at == 648.,
        Some("K7") => at >= 751.,
        Some("K8") => (804. ..=809.).contains(&at) || at == 821.,
        _ => false,
    }
}
/// Lamps under a closed ceiling: Bojeong (32281), Singal (32273) and
/// Cheongnyangni (32778).
fn old_lamps(line: &str, station: &str) -> bool {
    line.starts_with("Kd") && matches!(station, "K234" | "K236") || station == "K117"
}
/// The Seohae Line has the boards of Korail in the open (31378, 31387).
pub fn korail_board(line: &str, korail: bool, outside: bool) -> bool {
    korail || (line.starts_with("Ki") && outside)
}
pub fn board_size(line: &str, station: &str, korail: bool, outside: bool) -> BoardSize {
    if korail_board(line, korail, outside) {
        return if outside || old_lamps(line, station) { KORAIL_LAMPS } else { KORAIL_PANEL };
    }
    if one_panel(line, station) {
        return METRO_PANEL;
    }
    // South of the Han the GTX has one panel (2035, 7362; 6894; 126, 6299), Suseo est.
    if !WEB_LOOK && line.starts_with("Ko") && station > "X107" {
        return METRO_PANEL;
    }
    match line.get(..2) {
        Some("K1" | "K2" | "K3" | "K4") => METRO_TWIN,
        Some("K5" | "K6" | "K7" | "K8") => SMRT_TWIN,
        Some("K9") => NINE,
        Some("Kg") => SHINBUNDANG,
        _ if line.starts_with('K') => REGIONAL_TWIN,
        _ => COMMON,
    }
}
pub fn board_at(c: &Course, st: &Platform) -> BoardSize {
    let code = &st.stop.code;
    board_size(&c.line.code, code, is_korail(&c.line, code, st.outside), st.outside)
}
/// Width of a face `wide` metres across on a twin set, at this station.
pub fn face_width(c: &Course, st: &Platform, wide: f64) -> f64 {
    if board_at(c, st).kind == Kind::Single { wide / 2. } else { wide }
}

impl BoardSize {
    pub fn face_height(&self) -> f64 {
        self.face * SHEET * if self.kind == Kind::Single { 2. } else { 1. }
    }
}
/// Every board hung so far: station, distance from its middle, and place across.
#[cfg(test)]
pub static HUNG: std::sync::Mutex<Vec<(String, f64, f64)>> = std::sync::Mutex::new(Vec::new());
/// The board across the platform at `d`, hung from `roof` over the floor `f`.
/// `lift` holds the faces clear of the housing far from the origin.
#[allow(clippy::too_many_arguments)]
pub fn hang_board(b: &Batch, st: &Platform, led: Mat, d: f64, x: f64, f: f64, roof: f64, lift: f64) {
    let (top, spread) = board(b, st, led, d, x, f, roof, lift);
    for o in [-spread, spread] {
        b.box_(Mat::STEEL, d, x + o, (roof + top) / 2., 0.038, roof - top, 0.038, 0x5c6165);
    }
}
/// The same on an arm that reaches out from the column at `post` (31866, 31868).
#[allow(clippy::too_many_arguments)]
pub fn hold_board(b: &Batch, st: &Platform, led: Mat, d: f64, x: f64, f: f64, roof: f64, lift: f64, post: f64) {
    const RISE: f64 = 0.16;
    const BEAM: f64 = 0.11;
    let (top, spread) = board(b, st, led, d, x, f, roof - RISE - BEAM, lift);
    for o in [-spread, spread] {
        b.box_(Mat::STEEL, d, x + o, top + RISE / 2., 0.07, RISE, 0.07, 0x6f777f);
    }
    let end = x + js::sign(x - post) * board_at(&b.course, st).width / 2.;
    b.box_(Mat::STEEL, d, (post + end) / 2., top + RISE + BEAM / 2., js::abs(end - post), BEAM, 0.09, 0x6f777f);
}
/// Housing and faces. Returns its top and the hangers' distance from its middle.
#[allow(clippy::too_many_arguments)]
fn board(b: &Batch, st: &Platform, led: Mat, d: f64, x: f64, f: f64, roof: f64, lift: f64) -> (f64, f64) {
    #[cfg(test)]
    HUNG.lock().unwrap().push((st.stop.code.clone(), d - st.d, x));
    let lift = if WEB_LOOK { lift } else { js::max(lift, b.grid_gap(d)) };
    let size = board_at(&b.course, st);
    let BoardSize { kind, width, height, depth, face, low, color } = size;
    let y = js::min(f + low, roof - height - 0.1) + height / 2.;
    b.box_(Mat::RUBBER, d, x, y, width, height, depth, color);
    for yaw in [0., PI] {
        let (tall, out) = (size.face_height(), depth / 2. + 0.007 + lift);
        if !WEB_LOOK && kind == Kind::Twin && b.course.line.code.starts_with("Ko") {
            // The half with the trains is on the side of the doors: on the right where they
            // are on the right (121, 416), else on the left (24386).
            let gap = gap_at(&b.course, st.d);
            let track = if js::abs(x) > js::abs(x - gap) { gap } else { 0. };
            let (o, right) = if yaw == 0. { (-1., b.layout_sign(d)) } else { (1., -b.layout_sign(d)) };
            let doors_right = (track - x) * right > 0.;
            for half in [0., 1.] {
                // `half` counts from the left of the reader, the picture has the trains first.
                let from = if doors_right { 0.5 - half * 0.5 } else { half * 0.5 };
                let p = |u: f64, v: f64| (b.coord(d + o * out, x + right * ((half + u) / 2. - 0.5) * face, y + (v - 0.5) * tall), [from + u / 2., v]);
                b.quad_uv(led, [p(0., 0.), p(1., 0.), p(1., 1.), p(0., 1.)], WHITE);
            }
        } else {
            b.plate(led, d, x, y, face, tall, yaw, out, WHITE);
        }
    }
    // 0.49–0.58 of the width apart on the lamp boards of 281, 511, 216 and 788.
    let apart = if kind == Kind::Lamps { 0.265 } else { 0.3 };
    (y + height / 2., apart * width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_match_their_operator() {
        let kind = |line, station, korail, outside| board_size(line, station, korail, outside).kind;
        assert_eq!(kind("Kc", "K124", true, true), Kind::Lamps);
        assert_eq!(kind("Kc", "K314", true, false), Kind::Single);
        assert_eq!(kind("Kd", "K236", true, false), Kind::Lamps);
        assert_eq!(kind("K1", "130", false, false), Kind::Twin);
        assert_eq!(kind("K7", "750", false, false), Kind::Twin);
        assert_eq!(kind("K7", "761", false, false), Kind::Single);
        assert_eq!(kind("K8", "810", false, false), Kind::Twin);
        assert_eq!(kind("Ki", "S12", false, true), Kind::Lamps);
    }

    #[test]
    fn every_face_fits_its_housing() {
        for size in [
            KORAIL_LAMPS, KORAIL_PANEL, METRO_PANEL, METRO_TWIN, SMRT_TWIN, NINE, SHINBUNDANG, REGIONAL_TWIN, COMMON,
        ] {
            assert!(size.face < size.width, "{size:?}");
            assert!(size.face_height() < size.height, "{size:?}");
        }
    }
}
