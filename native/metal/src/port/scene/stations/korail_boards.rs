//! The boards KORAIL hangs over its open platforms. The blue board is about three
//! times as wide as high in every photograph taken from the front: 2.3 × 0.8 m
//! beside a person at Wolgye (24940), under 2.6 m before the doors of Digital
//! Media City (359). 2.4 × 0.8 m is an estimate from those.
use crate::canvas::{Ink, Outline, Pen, hex};
use crate::js::{self, PI};
use crate::lines::{Line, Stop};
use crate::operators::{self, Operator, Slot};
use crate::scene::korean_signs::same;
use crate::scene::sign_readings::reading;
use crate::scene::station_plaques::{INK, Panel, WHITE, spread, text};

const YELLOW: Ink = hex(0xf0b323);
/// Bare aluminium round the boards of Line 1 and the Suin–Bundang line (485, 535,
/// 3170, 33586, 3585).
pub const RIM: u32 = 0xb4b8ba;

/// The number of a station stands in an open ring or in a disc.
#[derive(Clone, Copy)]
enum Disc {
    Open,
    /// Its colour, that of the station behind, and the digits.
    Full(Ink, Ink, Ink),
}
/// Boards of the Gyeongui-Jungang and Gyeongchun lines whose numbers sit in
/// green discs. Boards seen elsewhere on these lines have open white rings.
/// 110, 119, 120, 123, 325, 335 and 336 have no legible photograph and follow
/// the green disc.
#[rustfmt::skip]
fn green_disc(route: &str, code: &str) -> bool {
    match route {
        "Kc" => matches!(
            code,
            "K110" | "K120" | "K121" | "K122" | "K123" | "K135" | "K136" | "K137" | "K315" | "K318" | "K319" | "K320" | "K322"
                | "K325" | "K328" | "K336" | "K337" | "P313"
        ),
        _ => matches!(code, "K117" | "K120" | "K121" | "P122" | "P123" | "P124"),
    }
}
/// Yellow discs on the Suin–Bundang line: Cheongnyangni and Wangsimni (34001,
/// 33999, 3024), Darwol and the newer boards of Wolgot (2691, 3035). The stations
/// shared with Line 4 follow them. The others keep the open rings of 2012
/// (3582, 3583, 399, 3580, 3475, 572).
fn yellow_disc(code: &str) -> bool {
    matches!(code, "K209" | "K210" | "K251" | "K252" | "K253" | "K254" | "K255" | "K256" | "K257" | "K258" | "K259" | "K260")
}
/// Second names in brackets, as far as the photographs can be read.
fn second_name(route: &str, code: &str) -> Option<&'static str> {
    Some(match (route, code) {
        ("K1", "105") => "(서정대학교)",
        ("K1", "107") => "(경동대)",
        ("K1", "112") => "(신한대제1캠퍼스)",
        ("K1", "115") => "(도봉구청)",
        ("K1", "118") => "(인덕대학)",
        ("K1", "147") => "(서울신대)",
        // 3542
        ("K1", "161") => "(차이나타운)",
        ("K1", "P148") => "(성결대학교)",
        ("K1", "P150") => "(지샘병원)",
        ("K1", "P151") => "(한세대)",
        ("K1", "P152") => "(철도대학)",
        ("K1", "P177") => "(순천향대)",
        ("Kh", "K415") => "(동원대)",
        ("Kh", "K416") => "(한국관광대)",
        ("Kh", "K420") => "(여주대)",
        (_, "P124") => "(삼육대학교)",
        (_, "P135") => "(제이드가든)",
        (_, "P136") => "(엘리시안강촌)",
        (_, "P140") => "(한림대)",
        (_, "K333") => "(서영대학교)",
        (_, "K334") => "(두원대학)",
        // Line 4 as photographed (#3891, #24627, #3553, #548).
        (_, "448") => "(안산대학교)",
        (_, "450") => "(서울예술대학교)",
        (_, "451") => "(고대안산병원)",
        (_, "455") => "(한국산업기술대)",
        _ => return None,
    })
}
/// Names broken into two lines, here and beside the neighbours.
fn halves(name: &str) -> Option<[&'static str; 2]> {
    match name {
        "디지털미디어시티" => Some(["디지털", "미디어시티"]),
        "남동인더스파크" => Some(["남동", "인더스파크"]),
        _ => None,
    }
}
fn first_reading(stop: &Stop) -> &str {
    reading(&stop.name).split(' ').next().unwrap_or_default()
}
/// Chinese characters and, where the station has them, the kana beside them.
fn whole_reading(stop: &Stop) -> String {
    reading(&stop.name).split_whitespace().collect::<Vec<_>>().join("  ")
}

