//! src/train/passenger-art.ts: lettering and artwork of the displays and
//! posters in the cars.
use crate::canvas::*;
use crate::js;
use crate::lines::{Line, Network, Stop};
use crate::seoul::stock::{seoul_label, stock};

/// `stops[i]`, nothing when it is outside.
pub fn at<T>(list: &[T], i: f64) -> Option<&T> {
    if i >= 0. { list.get(i as usize) } else { None }
}
/// `findIndex`: -1 when there is none.
pub fn index_of<T>(list: &[T], found: impl FnMut(&T) -> bool) -> f64 {
    list.iter().position(found).map_or(-1., |i| i as f64)
}
/// The lines to change to at a stop.
pub fn links(stop: Option<&Stop>) -> &[String] {
    stop.and_then(|s| s.transfers.as_deref()).unwrap_or_default()
}
/// `stop?.en || other`
pub fn english<'a>(stop: Option<&'a Stop>, other: &'a str) -> &'a str {
    stop.map(|s| s.en.as_str()).filter(|s| !s.is_empty()).unwrap_or(other)
}
/// `Number(text)` of a station code or a car number.
pub fn number(text: &str) -> f64 {
    if text.is_empty() { 0. } else { text.parse().unwrap_or(f64::NAN) }
}
/// The line of a service: `code.slice(0, 2)`. Trains outside of Seoul have
/// codes of one letter.
pub fn line_of(code: &str) -> &str {
    code.get(..2).unwrap_or(code)
}
pub fn line_ink(id: &str) -> Option<Ink> {
    stock(id).map(|s| s.color)
}
/// `slice(from, from + n)`
pub fn window<T>(list: &[T], from: f64, n: f64) -> &[T] {
    let from = (from as usize).min(list.len());
    &list[from..(from + n as usize).min(list.len())]
}
/// The colour a line has in the network, which can be set apart from its badge.
pub fn route_ink(network: Option<&Network>, code: &str) -> Option<Ink> {
    route(network, code).map(|l| css(&l.color))
}
/// `network[code]`
pub fn route<'a>(network: Option<&'a Network>, code: &str) -> Option<&'a Line> {
    network?.iter().find(|l| l.code == code).map(|l| &**l)
}

pub const WHITE: Ink = css("#f9fbfa");
pub const INK: Ink = css("#101d31");
pub const YELLOW: Ink = css("#ffdc37");

