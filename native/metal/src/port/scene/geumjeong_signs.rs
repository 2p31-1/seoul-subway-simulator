//! Cross-platform transfer, src/scene/geumjeong-signs.ts.
use crate::canvas::Outline;
use crate::operators::{self, Operator, Slot};
use super::{hex, js, station_font, Align, Baseline, Font, Ink, Maker, Pen, SignKey, PLAIN};
#[derive(Clone, Copy, Debug)]
pub struct GeumjeongSign {
    pub left: SignKey,
    pub right: SignKey,
    pub name: SignKey,
    pub header: SignKey,
    pub local_led: SignKey,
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
/// Without train data only the local stop is known (photos 129 and 3800).
/// An express need not call there. No inferred terminal or departure time.
fn local_text(i: usize) -> [String; 3] {
    let line = if matches!(i, 0 | 3) { 4 } else { 1 };
    [
        format!("{line}호선  {}번 타는 곳", i + 1),
        format!("일반열차 다음 역  {}", NEIGHBORS[i].1),
        "열차 도착 정보 없음".into(),
    ]
}
fn local_led(p: &Pen, i: usize) {
    let [platform, next, status] = local_text(i);
    let lime = hex(0xc5ef52);
    p.set_fill_style(hex(0x1d1b19));
    p.fill_rect(0., 0., 640., 180.);
    label(p, &platform, 320., 30., 46., 588., lime);
    label(p, &next, 320., 90., 48., 588., hex(0xff992e));
    label(p, &status, 320., 150., 42., 588., lime);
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
fn header(p: &Pen, i: usize) {
    let four = i == 0 || i == 3;
    let blue = if four { hex(0x168ebc) } else { hex(0x224d96) };
    let ink = hex(0x1d2026);
    p.set_fill_style(hex(0xf7f6ef));
    p.fill_rect(0., 0., 960., 160.);
    let disc = |x: f64, y: f64, r: f64, t: &str| {
        p.begin_path();
        p.arc(x, y, r, 0., 2. * js::PI);
        p.set_fill_style(blue);
        p.fill();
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
    p.set_fill_style(blue);
    p.fill_rect(0., 151., 960., 9.);
}
/// The board over the track across the platform, laid out like those of `korail_boards`.
fn board(p: &Pen, i: usize) {
    let four = i == 0 || i == 3;
    let side = if four { 1. } else { -1. };
    let blue = hex(if four { 0x3aa3d6 } else { 0x1b4f9c });
    p.set_fill_style(hex(if four { 0x134a9f } else { 0x1b4f9c }));
    p.fill_rect(0., 0., 960., 320.);
    let disc = |x: f64, y: f64, r: f64, t: &str, tint: Ink| {
        p.begin_path();
        p.arc(x, y, r, 0., 2. * js::PI);
        p.set_fill_style(blue);
        p.fill();
        p.set_line_width(2.4);
        p.set_stroke_style(tint);
        p.stroke();
        label(p, t, x, y + 1., r * 0.82, r * 1.6, tint);
    };
    disc(318., 72., 38., if four { "443" } else { "P149" }, WHITE);
    label(p, "금  정", 486., 74., 92., 236., WHITE);
    label(p, "Geumjeong", 452., 160., 41., 232., WHITE);
    label(p, "衿井", 624., 160., 34., 96., WHITE);
    for o in [-1., 1.] {
        let ahead = o == side;
        let (id, ko, en, han) = NEIGHBORS[if ahead { i } else { 3 - i }];
        let x = 480. + o * 352.;
        let tint = if ahead { WHITE } else { hex(0x5f83bb) };
        disc(x, 64., 24., id, tint);
        label(p, ko, x, 116., 46., 166., tint);
        label(p, en, x - if han.is_empty() { 0. } else { 28. }, 160., 23., 112., tint);
        if !han.is_empty() {
            label(p, han, x + 58., 160., 20., 54., tint);
        }
    }
    p.save();
    p.translate(480., 207.);
    p.scale(side, 1.);
    p.set_fill_style(hex(0xf0b323));
    p.fill_path(&Outline::svg("M-456 0H456L412 48H384L406 17H-456Z"));
    p.restore();
    operators::word(p, Operator::Rail, Slot::WordOnDark, [396., 250., 168., 44.], WHITE);
}
pub(super) fn signs(m: &mut Maker<'_>) -> [GeumjeongSign; 4] {
    let ids = [
        ["gj-left-0", "gj-right-0", "gj-name-0", "gj-header-0", "gj-local-0"],
        ["gj-left-1", "gj-right-1", "gj-name-1", "gj-header-1", "gj-local-1"],
        ["gj-left-2", "gj-right-2", "gj-name-2", "gj-header-2", "gj-local-2"],
        ["gj-left-3", "gj-right-3", "gj-name-3", "gj-header-3", "gj-local-3"],
    ];
    std::array::from_fn(|i| GeumjeongSign {
        left: m.make(ids[i][0], (832, 160), PLAIN, move |_, p| platform(p, i, -1.)),
        right: m.make(ids[i][1], (832, 160), PLAIN, move |_, p| platform(p, i, 1.)),
        name: m.make(ids[i][2], (960, 320), PLAIN, move |_, p| board(p, i)),
        header: m.make(ids[i][3], (960, 160), PLAIN, move |_, p| header(p, i)),
        local_led: m.make(ids[i][4], (640, 180), 1.05, move |_, p| local_led(p, i)),
    })
}

#[test]
fn geumjeong_transfer_screens_give_only_the_local_stop_without_arrivals() {
    for (i, (line, stop)) in [(4, "범계"), (1, "명학"), (1, "군포"), (4, "산본")].into_iter().enumerate() {
        let [platform, next, status] = local_text(i);
        assert_eq!(platform, format!("{line}호선  {}번 타는 곳", i + 1));
        assert_eq!(next, format!("일반열차 다음 역  {stop}"));
        assert_eq!(status, "열차 도착 정보 없음");
    }
}
