//! Seats and boarding signs on the Gyeongui–Jungang platforms from Yongsan to
//! Cheongnyangni, and seats at a few stations further east. Everything keeps the distance of the bay it stands in, so it
//! moves with the platform. Numbers are photographs in the ledger.
use super::platform::print;
use super::platform_korail::{self as kit, Kind, Layout, Seat};
use super::{Batch, Frame, Lod, js};
use crate::canvas::{Align, Baseline, Font, Pen, hex};
use crate::geom::Vector3;
use crate::material::{Mat, WEB_LOOK};
use crate::model::Range;
use crate::scene::korean_signs::station_font;

const WHITE: u32 = 0xffffff;
const BLUE: u32 = 0x17499a;
/// Disc of the Gyeongui–Jungang Line.
const TEAL: u32 = 0x4aa58d;
/// Proportions of the lit field, 5 : 1 as at Ichon (4561).
const FIELD: (f64, f64) = (1640., 320.);

/// One boarding side. Names run from the one beside the number outwards.
#[derive(Debug, PartialEq)]
struct Side {
    number: &'static str,
    express: &'static [&'static str],
    local: &'static [&'static str],
}
/// `down` is the side of the trains for Yongmun.
fn side(code: &str, down: bool) -> Option<Side> {
    let (number, express, local): (&str, &[&str], &[&str]) = match (code, down) {
        // 469.
        ("K110", true) => ("1", &["청량리", "가평", "춘천"], &["청량리", "양평", "용문"]),
        // No photograph shows the wording of this side.
        ("K110", false) => ("2", &[], &["공덕", "대곡", "문산"]),
        // The number and the arrow are in 560. Its names are out of focus.
        ("K111", true) => ("2", &[], &["왕십리", "덕소", "용문"]),
        // 4561.
        ("K111", false) => ("1", &[], &["용산", "대곡", "문산"]),
        // 655 and, from behind, 640.
        ("K114", true) => ("1", &["평내호평", "가평", "춘천"], &["응봉", "왕십리", "용문"]),
        // 4749, 30443.
        ("K114", false) => ("2", &["용산"], &["용산", "대곡", "문산"]),
        // 20180.
        ("K116", true) => ("1", &["청량리", "가평", "춘천"], &["회기", "덕소", "용문"]),
        ("K116", false) => ("2", &["옥수", "용산"], &["용산", "대곡", "문산"]),
        // 4787, 1053.
        ("K327", true) if !WEB_LOOK => ("1", &[], &["서울역", "용산", "용문"]),
        ("K327", false) if !WEB_LOOK => ("2", &[], &["운정", "금촌", "문산"]),
        // 4794.
        ("K328", true) if !WEB_LOOK => ("1", &[], &["서울역", "용산", "용문"]),
        // 4786 and 4784.
        ("K329" | "K331", true) if !WEB_LOOK => ("2", &[], &["서울역", "용산", "용문"]),
        _ => return None,
    };
    Some(Side { number, express, local })
}
pub(crate) fn english(name: &str) -> &'static str {
    match name {
        "가좌" => "Gajwa",
        "가평" => "Gapyeong",
        "강촌" => "Gangchon",
        "공덕" => "Gongdeok",
        "구리" => "Guri",
        "국수" => "Guksu",
        "갈매" => "Galmae",
        "금곡" => "Geumgok",
        "굴봉산" => "Gulbongsan",
        "금촌" => "Geumchon",
        "김유정" => "Gimyujeong",
        "남춘천" => "Namchuncheon",
        "김포공항" => "Gimpo Int'l Airport",
        "대곡" => "Daegok",
        "대성리" => "Daeseong-ri",
        "덕소" => "Deokso",
        "도농" => "Donong",
        "디지털미디어시티" => "Digital Media City",
        "마석" => "Maseok",
        "망우" => "Mangu",
        "별내" => "Byeollae",
        "사릉" => "Sareung",
        "문산" => "Munsan",
        "백양리" => "Baegyang-ri",
        "상봉" => "Sangbong",
        "상천" => "Sangcheon",
        "서울" => "Seoul",
        "서울역" => "Seoul Station",
        "소사" => "Sosa",
        "수색" => "Susaek",
        "신내" => "Sinnae",
        "신촌" => "Sinchon",
        "아신" => "Asin",
        "양원" => "Yangwon",
        "양평" => "Yangpyeong",
        "옥수" => "Oksu",
        "왕십리" => "Wangsimni",
        "용문" => "Yongmun",
        "용산" => "Yongsan",
        "운정" => "Unjeong",
        "원시" => "Wonsi",
        "응봉" => "Eungbong",
        "이촌" => "Ichon",
        "일산" => "Ilsan",
        "임진강" => "Imjingang",
        "중랑" => "Jungnang",
        "천마산" => "Cheonmasan",
        "청량리" => "Cheongnyangni",
        "청평" => "Cheongpyeong",
        "춘천" => "Chuncheon",
        "퇴계원" => "Toegyewon",
        "평내호평" => "Pyeongnaehopyeong",
        "행신" => "Haengsin",
        "화전" => "Hwajeon",
        "회기" => "Hoegi",
        _ => "",
    }
}

