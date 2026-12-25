//! Gyeongui–Jungang Line from Hoegi to Yangjeong: parts found by comparing the
//! stations with their photographs. Numbers are photographs in the ledger. Places
//! and sizes that no photograph fixes are marked as estimates.
use super::canopies::vendors;
use super::kcw_goyang::{Face, hang};
use super::platform_furniture::{Shop, litter_basket, platform_shop};
use crate::canvas::hex;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::Batch;
use crate::scene::props::korail_sites::text;

const WHITE: u32 = 0xffffff;
const BLUE: u32 = 0x1a5cb4;
const GREEN: u32 = 0x35a374;
/// The Gyeongui–Jungang and Gyeongchun lines on their green discs.
const JUNGANG: &[&str] = &["경의", "중앙선"];
const CHUNCHEON: &[&str] = &["경춘선"];

/// The Gyeongchun Line calls at the same platforms at Hoegi and Jungnang.
pub fn here(line: &str, code: &str) -> bool {
    !WEB_LOOK && (line == "Kc" || line.starts_with("Kf") && matches!(code, "K118" | "K119"))
}
/// Number and names of the boards over one edge of a platform of the
/// Gyeongui–Jungang Line, from the name beside the number.
pub fn way(code: &str, down: bool) -> Option<(&'static str, &'static [&'static str])> {
    const SEOUL: &[&str] = &["회기", "용산", "문산"];
    const YONGMUN: &[&str] = &["덕소", "국수", "용문"];
    Some(match (code, down) {
        // 4240.
        ("K120", true) => ("2", &["망우", "양평", "용문"]),
        // 4239, 4365, 20182, 31004.
        ("K120", false) => ("1", SEOUL),
        // 4485.
        ("K121", false) => ("1", SEOUL),
        // 4521. Those for Yongmun are worded after the board at the gates (31726).
        ("K124", false) => ("3", SEOUL),
        ("K124", true) => ("2", YONGMUN),
        // After the boards of the hall: 31730, and 6047, 31723, 37829.
        ("K122" | "K125", true) => ("1", YONGMUN),
        ("K122" | "K125", false) => ("2", SEOUL),
        _ => return super::kce_far::way(code, down),
    })
}
/// Number of the other edge of the islands of Donong, whose refuge tracks run the
/// same way (4521, 31726).
pub fn far(line: &str, code: &str, number: &str) -> Option<&'static str> {
    match (code, number) {
        ("K124", "3") if here(line, code) => Some("4"),
        ("K124", "2") if here(line, code) => Some("1"),
        _ => super::kce_far::far(line, code, number),
    }
}
/// Amber exit boards: Hoegi (3172), Jungnang (2272, 26725, 30434), Sangbong
/// (4239, 4240), Mangu (19369, 26728) and Donong (29762, 37841).
pub fn amber_exit(line: &str, code: &str) -> bool {
    here(line, code) && matches!(code, "K118" | "K119" | "K120" | "K121" | "K124") || super::kce_far::amber_exit(line, code)
}
/// No part for a transfer on the exit boards of Jungnang (2272, 26725, 30434).
pub fn plain_exit(line: &str, code: &str) -> bool {
    here(line, code) && code == "K119"
}
/// Platforms without advertising stands: Hoegi (3172, 20181), Jungnang (361,
/// 2272, 26725), Sangbong (4239, 4240, 20182, 29256), Mangu (6001, 19369, 25434,
/// 26728), Guri (86, 29294, 46948, 46950), Donong (462, 25606, 37841, 37842) and
/// Yangjeong (33520, 33521, 37831, 37832).
pub fn no_ads(line: &str, code: &str) -> bool {
    here(line, code) && matches!(code, "K118" | "K119" | "K120" | "K121" | "K123" | "K124" | "K125") || super::kce_far::no_ads(line, code)
}
/// Columns without an upright name strip: Sangbong (4239, 4240, 4365, 20182) and
/// Mangu (19369, 25434, 26728).
pub fn bare_posts(line: &str, code: &str) -> bool {
    here(line, code) && matches!(code, "K120" | "K121") || super::kce_far::bare_posts(line, code)
}
/// Yangjeong: the benches stand along the wall (34961, 37831, 37832).
pub fn wall_bench(line: &str, code: &str) -> bool {
    here(line, code) && code == "K125" || super::kce_end::wall_bench(line, code)
}