/// The boards of the surface platforms of KORAIL.
pub fn korail_board(line: &Line, stop: &Stop) -> Option<Panel> {
    match (line.code.get(..2)?, &*stop.code) {
        // Asan stands its boards by the railing.
        ("K1", "P172") => None,
        ("K1", "134" | "142") => Some(square_board(stop, true)),
        ("K1", "P160" | "P166") => Some(square_board(stop, false)),
        ("K1" | "Kd" | "Kh", _) => blue_board(line, stop),
        _ => None,
    }
}

/// Position of the station number for the two arrow directions, left then right.
/// At Sindorim both left arrows (#7482 Guro and #3628 Yeongdeungpo) have
/// the number on the left. On the right arrow to Guro (#33892) it follows.
fn number_sides(route: &str, code: &str) -> [f64; 2] {
    match (route, code) {
        ("K1", "140") => [-1., 1.],
        ("Kd", "K259") => [1., 1.], // Darwol (#2691).
        _ => [-1., -1.],
    }
}

/// The blue board under the canopies. The neighbour behind the train is dimmed.
/// The yellow bar folds up into a barb at the end the train leaves by. Proportions
/// follow the photographs of 443, 446, 451, 453 and 455 on Line 4, 485 Doksan and
/// 3160 Noryangjin on Line 1, 3585 Wolgot and 669 Gyeonggi Gwangju.
pub fn blue_board(line: &Line, stop: &Stop) -> Option<Panel> {
    let route = line.code.get(..2)?;
    let north = matches!(route, "Kc" | "Kf");
    let number = stop.code.parse().unwrap_or(0);
    match route {
        // Oksu has its own enamel boards.
        "Kc" | "Kf" if stop.code == "K114" => return None,
        "K4" if !(443..=456).contains(&number) => return None,
        "Kc" | "Kf" | "K4" | "K1" | "Kd" | "Kh" => {}
        _ => return None,
    }
    let disc = match route {
        "Kc" | "Kf" if green_disc(route, &stop.code) => Disc::Full(hex(0x1f9c86), hex(0x19688f), WHITE),
        "K4" if !matches!(number, 443 | 453) => Disc::Full(hex(0x3aa3d6), hex(0x3aa3d6), WHITE),
        "Kd" if yellow_disc(&stop.code) => Disc::Full(hex(0xf6b52c), hex(0x9a8a55), INK),
        _ => Disc::Open,
    };
    let full = matches!(disc, Disc::Full(..));
    // The Gyeonggang line and the yellow discs give the reading a line of its own.
    let bare = route == "Kh";
    let stacked = bare || route == "Kd" && full;
    // A rule under the names (240, 33587, 34058, 33591, 33635, 33446 and 3170).
    let ruled = route == "K1" && matches!(&*stop.code, "101" | "109" | "139" | "141" | "P153" | "P155" | "P162" | "P169");
    let [left, right] = number_sides(route, &stop.code);
    let rim = match route {
        "K1" | "Kd" => RIM,
        // Black on the Gyeonggang line (669, 674, 7501).
        "Kh" => 0x23262b,
        _ => 0x53637a,
    };
    let ground = hex(match route {
        "Kc" | "Kf" => 0x1a55ad,
        "K1" => 0x1b4f9c,
        "Kd" | "Kh" => 0x104aa6,
        _ => 0x134a9f,
    });
    let spacious = route != "K4";
    let second = second_name(route, &stop.code);
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let ring = |v: &str, x: f64, y: f64, r: f64, tint: Ink, fill: Option<Ink>| {
            p.begin_path();
            p.arc(x, y, r, 0., PI * 2.);
            if let Some(fill) = fill {
                p.set_fill_style(fill);
                p.fill();
            }
            p.set_stroke_style(tint);
            p.set_line_width(2.4);
            p.stroke();
            text(p, v, x, y + 1., r * 0.82, r * 1.6, tint, 600, true);
        };
        // Yellow discs have dark digits and no rim.
        let badge = |v: &str, x: f64, y: f64, r: f64, tint: Ink, ahead: bool| match disc {
            Disc::Open => ring(v, x, y, r, tint, None),
            Disc::Full(front, back, digits) if digits == WHITE => ring(v, x, y, r, tint, Some(if ahead { front } else { back })),
            Disc::Full(front, back, digits) => {
                p.begin_path();
                p.arc(x, y, r, 0., PI * 2.);
                p.set_fill_style(if ahead { front } else { back });
                p.fill();
                text(p, v, x, y + 1., r * 0.82, r * 1.6, digits, 600, true);
            }
        };
        let wide = |name: &str, gap: &str| if name.chars().count() == 2 { spread(name, gap) } else { name.to_string() };
        p.set_fill_style(ground);
        p.fill_rect(0., 0., 960., 320.);
        // Names of four letters and more push the number to the left.
        let long = spacious && js::length(&stop.name) > 3;
        let y = match (second.is_some(), stacked) {
            (true, true) => 42.,
            (true, false) => 58.,
            (false, true) => 68.,
            (false, false) if ruled => 66.,
            (false, false) => 74.,
        };
        let away = if long { 210. } else { 168. };
        let (x, width) = if long { (500., 330.) } else { (486., 236.) };
        let offset = if side < 0. { left } else { right };
        badge(&stop.code, x + away * offset, y - 2., 38., WHITE, true);
        if let Some([upper, lower]) = halves(&stop.name) {
            text(p, upper, 500., 45., 58., 330., WHITE, 700, true);
            text(p, lower, 500., 107., 58., 330., WHITE, 700, true);
        } else {
            let size = match second {
                // A row more leaves less for each (674, 6087).
                Some(_) if stacked => 64.,
                Some(_) => 78.,
                None if long => 74.,
                None => 92.,
            };
            text(p, &wide(&stop.name, "  "), x, y, size, width, WHITE, 700, true);
        }
        if let Some(second) = second {
            text(p, second, 480., if stacked { 97. } else { 117. }, if stacked { 38. } else { 34. }, 270., WHITE, 600, true);
        }
        if stacked {
            let (en, own) = if second.is_some() { (140., 173.) } else { (134., 172.) };
            text(p, &stop.en, 490., en, if second.is_some() { 34. } else { 38. }, 330., WHITE, 500, true);
            text(p, &whole_reading(&stop), 490., own, 24., 330., WHITE, 500, true);
        } else {
            let (at, large, small) = if second.is_some() { (161., 35., 29.) } else { (160., 41., 34.) };
            text(p, &stop.en, 452., at, large, 232., WHITE, 600, true);
            text(p, first_reading(&stop), 624., 160., small, 96., WHITE, 500, true);
        }
        if ruled {
            p.set_fill_style(WHITE);
            p.fill_rect(334., 128., 342., 3.);
            p.fill_rect(571., 131., 3., 52.);
        }
        for (stop, o) in [(prev, -side), (next, side)] {
            let Some(stop) = stop else { continue };
            let x = 480. + o * 352.;
            let ahead = same(stop, next);
            let tint = if ahead { WHITE } else { hex(0x5f83bb) };
            let reading = first_reading(stop);
            // Discs stand before the neighbour's name, open rings above it.
            let beside = spacious && full || bare;
            if beside {
                badge(&stop.code, x - 76., 100., 24., tint, ahead);
            } else {
                ring(&stop.code, x, 64., 24., tint, None);
            }
            let at = if beside { x + 22. } else { x };
            if let Some([upper, lower]) = halves(&stop.name) {
                text(p, upper, at, if beside { 84. } else { 103. }, 28., 138., tint, 700, true);
                text(p, lower, at, if beside { 118. } else { 133. }, 28., 138., tint, 700, true);
            } else {
                let (y, width) = if beside { (102., 138.) } else { (116., 166.) };
                text(p, &wide(&stop.name, " "), at, y, 46., width, tint, 700, true);
            }
            if stacked {
                text(p, &stop.en, x, 146., 23., 176., tint, 500, true);
                text(p, &whole_reading(stop), x, 172., 17., 176., tint, 500, true);
            } else {
                text(p, &stop.en, x - if reading.is_empty() { 0. } else { 28. }, 160., 23., 112., tint, 500, true);
                text(p, reading, x + 58., 160., 20., 54., tint, 500, true);
            }
            if ruled {
                p.set_fill_style(tint);
                p.fill_rect(x - 88., 142., 176., 2.);
                p.fill_rect(x + 29., 144., 2., 28.);
            }
        }
        p.save();
        // Without a mark below it, the bar stands lower (669 and 674).
        p.translate(480., if bare { 226. } else { 207. });
        p.scale(side, 1.);
        p.set_fill_style(YELLOW);
        let bar = if next.is_some() { "M-456 0H456L412 48H384L406 17H-456Z" } else { "M-456 0H456V17H-456Z" };
        p.fill_path(&Outline::svg(bar));
        p.restore();
        if !bare {
            operators::word(p, Operator::Rail, Slot::WordOnDark, [396., 250., 168., 44.], WHITE);
        }
    };
    Some(Panel { edge: Some(rim), ..Panel::new(2.4, 0.8, 960., 320., paint) })
}