pub(crate) fn text(p: &Pen, value: &str, x: f64, y: f64, width: f64, size: f64, weight: u16) {
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(true, value), weight, size));
    p.fill_text(value, x, y, width);
}
/// The arrow and the number stand at the end nearest the track. The names
/// keep their order from there, so the two faces are not mirror images.
fn paint(p: &Pen, side: &Side, left: bool) {
    let (w, h) = FIELD;
    let at = |x: f64| if left { x } else { w - x };
    p.set_fill_style(hex(BLUE));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(hex(WHITE));
    let (tip, tail) = (at(48.), at(206.));
    let back = if left { 1. } else { -1. };
    p.begin_path();
    for (i, (x, y)) in [
        (tip, 160.),
        (tip + back * 74., 86.),
        (tip + back * 100., 86.),
        (tip + back * 40., 147.),
        (tail, 147.),
        (tail, 173.),
        (tip + back * 40., 173.),
        (tip + back * 100., 234.),
        (tip + back * 74., 234.),
    ]
    .into_iter()
    .enumerate()
    {
        if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
    }
    p.fill();
    let box_at = at(326.);
    p.begin_path();
    p.round_rect(box_at - 82., 78., 164., 164., 20.);
    p.fill();
    p.set_fill_style(hex(BLUE));
    p.begin_path();
    p.round_rect(box_at - 74., 86., 148., 148., 14.);
    p.fill();
    p.set_fill_style(hex(WHITE));
    text(p, side.number, box_at, 164., 130., 136., 600);
    // A single row, as at Ichon, has no service names in front of it.
    let single = side.express.is_empty();
    let columns = if single { [600., 950., 1300.] } else { [860., 1160., 1450.] };
    let rows = [(side.express, 84.), (side.local, 236.)];
    for (names, y) in rows {
        let (y, size) = if single { (160., 92.) } else { (y, 74.) };
        for (i, &name) in names.iter().enumerate() {
            text(p, name, at(columns[i]), y - 16., if single { 300. } else { 262. }, size, 600);
            text(p, english(name), at(columns[i]), y + size * 0.6, if single { 280. } else { 250. }, size * 0.42, 500);
            if i > 0 {
                p.begin_path();
                p.arc(at((columns[i - 1] + columns[i]) / 2.), y - 14., 6., 0., 2. * js::PI);
                p.fill();
            }
        }
    }
    if !single {
        // Service names in plain letters instead of the emblem of the operator.
        text(p, "ITX-청춘", at(596.), 80., 250., 64., 700);
        p.set_fill_style(hex(TEAL));
        p.begin_path();
        p.arc(at(596.), 230., 62., 0., 2. * js::PI);
        p.fill();
        p.set_fill_style(hex(WHITE));
        text(p, "경의", at(596.), 212., 104., 37., 700);
        text(p, "중앙선", at(596.), 250., 108., 37., 700);
    }
}
fn print_side(b: &Batch, code: &str, down: bool, left: bool) -> Option<Mat> {
    let side = side(code, down)?;
    let name = format!("props-rail-way-{code}-{}-{left}", side.number);
    Some(print(b, &name, FIELD.0, FIELD.1, 1.12, |p, _, _| paint(p, &side, left)))
}