/// Names one above the other at a distance from the end at the track.
type Pair = (f64, &'static [&'static str]);
/// The discs of both lines, each with the names of its trains.
struct Both {
    wide: f64,
    arrow: f64,
    jungang: (f64, &'static [Pair]),
    chuncheon: (f64, &'static [Pair]),
}
/// Hoegi towards Yongmun: 5209, 6081. The other board has the same discs (3172),
/// its names are an estimate. Jungnang: 361 and 30435, where the upper name of the
/// second pair is read by its last letter and the boards of the hall (23901).
fn both(code: &str, down: bool) -> Option<Both> {
    let (jungang, chuncheon): (&[Pair], &[Pair]) = match (code, down) {
        ("K118", true) => (&[(527., &["덕소", "용문"])], &[(878., &["가평", "춘천"])]),
        ("K118", false) => (&[(527., &["용산", "문산"])], &[(878., &["청량리"])]),
        ("K119", true) => {
            (&[(896., &["상봉", "국수"]), (1153., &["덕소", "용문"])], &[(1830., &["상봉", "가평"]), (2090., &["퇴계원", "춘천"])])
        }
        ("K119", false) => (&[(896., &["회기", "용산"]), (1153., &["왕십리", "문산"])], &[(1830., &["회기", "청량리"])]),
        _ => return None,
    };
    let [wide, arrow, near, far] = if code == "K118" { [1350., 120., 378., 716.] } else { [2460., 256., 689., 1599.] };
    Some(Both { wide, arrow, jungang: (near, jungang), chuncheon: (far, chuncheon) })
}
fn paint_both(face: &Face, board: &Both) {
    face.ground(BLUE);
    face.arrow(board.arrow, false);
    for ((x, pairs), words) in [(board.jungang, JUNGANG), (board.chuncheon, CHUNCHEON)] {
        face.disc(x, 160., 80., GREEN, words);
        for &(x, names) in pairs {
            for (i, name) in names.iter().enumerate() {
                let y = if names.len() > 1 { 78. + 142. * i as f64 } else { 146. };
                face.name(name, x, y, 78., 196.);
            }
        }
    }
}
/// Guri: number, disc and names on blue, then the way to Line 8 on charcoal, with
/// an arrow up the platform (86, 46950). The names towards Yongmun cannot be read
/// and are an estimate.
fn paint_guri(face: &Face, down: bool) {
    let p = face.p;
    face.ground(0x2b2c33);
    let (u, v) = (face.at(0.), face.at(696.));
    p.set_fill_style(hex(0x25356f));
    p.fill_rect(js::min(u, v), 0., 696., 320.);
    p.set_fill_style(hex(WHITE));
    text(p, if down { "1" } else { "2" }, face.at(100.), 166., 150., 210., 600);
    face.disc(266., 160., 80., 0x4fb3b8, JUNGANG);
    for (name, x) in (if down { ["용문", "도농"] } else { ["문산", "양원"] }).into_iter().zip([436., 606.]) {
        face.name(name, x, 130., 82., 160.);
    }
    text(p, "갈아타는 곳", face.at(1030.), 122., 560., 116., 600);
    text(p, "Transfer  换乘  のりかえ", face.at(1030.), 222., 560., 50., 500);
    // The disc of `Face` is made for small words.
    let x = face.at(1476.);
    p.set_fill_style(hex(0xd8407f));
    p.begin_path();
    p.arc(x, 160., 84., 0., 2. * js::PI);
    p.fill();
    p.set_fill_style(hex(WHITE));
    text(p, "8", x, 166., 110., 124., 600);
    let x = face.at(1726.);
    p.set_stroke_style(hex(WHITE));
    p.set_line_width(24.);
    p.begin_path();
    p.move_to(x - 70., 150.);
    p.line_to(x, 80.);
    p.line_to(x + 70., 150.);
    p.move_to(x, 84.);
    p.line_to(x, 244.);
    p.stroke();
}
/// The boards of these three stations in the common row of signs over a platform.
/// The island of Hoegi has one for each edge. False elsewhere.
#[allow(clippy::too_many_arguments)]
pub fn way_boards(b: &Batch, code: &str, down: bool, center: f64, side: f64, room: f64, island: bool, d: f64, soffit: f64, y: f64) -> bool {
    if !here(&b.course.line.code, code) {
        return false;
    }
    if code == "K123" {
        let w = js::min(2.7, room - 0.8);
        let paint = |face: &Face| paint_guri(face, down);
        hang(b, &format!("Guri {down}"), d, center, -side, [w, w * 320. / 1876., 1876.], soffit, y, &paint);
        return true;
    }
    let one = |down: bool, x: f64, way: f64, most: f64| {
        let Some(board) = both(code, down) else { return false };
        let w = js::min(most, board.wide * 0.0014);
        let name = format!("{code} lines {down}");
        hang(b, &name, d, x, way, [w, w * 320. / board.wide, board.wide], soffit, y, &|face| paint_both(face, &board));
        true
    };
    if !island {
        return one(down, center, -side, room - 0.8);
    }
    let out = js::max(1.1, js::min(1.9, room / 2. - 1.6));
    one(down, center - side * out, -side, 2.) && one(!down, center + side * out, side, 2.)
}

/// Hoegi: a shop without its name between the columns (32665) and clear litter
/// baskets beside them (3172, 20181). Their places are estimates. True where the
/// shop takes the place of the common parts of the bay.
pub fn bay(b: &Batch, code: &str, [i, bays]: [f64; 2], [d, mid, access]: [f64; 3], [x, f]: [f64; 2]) -> bool {
    if code != "K118" || !here(&b.course.line.code, code) {
        return false;
    }
    let dir = b.course.dir;
    // The same place on the ground from either direction.
    let i = if dir > 0. { i } else { bays - 2. - i };
    if i % 5. == 3. && js::abs(d - access) > 13. {
        // Beside one of the two rows of columns.
        litter_basket(b, d + 0.7, x + 1.96, f, true);
    }
    let away = |k: f64| js::abs(mid + (k - i) * 2. * (mid - d) * dir - access);
    let place = if away(8.) > 13. { 8. } else { 14. };
    if i != place {
        return false;
    }
    platform_shop(b, mid, x, f, &Shop { fascia: 0x626b6f, frame: 0xb4babb, panel: 0xc6ddd6, open: true });
    true
}

/// Machines beside their stock cabinets: Mangu (37045), Yangwon with a basket
/// (37850), Guri (36221), Donong (37841) and Yangjeong (37831). False elsewhere.
pub fn machines(b: &Batch, code: &str, d: f64, x: f64, f: f64, s: f64) -> bool {
    if !here(&b.course.line.code, code) {
        return false;
    }
    const CABINET: u32 = 0xb9bec4;
    const DRINKS: u32 = 0xd3d6d5;
    match code {
        "K121" => {
            vendors(b, d - 1.24, x, f, s, &[CABINET], true);
            vendors(b, d + 0.62, x, f, s, &[CABINET, DRINKS, 0x9fa3a7], true);
        }
        "K122" => {
            vendors(b, d, x, f, s, &[0xe0dcae, 0x9a9da0], true);
            litter_basket(b, d + 1.6, x, f, true);
        }
        "K123" => {
            vendors(b, d - 0.62, x, f, s, &[CABINET, DRINKS, 0x9fa3a7], true);
            vendors(b, d + 2.48, x, f, s, &[0xc9cccd], false);
            // The third sells coffee behind an orange front.
            let (u, q) = (d + 0.62, x + s * 0.445);
            b.box_(Mat::PAINT, u - 0.12, q, f + 1.26, 0.05, 1.04, 0.8, 0xd9742f);
            b.box_(Mat::RUBBER, u - 0.12, q + s * 0.027, f + 1.44, 0.008, 0.6, 0.6, 0x33383b);
        }
        "K124" | "K125" => vendors(b, d, x, f, s, &[CABINET, DRINKS], true),
        _ => return super::kce_far::machines(b, code, d, x, f, s),
    }
    true
}
