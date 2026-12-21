//! Cross-platform transfer, src/scene/geumjeong-signs.ts.
use super::{hex, js, station_font, Align, Baseline, Font, Ink, Maker, Pen, SignKey, PLAIN};
#[derive(Clone, Copy, Debug)]
pub struct GeumjeongSign {
    pub left: SignKey,
    pub right: SignKey,
    pub name: SignKey,
    pub header: SignKey,
}
const NAVY: Ink = hex(0x162f64);
const WHITE: Ink = hex(0xfffef8);
const GOLD: Ink = hex(0xffc42c);
type Word = (&'static str, &'static str, &'static str);
const DESTINATIONS: [[Word; 3]; 4] = [
    [("대공원", "Seoul Grand Park", "大公園"), ("사당", "Sadang", "舍堂"), ("불암산", "Buramsan", "佛巖山")],
    [("구로(인천)", "Guro (Incheon)", ""), ("광운대", "Kwangwoon Univ.", ""), ("청량리(급행)", "Cheongnyangni (Exp.)", "")],
    [("병점", "Byeongjeom", "餠店"), ("천안", "Cheonan", "天安"), ("신창", "Sinchang", "新昌")],
    [("산본", "Sanbon", "山本"), ("안산", "Ansan", "安山"), ("오이도", "Oido", "烏耳島")],
];
const NEIGHBORS: [(&str, &str, &str, &str); 4] = [
    ("442", "범계", "Beomgye", ""),
    ("P148", "명학", "Myeonghak", "鳴鶴"),
    ("P150", "군포", "Gunpo", "軍浦"),
    ("444", "산본", "Sanbon", "山本"),
];
fn label(p: &Pen, t: &str, x: f64, y: f64, h: f64, w: f64, color: Ink) {
    p.set_fill_style(color);
    p.set_font(Font::new(station_font(true, t), 700, h));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.fill_text(t, x, y, w);
}
fn platform(p: &Pen, i: usize, d: f64) {
    let replacement = i == 1;
    p.set_fill_style(if replacement { hex(0x1f4191) } else { NAVY });
    p.fill_rect(0., 0., 832., 160.);
    let n = 416. + d * 237.;
    p.set_stroke_style(WHITE);
    if !replacement {
        p.set_line_width(3.);
        p.begin_path();
        p.round_rect(n - 52., 28., 104., 104., 17.);
        p.stroke();
    }
    label(p, &(i + 1).to_string(), n, 81., 86., 93., WHITE);
    let x = 416. + d * 344.;
    p.set_line_width(15.);
    p.begin_path();
    p.move_to(x - 48. * d, 80.);
    p.line_to(x + 47. * d, 80.);
    p.move_to(x, 32.);
    p.line_to(x + 48. * d, 80.);
    p.line_to(x, 128.);
    p.stroke();
    for (j, (ko, en, han)) in DESTINATIONS[i].into_iter().enumerate() {
        let u = 416. - 122. * d + (j as f64 - 1.) * 191.;
        label(p, ko, u, if replacement { 56. } else { 39. }, 45., 178., WHITE);
        label(p, en, u, if replacement { 111. } else { 90. }, 23., 178., WHITE);
        if !han.is_empty() {
            label(p, han, u, 128., 23., 160., WHITE);
        }
    }
}
fn station(p: &Pen, i: usize, strip: bool) {
    let four = i == 0 || i == 3;
    let blue = if four { hex(0x168ebc) } else { hex(0x224d96) };
    let ink = if strip { hex(0x1d2026) } else { WHITE };
    p.set_fill_style(if strip { hex(0xf7f6ef) } else { hex(0x23448d) });
    p.fill_rect(0., 0., 960., if strip { 160. } else { 200. });
    let disc = |x: f64, y: f64, r: f64, t: &str| {
        p.begin_path();
        p.arc(x, y, r, 0., 2. * js::PI);
        if strip {
            p.set_fill_style(blue);
            p.fill();
        } else {
            p.set_line_width(2.);
            p.set_stroke_style(WHITE);
            p.stroke();
        }
        label(p, t, x, y, r * 0.86, r * 1.8, WHITE);
    };
    disc(353., 51., 39., if four { "443" } else { "P149" });
    label(p, "금 정", 504., 50., 71., 183., ink);
    label(p, "Geumjeong   衿井", 471., 111., 29., 329., ink);
    for side in [-1., 1.] {
        let (id, ko, en, han) = NEIGHBORS[if (side > 0.) == four { i } else { 3 - i }];
        let x = 480. + side * 321.;
        disc(x + if four { -82. } else { 82. }, 60., 28., id);
        label(p, ko, x + 3., 58., 43., 102., ink);
        label(p, en, x + 3., 100., 20., 199., ink);
        if !han.is_empty() {
            label(p, han, x + 3., 127., 16., 118., ink);
        }
    }
    p.set_fill_style(GOLD);
    p.begin_path();
    p.move_to(if four { 891. } else { 69. }, 48.);
    p.line_to(if four { 927. } else { 33. }, 74.);
    p.line_to(if four { 891. } else { 69. }, 100.);
    p.fill();
    p.set_fill_style(if strip { blue } else { GOLD });
    p.fill_rect(0., if strip { 151. } else { 156. }, 960., if strip { 9. } else { 12. });
    if !strip {
        p.begin_path();
        p.move_to(if four { 948. } else { 12. }, 184.);
        p.line_to(if four { 970. } else { -10. }, 162.);
        p.line_to(if four { 948. } else { 12. }, 140.);
        p.fill();
    }
}
pub(super) fn signs(m: &mut Maker<'_>) -> [GeumjeongSign; 4] {
    let ids = [
        ["gj-left-0", "gj-right-0", "gj-name-0", "gj-header-0"],
        ["gj-left-1", "gj-right-1", "gj-name-1", "gj-header-1"],
        ["gj-left-2", "gj-right-2", "gj-name-2", "gj-header-2"],
        ["gj-left-3", "gj-right-3", "gj-name-3", "gj-header-3"],
    ];
    std::array::from_fn(|i| GeumjeongSign {
        left: m.make(ids[i][0], (832, 160), PLAIN, move |_, p| platform(p, i, -1.)),
        right: m.make(ids[i][1], (832, 160), PLAIN, move |_, p| platform(p, i, 1.)),
        name: m.make(ids[i][2], (960, 200), PLAIN, move |_, p| station(p, i, false)),
        header: m.make(ids[i][3], (960, 160), PLAIN, move |_, p| station(p, i, true)),
    })
}