/// Whether the arrow points left on the face seen while looking along the
/// course, and on the other one. `way` is the side of the track in x.
fn arrows(way: f64, layout: f64) -> [bool; 2] {
    let right = way * layout > 0.;
    [!right, right]
}
/// Prints for a board of the station's own: the face seen while looking along
/// the course, then the one seen looking back.
pub(crate) fn faces(b: &Batch, code: &str, down: bool, way: f64, d: f64) -> Option<[Mat; 2]> {
    let [front, back] = arrows(way, b.course.layout_sign(d)).map(|left| print_side(b, code, down, left));
    Some([front?, back?])
}

/// Two distances, both visible to the end of a long platform.
fn fitted(b: &Batch, center: Vector3, name: &'static str, build: impl Fn(&Batch, Lod)) {
    #[cfg(test)]
    if super::BARE.get() {
        return;
    }
    for (lod, near, far) in [(Lod::Near, 0., 25.), (Lod::Mid, 25., 260.)] {
        let detail = Batch::new(&b.course, &b.kit, name);
        build(&detail, lod);
        let mut model = detail.finish();
        for draw in &mut model.draws {
            draw.range = Some(Range { center, near, far, hysteresis: 0. });
        }
        b.append(model);
    }
}

/// What a listening test hears for these signs, with the way of the arrow.
#[cfg(test)]
pub(crate) const RAIL_DOWN: Mat = crate::material::mat("rail sign down");
#[cfg(test)]
pub(crate) const RAIL_UP: Mat = crate::material::mat("rail sign up");
/// Hang a boarding sign with its middle at `x` and its top at `top` from the
/// ceiling at `soffit`. Return false where this station has no such sign.
#[allow(clippy::too_many_arguments)]
pub(crate) fn direction(b: &Batch, code: &str, down: bool, way: f64, d: f64, x: f64, soffit: f64, top: f64) -> bool {
    if side(code, down).is_none() {
        return false;
    }
    #[cfg(test)]
    crate::scene::geometry::heard(if down { RAIL_DOWN } else { RAIL_UP }, [d, x, top, way, 0., 0.]);
    let p = b.coord(d, x, soffit);
    let yaw = b.frame(d).yaw;
    fitted(b, p, "Rail boarding signs", |b, lod| {
        let drop = (soffit - top).clamp(0.08, 3.);
        let Some(Layout { front, back, .. }) = kit::hang_at(b, p, yaw, lod, Kind::Direction, drop) else { return };
        let Some(prints) = faces(b, code, down, way, d) else { return };
        for (face, key) in [front, back].into_iter().zip(prints) {
            let Some(face) = face else { continue };
            Frame::new(b, face.center, face.yaw).panel(key, 0., 0., 0., face.width, face.height, WHITE);
        }
    });
    true
}
/// The common row of signs over a platform. An island between the two tracks
/// has one for each side.
#[allow(clippy::too_many_arguments)]
pub(crate) fn overhead(b: &Batch, code: &str, down: bool, center: f64, side: f64, room: f64, island: bool, d: f64, soffit: f64, y: f64) -> bool {
    // Wangsimni hangs its own between its piers.
    if code == "K116" {
        return true;
    }
    if crate::scene::stations::kf_chuncheon::way_boards(b, code, down, center, side, room, island, d, soffit, y) {
        return true;
    }
    if crate::scene::stations::kf_survey::way_boards(b, code, down, center, side, room, island, d, soffit, y) {
        return true;
    }
    if crate::scene::stations::kce_east::way_boards(b, code, down, center, side, room, island, d, soffit, y) {
        return true;
    }
    if crate::scene::stations::kcw_goyang::way_boards(b, code, down, center, side, room, island, d, soffit, y) {
        return true;
    }
    let top = y + 0.22;
    // Both edges of an island beside a refuge track serve one direction.
    // The other side of the island of Yongsan belongs to Line 1.
    if !island || room < 6.6 || matches!(code, "K110" | "K329" | "K331") {
        return direction(b, code, down, -side, d, center - side * 0.55, soffit, top);
    }
    let out = js::min(1.9, room / 2. - 2.1);
    direction(b, code, down, -side, d, center - side * out, soffit, top) && direction(b, code, !down, side, d, center + side * out, soffit, top)
}

