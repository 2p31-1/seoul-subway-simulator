//! Gyeongchun Line from Cheonmasan to Chuncheon: parts found by comparing the
//! stations with their photographs. Numbers are photographs in the ledger.
//! Places and sizes that no photograph fixes are marked as estimates.
use super::canopies::{vendors, waiting_room};
use super::kcw_goyang::{Face, hang};
use super::metro_kit::extinguisher;
use super::platform_furniture::litter_basket;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::Batch;
use crate::scene::platform_finish::CANOPY_LAMP;
use crate::scene::props::korail_sites::text;

const BLUE: u32 = 0x1c50a6;
const GREEN: u32 = 0x2f9f98;
const LINE: &[&str] = &["경춘선"];

fn line_here(line: &str) -> bool {
    !WEB_LOOK && line.starts_with("Kf")
}
/// The stations from Cheonmasan on.
pub fn here(line: &str, code: &str) -> bool {
    line_here(line) && ("P129"..="P140").contains(&code)
}

/// Boards over one edge of a platform.
enum Way {
    /// Arrow, number in a frame and names in reading order. The second number is
    /// the one over the other edge of an island beside a refuge track.
    Boxed(&'static str, Option<&'static str>, &'static [&'static str]),
    /// Arrow, disc of the line and names from there outwards.
    Disc(&'static [&'static str]),
    /// Arrow, a number if any, disc and names in two rows. The part of the
    /// express trains, with their mark, is left out.
    Rows(&'static str, &'static [[&'static str; 2]]),
}
use Way::{Boxed, Disc, Rows};
fn way(code: &str, down: bool) -> Option<Way> {
    Some(match (code, down) {
        // 4608. The other after the board of the hall (18902).
        ("P129", false) => Disc(&["평내호평", "망우", "상봉", "청량리"]),
        ("P129", true) => Disc(&["마석", "가평", "춘천"]),
        // 4744. The other after the board of the hall (32669).
        ("P130", false) => Rows("", &[["천마산", "상봉"], ["퇴계원", "청량리"]]),
        ("P130", true) => Disc(&["대성리", "가평", "춘천"]),
        // 5324. The names of the other side are an estimate.
        ("P132", false) => Rows("", &[["대성리", "상봉"], ["사릉", "청량리"]]),
        ("P132", true) => Disc(&["상천", "가평", "춘천"]),
        // 510, where a column hides the last name. The other side is an estimate.
        ("P133", false) => Disc(&["청평", "상봉", "청량리"]),
        ("P133", true) => Disc(&["가평", "춘천"]),
        // 5322. The names of the other side are an estimate.
        ("P134", false) => Rows("3", &[["상천", "상봉"], ["평내호평", "청량리"]]),
        ("P134", true) => Rows("2", &[["굴봉산", "남춘천"], ["강촌", "춘천"]]),
        // After the boards of the hall: 6039, 31632.
        ("P135", false) => Boxed("2", None, &["가평", "상봉"]),
        ("P135", true) => Boxed("1", None, &["백양리", "춘천"]),
        // After the board of the hall (209). The other side is an estimate.
        ("P136", false) => Boxed("3", Some("4"), &["굴봉산", "청평", "상봉"]),
        ("P136", true) => Boxed("2", Some("1"), &["강촌", "춘천"]),
        // After the board of the hall (25453).
        ("P137", false) => Boxed("3", Some("4"), &["가평", "청량리"]),
        ("P137", true) => Boxed("2", Some("1"), &["남춘천", "춘천"]),
        // 2152, 7595. The other after the board of the hall (34919).
        ("P138", true) => Boxed("2", Some("1"), &["남춘천", "춘천"]),
        ("P138", false) => Boxed("3", Some("4"), &["강촌", "상봉"]),
        // 2015. The other after the board of the hall (34916).
        ("P139", false) => Boxed("3", Some("4"), &["김유정", "상봉"]),
        ("P139", true) => Boxed("2", Some("1"), &["춘천"]),
        // 4781. All trains start here, from both edges.
        ("P140", _) => Disc(&["가평", "평내호평", "상봉", "청량리"]),
        _ => return None,
    })
}
/// Width of a name and the gap to the next.
fn span(name: &str) -> f64 {
    100. * name.chars().count() as f64
}
const GAP: f64 = 80.;
fn run(names: &[&str]) -> f64 {
    names.iter().map(|name| span(name) + GAP).sum()
}
/// Shares after 636, 2015 and 7595.
fn boxed(face: &Face, number: &str, names: &[&str]) {
    face.ground(BLUE);
    face.arrow(44., false);
    face.boxed(number, 340.);
    let mut x = 480.;
    for i in 0..names.len() {
        // The names read from the left on both faces.
        let name = names[if face.left { i } else { names.len() - 1 - i }];
        let half = span(name) / 2.;
        face.name(name, x + half, 126., 100., 2. * half);
        x += 2. * half + GAP;
        if i + 1 < names.len() {
            face.p.begin_path();
            face.p.arc(face.at(x - GAP / 2.), 140., 9., 0., 2. * PI);
            face.p.fill();
        }
    }
}
/// Shares after 4608 and 4781.
fn disc(face: &Face, names: &[&str]) {
    face.ground(BLUE);
    face.arrow(60., false);
    face.disc(350., 160., 84., GREEN, LINE);
    let mut x = 490.;
    for name in names {
        let half = span(name) / 2.;
        face.name(name, x + half, 126., 94., 2. * half);
        x += 2. * half + GAP;
    }
}
/// Shares after 4744, 5322 and 5324.
fn rows(face: &Face, number: &str, columns: &[[&str; 2]]) {
    face.ground(BLUE);
    face.arrow(60., false);
    let from = if number.is_empty() { 350. } else { 520. };
    text(face.p, number, face.at(320.), 168., 130., 190., 600);
    face.disc(from, 160., 84., GREEN, LINE);
    for (i, names) in columns.iter().enumerate() {
        for (name, y) in names.iter().zip([76., 220.]) {
            face.name(name, from + 270. + 330. * i as f64, y, 78., 300.);
        }
    }
}
/// The boards of these stations in the common row of signs over a platform. False
/// elsewhere, and at Daeseong-ri, whose boards cannot be read (37267).
#[allow(clippy::too_many_arguments)]
pub fn way_boards(b: &Batch, code: &str, down: bool, center: f64, side: f64, room: f64, island: bool, d: f64, soffit: f64, y: f64) -> bool {
    if !here(&b.course.line.code, code) {
        return false;
    }
    let Some(way) = way(code, down) else { return false };
    let wide = match way {
        Boxed(_, _, names) => 480. + run(names),
        Disc(names) => 490. + run(names),
        Rows(number, columns) => (if number.is_empty() { 470. } else { 640. }) + 330. * columns.len() as f64,
    };
    let out = if island { js::max(1.3, js::min(2.1, room / 2. - 1.4)) } else { 0.55 };
    // Two boards share the width of an island.
    let w = js::min(wide * 0.0016, if island { 2. * out - 0.14 } else { js::max(1.8, room - 0.8) });
    let one = |k: f64, number: &str| {
        hang(b, &format!("Kf {code} {down} {number}"), d, center + k * out, k, [w, w * 320. / wide, wide], soffit, y, &|face| match way {
            Boxed(_, _, names) => boxed(face, number, names),
            Disc(names) => disc(face, names),
            Rows(_, columns) => rows(face, number, columns),
        });
    };
    match way {
        Boxed(near, far, _) => {
            one(-side, near);
            if let Some(far) = far.filter(|_| island) {
                one(side, far);
            }
        }
        Disc(_) => {
            one(-side, "");
            if code == "P140" && island {
                one(side, "");
            }
        }
        Rows(number, _) => one(-side, number),
    }
    true
}

/// Amber exit boards: Cheonmasan (25447, 32188, 32189), Daeseong-ri (26757, 27834,
/// 29622), Gangchon (31627) and Namchuncheon (2015, 26759, 31618). Those of Gapyeong
/// are lemon yellow (6013, 37227).
pub fn amber_exit(line: &str, code: &str) -> bool {
    line_here(line) && matches!(code, "P129" | "P131" | "P137" | "P139")
}
/// No platform of these stations has advertising stands: 636, 30095, 25447; 386,
/// 30430, 39904; 26757, 27834, 29622; 18913, 19294, 37255; 510, 37240, 37241; 511,
/// 26758, 54120; 34925, 37626; 20482, 20484, 37619; 6014, 20487, 37611; 387, 2152,
/// 2155, 37602; 2015, 26759, 37594; 19372, 26761, 30607, 40359.
pub fn no_ads(line: &str, code: &str) -> bool {
    here(line, code)
}
/// Round lamps on arms at the columns and no lines of tubes: Cheongpyeong (18913,
/// 19294, 37255), Baegyang-ri (3342, 20484, 33473), Namchuncheon (2015, 26759, 31618,
/// 33467) and Chuncheon (19372, 26761, 34073).
pub fn pendants(line: &str, code: &str) -> bool {
    line_here(line) && matches!(code, "P132" | "P136" | "P139" | "P140")
}
/// Plain heads on the glass waiting rooms: mint at Maseok (39904), blue at
/// Cheongpyeong (37255), Gapyeong (25267), Gangchon (37609), Namchuncheon (37594)
/// and Chuncheon (19372, 40359). The others are dark and ribbed (2155, 37241, 37619).
pub fn booth_head(line: &str, code: &str) -> Option<[u32; 2]> {
    let head = match code {
        _ if !line_here(line) => return None,
        "P130" => 0x86c4c4,
        "P132" => 0x24395c,
        "P134" | "P137" | "P139" | "P140" => 0x2a4a88,
        _ => return None,
    };
    Some([head; 2])
}

/// Lamps, clear litter baskets (Maseok 39904, Gimyujeong 2155, Chuncheon 40359) and
/// extinguishers (Baegyang-ri 20484, 33474, Namchuncheon 37594) at the columns. Their
/// pitch and the height of the lamps are estimates. `x` is the axis of column `i`.
pub fn post_things(b: &Batch, code: &str, d: f64, x: f64, f: f64, i: f64) {
    let line = &*b.course.line.code;
    if !here(line, code) {
        return;
    }
    if pendants(line, code) {
        let y = f + if code == "P136" { 4. } else { 3.4 };
        b.box_(Mat::STEEL, d, x, y + 0.07, 1.7, 0.045, 0.045, 0x8d9295);
        for o in [-0.95, 0.95] {
            b.pole(Mat::PAINT, d, x + o, y + 0.04, 0.23, 0.07, 0x565b5d);
            b.pole(CANOPY_LAMP, d, x + o, y - 0.002, 0.17, 0.014, 0xdce8f9);
        }
    }
    if matches!(code, "P130" | "P138" | "P140") && i % 5. == 3. {
        litter_basket(b, d + 0.7, x, f, true);
    }
    if matches!(code, "P136" | "P139") && i % 5. == 2. {
        extinguisher(b, d + 0.58, x, f);
    }
}
/// Cheonmasan: a glass waiting room with a dark ribbed head by the wall (38873), and
/// next to it a grey and a yellow machine, a cream one and a clear basket (38872).
/// The place along the platform is an estimate. True where the room takes the place of
/// the common parts of the bay.
pub fn bay(b: &Batch, code: &str, [i, bays]: [f64; 2], [d, mid, access]: [f64; 3], [x, w, fence]: [f64; 3], f: f64) -> bool {
    if code != "P129" || fence == 0. || !here(&b.course.line.code, code) {
        return false;
    }
    let dir = b.course.dir;
    // The same place on the ground from either direction.
    let i = if dir > 0. { i } else { bays - 2. - i };
    let away = |k: f64| js::abs(mid + (k - i) * 2. * (mid - d) * dir - access);
    let place = if away(5.) > 13. && away(6.) > 13. { 5. } else { 11. };
    if i == place {
        waiting_room(b, mid, x + fence * (w / 2. - 1.2), f, 0x2f5f95);
        return true;
    }
    if i == place + 1. {
        let wall = x + fence * (w / 2. - 0.5);
        vendors(b, mid, wall, f, -fence, &[0xb9bec1, 0xd8b23a, 0xe0dcae], false);
        litter_basket(b, mid + 2.2, wall, f, true);
    }
    false
}