pub fn rect(p: &Pen, x: f64, y: f64, w: f64, h: f64, color: Ink, r: f64) {
    p.set_fill_style(color);
    if r == 0. {
        p.fill_rect(x, y, w, h);
    } else {
        p.begin_path();
        p.round_rect(x, y, w, h, r);
        p.fill();
    }
}
const SEOUL: Stack = &["Seoul", "Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans KR", "sans-serif"];
const KORAIL: Stack = &["Korail", "Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans KR", "sans-serif"];
pub fn label(p: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, color: Ink, max: f64, weight: f64, metro: bool) {
    p.set_font(Font::new(if metro { SEOUL } else { KORAIL }, weight as u16, size));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(color);
    p.fill_text(s.as_ref(), x, y, max);
}
pub fn metro_label(p: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, color: Ink, max: f64, weight: f64) {
    label(p, s, x, y, size, color, max, weight, true);
}
pub fn dot(p: &Pen, x: f64, y: f64, r: f64, color: Ink) {
    p.set_fill_style(color);
    p.begin_path();
    p.arc(x, y, r, 0., 2. * js::PI);
    p.fill();
}
/// The time of day, as "오전 7:05" or "07:05".
pub fn local_time(seconds: f64, twelve_hour: bool) -> String {
    let (hour, minute) = ((seconds / 3600.).floor() % 24., (seconds / 60.).floor() % 60.);
    if twelve_hour {
        let half = if hour < 12. { "오전" } else { "오후" };
        format!("{half} {}:{minute:02}", js::or(hour % 12., 12.))
    } else {
        format!("{hour:02}:{minute:02}")
    }
}
pub fn path(p: &Pen, color: Ink, xy: &[f64]) {
    p.set_fill_style(color);
    p.begin_path();
    for at in xy.chunks_exact(2) {
        p.line_to(at[0], at[1]);
    }
    p.close_path();
    p.fill();
}
pub fn transfer_badge(p: &Pen, id: &str, x: f64, y: f64, r: f64) {
    let color = line_ink(id).unwrap_or(css("#2577a1"));
    dot(p, x, y, r, color);
    dot(p, x, y, r * 0.81, WHITE);
    label(p, seoul_label(id).short, x, y + 1., r * 1.33, color, r * 1.38, 700., false);
}
// Original illustrated posters. The same artwork can fill the printed
// frames or the media portion of a passenger display.
// https://itour.incheon.go.kr/thmtour/rcmdtour/detail.do?cotId=ITA21121017534194965
fn port_walk(p: &Pen) {
    let dark = css("#213239");
    let red = css("#b72925");
    let gold = css("#ffc95d");
    rect(p, 0., 0., 640., 360., css("#fff1d2"), 0.);
    dot(p, 511., 115., 104., css("#f8b645"));
    for x in [355., 427., 560., 632.] {
        rect(p, x - 8., 132., 16., 225., red, 0.);
        rect(p, x - 9., 296., 18., 32., gold, 0.);
        rect(p, x - 16., 317., 32., 43., dark, 0.);
    }
    for x in [389., 494., 598.] {
        let y = if x == 494. { 68. } else { 130. };
        let w = if x == 494. { 83. } else { 48. };
        rect(p, x - w + 4., y + 38., w * 2. - 8., 34., red, 0.);
        path(
            p,
            dark,
            &[
                x - w - 10.,
                y,
                x - w * 0.6,
                y + 13.,
                x - w * 0.43,
                y - 7.,
                x + w * 0.43,
                y - 7.,
                x + w * 0.6,
                y + 13.,
                x + w + 9.,
                y,
                x + w - 2.,
                y + 34.,
                x - w,
                y + 34.,
            ],
        );
        rect(p, x - w, y + 31., w * 2., 7., gold, 0.);
        for j in -3..=3 {
            let j = j as f64;
            dot(p, x + w * j / 4., y + 57., 4., gold);
        }
    }
    for x in [445., 542.] {
        rect(p, x, 141., 3., 111., red, 0.);
        dot(p, x, 180., 21., red);
        rect(p, x - 2., 161., 5., 38., gold, 0.);
    }
    rect(p, 462., 107., 64., 30., dark, 4.);
    label(p, "中 華 街", 494., 122., 16., gold, 58., 700., false);
    label(p, "I N C H E O N    •    C H I N A T O W N", 168., 50., 15., red, 263., 700., false);
    label(p, "인천역 앞", 149., 129., 59., dark, 258., 800., false);
    label(p, "차이나타운", 171., 202., 62., red, 297., 800., false);
    rect(p, 29., 247., 243., 43., dark, 20.);
    label(p, "1호선  ·  수인분당선", 151., 269., 24., WHITE, 202., 700., false);
}
// https://www.seoul.go.kr/festa/garden/y2026/introduce/location?pc=1
fn forest_walk(p: &Pen) {
    let dark = css("#0b4d41");
    rect(p, 0., 0., 640., 360., css("#f7f3df"), 0.);
    for i in 0..18 {
        let i = i as f64;
        let x = 310. + i * 29. % 374.;
        let y = 75. + i * 79. % 264.;
        rect(p, x - 3., y, 6., 360. - y, dark, 0.);
        dot(p, x, y, 48. + i % 3. * 8., [css("#f7ce56"), css("#58966d"), css("#b4cb75"), dark][(i % 4.) as usize]);
    }
    for x in [330., 475., 580.] {
        path(p, dark, &[x - 28., 208., x + 6., 229., x + 33., 201., x + 5., 237.]);
        rect(p, x, 216., 6., 145., dark, 0.);
    }
    rect(p, 24., 31., 95., 34., dark, 16.);
    label(p, "숲 산책", 71., 49., 18., WHITE, 76., 700., false);
    label(p, "서울숲", 139., 147., 82., dark, 228., 800., false);
    label(p, "S E O U L   F O R E S T", 135., 209., 19., dark, 218., 700., false);
    label(p, "수인분당선 서울숲역", 135., 280., 25., dark, 225., 700., false);
}
// Ttukseom access: https://hangang.seoul.go.kr/www/contents/656.do?mid=452
// Seokchon Lake: https://korean.visitseoul.net/jamsil/석촌호수-야경/KOP016328
fn waterside(p: &Pen, lake: bool) {
    let navy = css("#0d3753");
    let aqua = css("#059caa");
    rect(p, 0., 0., 640., 360., if lake { css("#f9dfdc") } else { css("#c4edee") }, 0.);
    rect(p, 0., 248., 640., 112., aqua, 0.);
    dot(p, 509., 112., 85., if lake { css("#f39282") } else { css("#ffd372") });
    if lake {
        path(p, navy, &[435., 233., 452., 99., 466., 16., 484., 13., 498., 118., 505., 234.]);
        path(p, css("#6092a7"), &[464., 235., 473., 14., 484., 13., 493., 125., 496., 235.]);
        for j in 0..13 {
            let j = j as f64;
            rect(p, 459. - j * 1.5, 43. + j * 15., 28. + j * 2.5, 1., css("#eaf0e8"), 0.);
        }
        for i in 0..29 {
            let i = i as f64;
            dot(p, i * 25., 243., 9. + i * 7. % 18., if i % 4. != 0. { navy } else { css("#297f79") });
        }
        label(p, "석촌호수", 185., 111., 78., navy, 310., 850., false);
        label(p, "S E O K C H O N    L A K E", 172., 47., 18., navy, 286., 700., false);
        label(p, "2·8호선  잠실역 2번 출구", 178., 187., 26., navy, 293., 700., false);
    } else {
        rect(p, 332., 166., 308., 17., navy, 0.);
        for i in 0..5 {
            let i = i as f64;
            let x = 361. + 68. * i;
            rect(p, x, 183., 13., 74., navy, 0.);
            rect(p, x - 5., 181., 23., 15., navy, 0.);
        }
        rect(p, 343., 131., 288., 27., WHITE, 9.);
        for i in 0..16 {
            let i = i as f64;
            rect(p, 351. + 17. * i, 136., 12., 12., navy, 0.);
        }
        rect(p, 343., 152., 288., 4., css("#828c35"), 0.);
        path(p, css("#7ab460"), &[0., 273., 175., 231., 390., 188., 438., 249., 222., 281., 0., 300.]);
        label(p, "뚝섬한강공원", 183., 109., 56., navy, 309., 850., false);
        label(p, "T T U K S E O M    •    H A N G A N G", 184., 49., 14., navy, 301., 700., false);
        label(p, "7호선  자양역 3번 출구", 155., 171., 25., navy, 252., 700., false);
    }
    for i in 0..42 {
        let i = i as f64;
        rect(
            p,
            i * 119. % 648.,
            264. + i * 53. % 94.,
            7. + i % 27.,
            2.,
            if i % 3. != 0. { css("#55c6cc") } else { css("#f9c9ba") },
            0.,
        );
    }
}
pub fn campaign(p: &Pen, variant: f64, w: f64, h: f64) {
    p.save();
    p.scale(w / 640., h / 360.);
    p.begin_path();
    p.rect(0., 0., 640., 360.);
    p.clip();
    match (variant % 8.) as i32 {
        4 => {
            port_walk(p);
        }
        5 => {
            forest_walk(p);
        }
        6 => {
            waterside(p, false);
        }
        7 => {
            waterside(p, true);
        }
        0 => {
            let mut sky = Gradient::linear(0., 0., 0., 285.);
            sky.add_color_stop(0., css("#628dda"));
            sky.add_color_stop(0.55, css("#f3a9a0"));
            sky.add_color_stop(1., css("#ffdda2"));
            p.set_fill_style(&sky);
            p.fill_rect(0., 0., 640., 360.);
            dot(p, 482., 160., 83., css("#fff4bc"));
            path(p, css("#97678c"), &[152., 247., 330., 186., 412., 197., 540., 123., 610., 144., 640., 118., 640., 256.]);
            for i in 0..43 {
                let i = i as f64;
                rect(p, i * 16., 235. - i * 137. % 49., 15., 73., css("#5b5883"), 0.);
            }
            rect(p, 523., 50., 5., 105., css("#414574"), 0.);
            rect(p, 517., 78., 17., 21., css("#414574"), 0.);
            rect(p, 516., 75., 19., 5., WHITE, 0.);
            rect(p, 0., 239., 640., 121., css("#4266a1"), 0.);
            for i in 0..58 {
                let i = i as f64;
                rect(
                    p,
                    i * 149. % 640.,
                    242. + i * 59. % 118.,
                    13. + i % 48.,
                    3.,
                    if i % 4. != 0. { css("#919abb") } else { css("#ffcb92") },
                    0.,
                );
            }
            for i in -1..6 {
                let i = i as f64;
                let x = i * 132.;
                rect(p, x, 252., 14., 52., css("#242c51"), 0.);
                for j in 0..8 {
                    let j = j as f64;
                    let a = js::sin(j * js::PI / 8.) * 42.;
                    let b = js::sin((j + 1.) * js::PI / 8.) * 42.;
                    path(
                        p,
                        css("#432f61"),
                        &[
                            x + j * 17.,
                            255. - a,
                            x + (j + 1.) * 17.,
                            255. - b,
                            x + (j + 1.) * 17.,
                            262. - b,
                            x + j * 17.,
                            262. - a,
                        ],
                    );
                    rect(p, x + j * 17., 255. - a, 3., a, css("#432f61"), 0.);
                }
            }
            rect(p, 0., 253., 640., 10., css("#222447"), 0.);
            label(p, "노을 따라 한강 산책", 235., 112., 53., css("#322755"), 420., 800., false);
            label(p, "이촌한강공원  ·  이촌역 4번 출구", 223., 168., 25., css("#3c3055"), 403., 700., false);
            label(p, "S E O U L    R I V E R S I D E", 176., 47., 18., WHITE, 620., 700., false);
        }
        1 => {
            rect(p, 0., 0., 640., 360., css("#fcedc5"), 0.);
            for i in 0..3 {
                let i = i as f64;
                let x = 390. + i * 93.;
                rect(p, x, 50., 84., 240., [css("#da4638"), css("#234591"), css("#028372")][i as usize], 0.);
                for j in 0..4 {
                    let j = j as f64;
                    dot(p, x + 42., 83. + 56. * j, 28., [css("#fee084"), css("#ff9980"), css("#9ae2bd")][i as usize]);
                }
            }
            rect(p, 30., 45., 100., 35., css("#dd4b33"), 17.);
            label(p, "기획 전시", 80., 64., 19., WHITE, 620., 700., false);
            label(p, "도시의", 151., 141., 72., INK, 270., 850., false);
            label(p, "색과 리듬", 202., 219., 76., INK, 345., 850., false);
            label(p, "서울의 일상을 담은 그래픽 포스터전", 201., 287., 21., INK, 350., 700., false);
            label(p, "C O L O R   &   R H Y T H M", 509., 318., 16., INK, 620., 700., false);
        }
        2 => {
            rect(p, 0., 0., 640., 360., css("#def3eb"), 0.);
            dot(p, 540., 170., 205., css("#7fd5cc"));
            for i in 0..4 {
                let i = i as f64;
                let x = 405. + 71. * i;
                let y = 190. + i % 2. * 41.;
                rect(p, x - 5., y, 10., 100., css("#375248"), 0.);
                dot(p, x, y - 51., 62., if i % 2. != 0. { css("#299477") } else { css("#128267") });
                dot(p, x - 16., y - 91., 34., css("#6abb81"));
            }
            path(p, css("#82bd66"), &[0., 308., 499., 260., 640., 282., 640., 360., 0., 360.]);
            path(p, css("#ffefd3"), &[308., 360., 561., 276., 502., 324., 486., 360.]);
            label(p, "주말엔 전철 여행", 152., 70., 27., css("#09776c"), 620., 700., false);
            label(p, "서울숲에서", 207., 146., 68., css("#103f38"), 365., 850., false);
            label(p, "잠시, 쉼", 163., 218., 68., css("#103f38"), 620., 700., false);
            label(p, "수인분당선  서울숲역  3번 출구", 205., 271., 24., css("#185648"), 355., 700., false);
        }
        _ => {
            rect(p, 0., 0., 640., 360., css("#094985"), 0.);
            rect(p, 35., 44., 139., 41., css("#c2ebff"), 24.);
            label(p, "지하철 에티켓", 104., 66., 20., css("#0a4975"), 620., 700., false);
            label(p, "내리는 분이", 207., 149., 62., WHITE, 353., 700., false);
            label(p, "먼저예요!", 187., 222., 69., YELLOW, 318., 700., false);
            label(p, "출입문 양쪽에서 기다려 주세요", 205., 301., 25., WHITE, 620., 700., false);
            rect(p, 413., 50., 175., 259., WHITE, 28.);
            rect(p, 432., 71., 137., 244., css("#9cdaf7"), 9.);
            rect(p, 491., 181., 20., 113., css("#144879"), 0.);
            path(p, css("#144879"), &[454., 246., 548., 246., 501., 302.]);
            dot(p, 501., 126., 24., css("#144879"));
            rect(p, 468., 157., 66., 67., css("#144879"), 22.);
        }
    }
    p.restore();
}
