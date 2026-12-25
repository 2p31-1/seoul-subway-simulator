//! Gyeongui–Jungang Line from Deokso to Guksu: parts found by comparing the
//! stations with their photographs. Numbers are photographs in the ledger. Places
//! and sizes that no photograph fixes are marked as estimates.
use super::canopies::vendors;
use super::kce_east::here;
use super::platform_furniture::litter_basket;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, HALF};

const WHITE: u32 = 0xffffff;

/// Number and names of the boards over one edge of a platform, from the name
/// beside the number.
pub fn way(code: &str, down: bool) -> Option<(&'static str, &'static [&'static str])> {
    const YONGMUN: &[&str] = &["국수", "양평", "용문"];
    const HOEGI: &[&str] = &["회기", "용산", "문산"];
    const GURI: &[&str] = &["구리", "용산", "문산"];
    Some(match (code, down) {
        // Worded after the boards of the hall: 31435, and 6048, 31794.
        ("K126", true) => ("2", YONGMUN),
        ("K126", false) => ("3", HOEGI),
        ("K127", true) => ("1", YONGMUN),
        ("K127", false) => ("2", HOEGI),
        // Paldang: 3055, 25934, and the hall (31790). Ungilsan: 2097, 4534.
        ("K128" | "K129", true) => ("2", YONGMUN),
        ("K128" | "K129", false) => ("3", HOEGI),
        // Yangsu: 427, and the hall (6049). Sinwon: 4532, and the hall (31780).
        ("K130" | "K131", true) => ("2", YONGMUN),
        ("K130" | "K131", false) => ("3", GURI),
        // Guksu: 4531, 29792, and the hall (31777).
        ("K132", true) => ("2", &["아신", "양평", "용문"]),
        ("K132", false) => ("3", GURI),
        _ => return super::kce_end::way(code, down),
    })
}
/// Number of the edge at the refuge track of an island (2097, 3055, 4531, 4532,
/// 4534). Dosim has none.
pub fn far(line: &str, code: &str, number: &str) -> Option<&'static str> {
    if !here(line, code) || !matches!(code, "K126" | "K128" | "K129" | "K130" | "K131" | "K132") {
        return super::kce_end::far(line, code, number);
    }
    match number {
        "2" => Some("1"),
        "3" => Some("4"),
        _ => None,
    }
}
/// Amber exit board of Dosim (23136).
pub fn amber_exit(line: &str, code: &str) -> bool {
    here(line, code) && code == "K127" || super::kce_end::amber_exit(line, code)
}
/// Platforms without advertising stands: Deokso (18819, 24723, 29565), Dosim
/// (6002, 23136, 34988, 38017), Paldang (3055, 25830, 29800, 38008), Ungilsan
/// (2097, 6003, 34986, 37999), Yangsu (427, 37986, 37987), Sinwon (6004, 20184,
/// 34985) and Guksu (933, 29791, 34984, 37965).
pub fn no_ads(line: &str, code: &str) -> bool {
    here(line, code) && ("K126"..="K132").contains(&code) || super::kce_end::no_ads(line, code)
}
/// Columns without an upright name strip: Paldang (3055, 25830, 25934, 29800,
/// 38008).
pub fn bare_posts(line: &str, code: &str) -> bool {
    here(line, code) && code == "K128"
}

/// Machines: a grey-blue one and its cabinet at Deokso (37022), beside a basket at
/// Dosim (38017), two pale ones at Yangsu (37986), a cream cabinet at Guksu (29791,
/// 37965). False elsewhere.
pub fn machines(b: &Batch, code: &str, d: f64, x: f64, f: f64, s: f64) -> bool {
    match code {
        "K126" => vendors(b, d, x, f, s, &[0x93a3ad, 0xa3b1ba], true),
        "K127" => {
            vendors(b, d, x, f, s, &[0xaeb1bb, 0xaeb1bb], true);
            litter_basket(b, d + 1.6, x, f, true);
        }
        "K130" => vendors(b, d, x, f, s, &[0xd6d9de, 0xd6d9de], false),
        "K132" => vendors(b, d, x, f, s, &[0xe8e0a8, 0xb9bdc0], true),
        _ => return super::kce_end::machines(b, code, d, x, f, s),
    }
    true
}

/// Dosim: one of the leaning columns, about 1 m thick, on a battered foot of
/// granite under a black slab, with the name strip on the side of the track
/// (33560, 34988, 38017). `foot` and `head` are its distances from the middle of
/// the tracks at the floor `f` and at `top`, `s` points to the wall. The sizes are
/// estimates against the strip. False leaves the slender column.
#[allow(clippy::too_many_arguments)]
pub fn column(b: &Batch, d: f64, centre: f64, s: f64, [foot, head]: [f64; 2], [f, top]: [f64; 2], color: u32, name: Option<Mat>) -> bool {
    const R: f64 = 0.48;
    const HIGH: f64 = 1.2;
    if WEB_LOOK {
        return false;
    }
    let axis = |y: f64| foot + (head - foot) * (y - f) / (top - f);
    let at = |y: f64| b.coord(d, centre + s * axis(y), y);
    b.rod(Mat::PAINT, at(f + HIGH), at(top), R, color, 0.);
    for y in [f + 1.75, f + 3.05, f + 4.35] {
        b.rod(Mat::PAINT, at(y - 0.012), at(y + 0.012), R + 0.012, 0x7f8488, 0.);
    }
    let x = centre + s * axis(f + HIGH / 2.);
    // Corners of the foot, wider at the floor.
    let ring = |half: f64, y: f64| [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[u, v]| b.coord(d + u * half, x + v * half, y));
    for (lo, hi, color) in [(0., 0.4, 0xa9a5a0), (0.41, 0.8, 0xb3aea8), (0.81, HIGH, 0xaca8a3)] {
        let half = |h: f64| 0.72 - 0.12 * h / HIGH;
        let (low, high) = (ring(half(lo), f + lo), ring(half(hi), f + hi));
        for i in 0..4 {
            let j = (i + 1) % 4;
            b.quad(Mat::BASE, low[i], low[j], high[j], high[i], color, 1.);
            b.quad(Mat::BASE, high[i], high[j], low[j], low[i], color, 1.);
        }
    }
    b.box_(Mat::BASE, d, x, f + HIGH + 0.03, 1.26, 0.06, 1.26, 0x2c2f32);
    if let Some(name) = name {
        let y = f + 2.4;
        let lean = js::atan((foot - head) / (top - f));
        b.face(name, d, centre + s * (axis(y) - R - 0.03), y, 0.33, 1.1, -s * HALF, WHITE, lean);
    }
    true
}