/// The older boards that name both neighbours under a rule. Namyeong and Guil
/// have them in near black with an arrow for either way (25324 and 27301), Osan
/// and Seonghwan in blue with one arrow (33450 and 33434, letters after Dujeong,
/// 25143). The proportions are those of the photographs, the metres an estimate.
fn square_board(stop: &Stop, dark: bool) -> Panel {
    let stop = stop.clone();
    let high = if dark { 720. } else { 830. };
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        p.set_fill_style(hex(if dark { 0x2b2929 } else { 0x1c67ad }));
        p.fill_rect(0., 0., 960., high);
        let own = |stop: &Stop| {
            let own = first_reading(stop);
            if own.chars().count() == 2 { spread(own, "  ") } else { own.to_string() }
        };
        let disc = |v: &str, x: f64, y: f64, r: f64| {
            p.begin_path();
            p.arc(x, y, r, 0., PI * 2.);
            p.set_fill_style(hex(0x2e63b4));
            p.fill();
            text(p, v, x, y + 1., r * 0.9, r * 1.7, WHITE, 700, true);
        };
        let spaced = if js::length(&stop.name) == 2 { spread(&stop.name, "    ") } else { stop.name.to_string() };
        let (rule, cells) = if dark { (458., [522., 588., 646.]) } else { (500., [580., 662., 734.]) };
        if dark {
            disc(&stop.code, 480., 62., 46.);
        }
        text(p, &spaced, 480., if dark { 170. } else { 135. }, 138., 560., WHITE, 700, true);
        text(p, &own(&stop), 480., if dark { 288. } else { 272. }, if dark { 100. } else { 84. }, 500., WHITE, 600, true);
        text(p, &stop.en, 480., 388., 92., 620., WHITE, 700, true);
        p.set_fill_style(hex(if dark { 0x4a98cf } else { 0xdfe8ee }));
        p.fill_rect(40., rule, 880., 11.);
        p.fill_rect(475., rule, 11., high - rule - 32.);
        for (stop, o) in [(prev, -side), (next, side)] {
            let Some(stop) = stop else { continue };
            let x = 480. + o * 156.;
            let name = if js::length(&stop.name) == 2 { spread(&stop.name, "  ") } else { stop.name.to_string() };
            text(p, &name, x, cells[0], 66., 236., WHITE, 700, true);
            text(p, &own(stop), x, cells[1], 52., 200., WHITE, 600, true);
            text(p, &stop.en, x, cells[2], 42., 236., WHITE, 600, true);
            if dark {
                disc(&stop.code, 480. + o * 388., cells[0] - 8., 36.);
            }
            if dark || same(stop, next) {
                p.save();
                p.translate(480. + o * 388., cells[2] - 28.);
                p.scale(o * 1.7, 1.7);
                p.set_fill_style(hex(0xf3c61f));
                p.fill_path(&Outline::svg("M-26 -6H4L-12 -22L-4 -29L26 0L-4 29L-12 22L4 6H-26Z"));
                p.restore();
            }
        }
    };
    let (width, height) = if dark { (1.6, 1.2) } else { (1.4, 1.21) };
    // The rims of the dark boards carry the green of the canopy.
    Panel { edge: Some(if dark { 0x2f7d62 } else { 0xb9bcba }), ..Panel::new(width, height, 960., high, paint) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sindorim_140_number_follows_the_arrow_side_not_the_neighbour() {
        let [left, right] = number_sides("K1", "140");
        assert_eq!([486. + 168. * left, 486. + 168. * right], [318., 654.]);
        assert!(168. * left + 38. < -118. && 168. * right - 38. > 118.);
        assert_eq!(number_sides("Kd", "K259"), [1., 1.]);
        for (route, code) in [("K1", "139"), ("K1", "141"), ("K1", "P140"), ("Kf", "P140")] {
            assert_eq!(number_sides(route, code), [-1., -1.]);
        }
    }

    /// A picture is drawn at the proportions of the board that shows it.
    #[test]
    fn pictures_keep_the_proportions_of_the_boards() {
        let stop = |code: &str| Stop { code: code.into(), ..Stop::default() };
        for (route, code) in [("K1", "118"), ("K1", "134"), ("K1", "P160"), ("K1S", "P152"), ("Kd", "K260"), ("Kh", "K415")] {
            let line = Line { code: route.into(), ..Line::default() };
            let board = korail_board(&line, &stop(code)).unwrap();
            assert!(js::abs(board.px / board.py - board.width / board.height) < 0.01, "{route} {code}");
            assert!(board.width < 2.6, "{route} {code}");
        }
    }
}
