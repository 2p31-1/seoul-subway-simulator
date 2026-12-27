//! The turnstile with three arms that Korail and Seoul Metro share on Lines 1
//! to 4 (31280, 31688, 32029, 31703, 41361, 31099, 41229).
//!
//! Two posts under one long cap. The side with the arms is hollow and has a
//! sloping sill, the other one is flat. In the front a black window shows a
//! red disc or a green arrow above a framed advertisement. Seoul Metro has a
//! small white label in its place. Sizes are estimates, taking a metre for the
//! height.
use super::rail_halls::sign;
use crate::js::PI;
use crate::material::Mat;
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;

/// Stainless arms on Line 1 (41361, 32768, 32029).
pub const ARMS: u32 = 0xc9cdce;

/// What the fronts carry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Front {
    /// The white label of Seoul Metro.
    Label,
    /// Advertisements, one after the other along the row.
    Cards(&'static [Card]),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Card {
    Amber,
    Black,
    Red,
    Green,
    White,
}
/// Colours of the advertisements. They change over the years, so that this is
/// how the rows looked when the photographs were taken.
pub fn front_of(id: &str, korail: bool) -> Front {
    use Card::*;
    if !korail {
        return Front::Label;
    }
    Front::Cards(match id {
        "P143" | "P144" | "P145" => &[Amber],
        "114" | "P146" | "P150" => &[Red],
        "137" => &[Green, White, Green],
        "115" | "119" | "121" | "148" => &[White],
        "P148" => &[Green, Red, White, Red, Amber, Red],
        // 41831, 30902, 30884, 30864, 31113, 31099.
        _ => &[Black],
    })
}
/// Generic words in the colours of the photographs, not the real prints.
fn print(b: &Batch, card: Card) -> Mat {
    let (name, ground, ink, foot, foot_ink, word, line) = match card {
        Card::Amber => ("Gate card amber", "#efb44a", "#3a2412", "#f6d79a", "#3a2412", "자격시험", "합격 준비"),
        Card::Black => ("Gate card black", "#1d1e20", "#f4f1e8", "#f0b52b", "#1d1e20", "빈자리", "광고 문의"),
        Card::Red => ("Gate card red", "#b8322f", "#ffffff", "#f3e9e4", "#b8322f", "광고문의", "이 자리"),
        Card::Green => ("Gate card green", "#8fbf4d", "#ffffff", "#f1f3e6", "#3e6a24", "진료안내", "역 앞 병원"),
        Card::White => ("Gate card white", "#f2f1ed", "#26406f", "#b5423c", "#ffffff", "건강검진", "예약 접수"),
    };
    sign(b, name, 132., 356., &|p| {
        rect(p, ground, 0., 0., 132., 356.);
        let step = 250. / word.chars().count() as f64;
        for (i, letter) in word.chars().enumerate() {
            write(p, &letter.to_string(), 66., 14. + step * (i as f64 + 0.5), 60., 100., ink, 800);
        }
        rect(p, foot, 0., 274., 132., 82.);
        write(p, line, 66., 316., 28., 116., foot_ink, 700);
    })
}
/// One housing. `open` tells which end shows the green arrow, `index` its
/// place in the row. The arms turn at its side with the higher `x`.
pub fn turnstile(b: &Batch, d: f64, x: f64, y: f64, front: Front, index: usize, open: impl Fn(f64) -> bool) {
    // Korail's are of darker brushed steel (30864, 35792).
    let dark = !crate::material::WEB_LOOK && matches!(front, Front::Cards(_));
    let [side, post, cap]: [u32; 3] = if dark { [0x8b8e8f, 0x989b9c, 0xa8abac] } else { [0xaeb2b3, 0xbabebf, 0xc5c9ca] };
    // Half the width and half the length of the body, and of the top of the cap.
    const BODY: [f64; 2] = [0.135, 0.63];
    const TOP: [f64; 2] = [0.105, 0.53];
    const SHOULDER: f64 = 0.9;
    const CROWN: f64 = 0.985;
    let [half, long] = BODY;
    b.box_(Mat::BASE, d, x, y + 0.035, 0.25, 0.07, 1.22, 0x767b7d);
    for s in [-1., 1.] {
        b.box_(Mat::STEEL, d + s * (long - 0.13), x, y + 0.48, 2. * half, 0.84, 0.26, post);
    }
    let inner = 2. * (long - 0.26);
    b.box_(Mat::STEEL, d, x, y + 0.78, 2. * half - 0.006, 0.24, inner, side);
    b.box_(Mat::STEEL, d, x - 0.08, y + 0.365, 0.104, 0.59, inner, side);
    // The sill under the arms.
    let sill = |e: f64, o: f64, h: f64| b.coord(d + e * inner / 2., x + o, y + h);
    b.quad(Mat::STEEL, sill(-1., -0.028, 0.33), sill(1., -0.028, 0.33), sill(1., half - 0.004, 0.1), sill(-1., half - 0.004, 0.1), cap, 1.);
    // The cap leans in on all sides.
    let low = |e: f64, o: f64| b.coord(d + e * long, x + o * half, y + SHOULDER);
    let high = |e: f64, o: f64| b.coord(d + e * TOP[1], x + o * TOP[0], y + CROWN);
    for s in [-1., 1.] {
        b.quad(Mat::STEEL, low(s, -1.), low(s, 1.), high(s, 1.), high(s, -1.), cap, 1.);
        b.quad(Mat::STEEL, low(-1., s), low(1., s), high(1., s), high(-1., s), side, 1.);
    }
    b.quad(Mat::STEEL, high(-1., -1.), high(1., -1.), high(1., 1.), high(-1., 1.), cap, 1.);
    // Hub of the arms.
    let hub = |o: f64| b.coord(d + 0.05, x + o, y + 0.78);
    b.rod(Mat::STEEL, hub(half - 0.01), hub(half + 0.03), 0.055, 0x8c9193, 0.);
    for s in [-1., 1.] {
        let face = d + s * long;
        // Seen from its own side the higher `x` lies on the left for `s` = 1.
        let (left, yaw) = (s, if s > 0. { PI } else { 0. });
        let cards = matches!(front, Front::Cards(_));
        let window = if cards { x + left * 0.042 } else { x };
        b.box_(Mat::RUBBER, face, window, y + 0.765, 0.112, 0.235, 0.012, 0x121417);
        let lit = face + s * 0.009;
        if open(s) {
            const GREEN: u32 = 0x35e070;
            let at = |o: f64, h: f64| b.coord(lit, window + left * o, y + 0.735 + h);
            b.box_(Mat::LIGHT, lit, window + left * 0.028, y + 0.735, 0.016, 0.062, 0.006, GREEN);
            b.box_(Mat::LIGHT, lit, window + left * 0.005, y + 0.735 - 0.028, 0.062, 0.016, 0.006, GREEN);
            b.rod(Mat::LIGHT, at(0.022, -0.022), at(-0.032, 0.032), 0.008, GREEN, 0.);
        } else {
            let at = |o: f64| b.coord(lit + s * o, window, y + 0.8);
            b.rod(Mat::RED, at(-0.004), at(0.003), 0.043, 0xffffff, 0.);
            b.box_(Mat::LIGHT, lit + s * 0.005, window, y + 0.8, 0.052, 0.014, 0.004, 0xffe9e4);
        }
        // Card reader and a lamp on the cap.
        b.box_(Mat::RUBBER, d + s * 0.33, x, y + CROWN + 0.008, 0.16, 0.016, 0.3, 0x23282b);
        b.box_(if open(s) { Mat::LIGHT } else { Mat::RED }, d + s * 0.5, x, y + CROWN + 0.004, 0.05, 0.008, 0.03, if open(s) { 0x35e070 } else { 0xffffff });
        match front {
            Front::Label => b.box_(Mat::PAINT, face, x, y + 0.42, 0.075, 0.065, 0.008, 0xe9edf0),
            Front::Cards(row) => {
                // Blue beside the arrow, yellow beside the disc (32029, 31703).
                b.box_(Mat::PAINT, face, x - left * 0.068, y + 0.765, 0.085, 0.235, 0.012, if open(s) { 0x2857a8 } else { 0xe3b02c });
                b.box_(if dark { Mat::STEEL } else { Mat::PAINT }, face, x, y + 0.36, 0.2, 0.5, 0.012, if dark { 0xb9bcbd } else { 0xe4e6e5 });
                b.face(print(b, row[index % row.len()]), face + s * 0.018, x, y + 0.36, 0.174, 0.47, yaw, WHITE, 0.);
            }
        }
    }
}