fn seat(line: &str, code: &str) -> Option<Seat> {
    match (line, code) {
        // Thick boards with a rail either side of the middle: Ichon (4220),
        // Seobinggo (35341, 652), Hannam (35340) and Eungbong (35339, 19673).
        ("Kc", "K111" | "K112" | "K113" | "K115") => Some(Seat::Divided),
        // Thin boards on pale legs (640).
        ("Kc", "K114") => Some(Seat::Plain),
        // About 0.75 m deep, with people on both sides (20180, 27995).
        ("Kc", "K116") => Some(Seat::Split),
        // One board over two metal plates (35377, 35378).
        ("Kc", "K117") => Some(Seat::Plain),
        // Patterned boards on two steel legs, without rails (34963). The slots
        // cut into the top are left out.
        ("Kc", "K122") => Some(Seat::Plain),
        // Gyeongchun Line, two rails on thick boards: Sinnae (26755), Byeollae
        // (3646, 6011), Toegyewon (90), Sareung (34857), Geumgok (34875) and
        // Pyeongnae-Hopyeong (40332), then Maseok (35336), Daeseong-ri (34874),
        // Cheongpyeong (34873), Sangcheon (34871) and Gulbongsan (34925).
        ("Kf" | "KfG", "P122" | "P124" | "P125" | "P126" | "P127" | "P128" | "P130" | "P131" | "P132" | "P133" | "P135") => Some(Seat::Divided),
        // The same without rails: Gapyeong (34870), Baegyang-ri (34924),
        // Gangchon (34923), Gimyujeong (34920), Namchuncheon (34918) and
        // Chuncheon (30607, 35432).
        ("Kf" | "KfG", "P134" | "P136" | "P137" | "P138" | "P139" | "P140") => Some(Seat::Plain),
        _ => None,
    }
}
/// A bench along the platform at `x`.
pub(crate) fn bench(b: &Batch, code: &str, d: f64, x: f64, f: f64) {
    let Some(seat) = seat(&b.course.line.code, code) else { return };
    let p = b.coord(d, x, f);
    let yaw = b.frame(d).yaw + js::PI / 2.;
    fitted(b, p, "Rail benches", |b, lod| {
        kit::model(b, p, yaw, 1, lod, Kind::Bench(seat));
    });
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.3, 3., 0., WHITE, -js::PI / 2.);
}
/// Take the place of the common bench. Wangsimni sets its own between its
/// piers, which do not share the pitch of the common bays.
pub(crate) fn seated(b: &Batch, code: &str, d: f64, x: f64, f: f64) -> bool {
    if seat(&b.course.line.code, code).is_none() {
        return false;
    }
    if code != "K116" {
        bench(b, code, d, x, f);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODES: [&str; 4] = ["K110", "K111", "K114", "K116"];

    /// The numbers on the signs are those the timetable and the maps use.
    #[test]
    fn numbers_agree_with_the_platforms() {
        let numbers: std::collections::HashMap<String, [Option<u32>; 2]> =
            serde_json::from_str(include_str!("../../data/platform-numbers.json")).unwrap();
        for code in CODES {
            let [down, up] = [true, false].map(|down| side(code, down).unwrap());
            assert_ne!(down.number, up.number, "{code}");
            if let Some(pair) = numbers.get(&format!("Kc {code}")) {
                for (side, number) in [down, up].iter().zip(pair) {
                    assert_eq!(number.map(|n| n.to_string()).as_deref(), Some(side.number), "{code}");
                }
            }
        }
    }
    #[test]
    fn every_name_is_translated_and_fits_three_columns() {
        for code in CODES {
            for down in [true, false] {
                let side = side(code, down).unwrap();
                assert!(side.local.len() == 3 && side.express.len() <= 3);
                for name in side.express.iter().chain(side.local) {
                    assert!(!english(name).is_empty(), "{name}");
                }
            }
        }
    }
    /// Both faces point to the same track, and a mirrored layout turns both.
    #[test]
    fn arrows_point_to_the_track_from_both_sides() {
        assert_eq!(arrows(1., 1.), [false, true]);
        for way in [-1., 1.] {
            for layout in [-1., 1.] {
                let [front, back] = arrows(way, layout);
                assert_ne!(front, back);
                assert_eq!(arrows(-way, layout), [back, front]);
                assert_eq!(arrows(way, -layout), [back, front]);
            }
        }
    }
    #[test]
    fn unknown_stations_keep_the_common_parts() {
        assert!(side("K117", true).is_none() && side("K112", false).is_none());
        assert!(seat("Kc", "K110").is_none() && seat("Kf", "K117").is_none());
    }
}
