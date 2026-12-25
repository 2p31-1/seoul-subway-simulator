//! Gyeongui–Jungang Line east of Yongsan: parts found by comparing the stations
//! with their photographs. Numbers are photographs in the ledger. Places and
//! sizes that no photograph fixes are marked as estimates.
use super::kcw_survey::here;
use super::platform_furniture::litter_basket;
use crate::canvas::{Pen, hex};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::props::korail_sites::text;

const WHITE: u32 = 0xffffff;
const INK: u32 = 0x181f26;

/// Number and names of the boards over one edge, from the name beside the
/// number. `kcw_seoul::way` asks here for the stations it does not know.
pub fn way(line: &str, code: &str, down: bool) -> Option<(&'static str, &'static [&'static str])> {
    if line != "Kc" {
        return None;
    }
    let way: (&'static str, &'static [&'static str]) = match (code, down) {
        // 652.
        ("K112", true) => ("1", &["청량리", "양평", "용문"]),
        // 27804.
        ("K112", false) => ("2", &["이촌", "용산"]),
        // 4750, 5216.
        ("K113", false) => ("2", &["용산", "대곡", "문산"]),
        // 4746, 30437.
        ("K115", false) => ("2", &["용산", "문산"]),
        _ => return super::kce_east::way(code, down),
    };
    Some(way)
}
/// Platforms without advertising stands: Ichon (560, 4220, 19658, 25314),
/// Seobinggo (652, 4221, 39957, 39958), Hannam (5216, 6018, 39948) and Eungbong
/// (932, 19673, 25246, 39929).
pub fn no_ads(code: &str) -> bool {
    matches!(code, "K111" | "K112" | "K113" | "K115")
}
/// Columns without an upright name strip: Ichon (560, 4220, 19658, 25314),
/// Seobinggo (652, 4221, 39957) and Hannam (4750, 6018, 32693, 39948).
pub fn bare_posts(line: &str, code: &str) -> bool {
    here(line) && matches!(code, "K111" | "K112" | "K113") || super::kce_east::bare_posts(line, code)
}

fn arrow(p: &Pen, x: f64, ink: u32) {
    p.set_stroke_style(hex(ink));
    p.set_line_width(19.);
    p.begin_path();
    p.move_to(x - 52., 118.);
    p.line_to(x, 66.);
    p.line_to(x + 52., 118.);
    p.move_to(x, 70.);
    p.line_to(x, 194.);
    p.stroke();
}
fn disc(p: &Pen, x: f64, r: f64, color: u32, words: &[&str]) {
    p.set_fill_style(hex(color));
    p.begin_path();
    p.arc(x, 128., r, 0., 2. * js::PI);
    p.fill();
    p.set_fill_style(hex(WHITE));
    match words {
        &[number] => text(p, number, x, 132., r * 1.5, r * 1.4, 700),
        words => {
            for (i, word) in words.iter().enumerate() {
                text(p, word, x, 130. + (i as f64 - 0.5) * r * 0.62, r * 1.7, r * 0.6, 700);
            }
        }
    }
}
/// The board at the stairs gives the transfer first, on blue, and the way out at
/// the end, on yellow: Ichon (4220, 29910) and Wangsimni (4238, 20180, 26440,
/// 27995, 30494). At Cheongnyangni the transfer is on grey and a white strip runs
/// below (42003). False elsewhere. The shares of the board are estimates.
pub fn exit(p: &Pen, line: &str, code: &str) -> bool {
    if !here(line) || line != "Kc" {
        return false;
    }
    type Disc = (u32, &'static [&'static str]);
    let (ground, lines): (u32, &[Disc]) = match code {
        "K111" => (0x1f5bb0, &[(0x2f9fd8, &["4"])]),
        "K116" => (0x1f5bb0, &[(0xe0a526, &["수인", "분당선"]), (0x2fa862, &["2"]), (0x8f5fae, &["5"])]),
        "K117" => (0x5a5e68, &[(0x2456a8, &["1"]), (0xe0a526, &["수인", "분당선"]), (0x2aa58a, &["경춘선"])]),
        _ => return false,
    };
    let strip = code == "K117";
    p.set_fill_style(hex(ground));
    p.fill_rect(0., 0., 1024., 256.);
    p.set_fill_style(hex(if strip { 0xf0a92a } else { 0xffcf2e }));
    p.fill_rect(704., 0., 320., 256.);
    arrow(p, 78., WHITE);
    let r = if lines.len() > 1 { 42. } else { 58. };
    for (i, &(color, words)) in lines.iter().enumerate() {
        disc(p, 200. + 94. * i as f64, r, color, words);
    }
    let from = 200. + 94. * (lines.len() - 1) as f64 + r;
    let (mid, wide) = ((from + 704.) / 2., 704. - from - 40.);
    p.set_fill_style(hex(WHITE));
    text(p, "갈아타는 곳", mid, 104., wide, 62., 700);
    text(p, "Transfer  换乘  乗換", mid, 172., wide, 31., 500);
    p.set_fill_style(hex(INK));
    text(p, "나가는 곳", 848., 104., 260., 60., 700);
    text(p, "Exit  出口", 848., 172., 240., 36., 500);
    if strip {
        p.set_fill_style(hex(0xf2f3f1));
        p.fill_rect(0., 212., 1024., 44.);
        p.set_fill_style(hex(INK));
        text(p, "문산 · 왕십리 · 옥수 방면은 5번 승강장 이용", 512., 235., 960., 28., 600);
    }
    true
}

/// Clear litter baskets with a green bag: at the foot of the columns of
/// Seobinggo (652, 4221), by the outer wall of Hannam (6018, 35340, 39948). Their
/// pitch is an estimate. `x` is the row of columns, `w` the width.
pub fn baskets(b: &Batch, code: &str, i: f64, d: f64, [x, w, fence, f]: [f64; 4]) {
    if &*b.course.line.code != "Kc" || !here(&b.course.line.code) || i % 5. != 3. {
        return;
    }
    match code {
        "K112" => litter_basket(b, d + 0.62, x, f, true),
        "K113" if fence != 0. => litter_basket(b, d + 1.2, x + fence * (w / 2. - 0.5), f, true),
        _ => super::kce_end::baskets(b, code, d, x, f),
    }
}

/// Eungbong: a round roof of tinted glass over the street stairs (18481, 19745,
/// 25433, 27035, 32680). One length of it between two distances, `y` being the
/// tops of the side walls there. Its rise is an estimate.
pub fn vault(b: &Batch, [from, to]: [f64; 2], x: f64, [near, far]: [f64; 2]) {
    let at = |d: f64, y: f64, i: i32| {
        let a = js::PI * f64::from(i) / 8.;
        b.coord(d, x - 2.18 * js::cos(a), y + 1.25 * js::sin(a))
    };
    for i in 0..8 {
        b.quad(Mat::GLASS, at(from, near, i), at(to, far, i), at(to, far, i + 1), at(from, near, i + 1), 0x54708f, 1.);
        b.rod(Mat::STEEL, at(from, near, i), at(from, near, i + 1), 0.05, 0x5f6a70, 0.);
    }
}
