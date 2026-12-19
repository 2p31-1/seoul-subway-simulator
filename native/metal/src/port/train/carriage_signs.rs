//! src/train/carriage-signs.ts
use super::printing::{A, AIRPORT_LABELS, Region, draw};
use crate::canvas::*;
use crate::js;

// The end-wall accessibility strip, maternity badge and floor vinyl are
// different prints. Photos: https://news.seoul.go.kr/traffic/archives/27958
// https://mediahub.seoul.go.kr/archives/894957 and /archives/2003699.
// 7119 has two separate prohibition discs on the sliding leaves. All
// symbols below are drawn in the print atlas, without system emoji.

const DARK: Ink = css("#222827");
const WHITE: Ink = css("#fafaf7");
const RED: Ink = css("#b82228");
const PINK: Ink = css("#cf3476");

const KORAIL: Stack = &["Korail", "Seoul", "Apple SD Gothic Neo", "Noto Sans KR", "sans-serif"];
fn label(p: &Pen, msg: impl AsRef<str>, x: f64, y: f64, size: f64, fill: Ink, width: f64, weight: f64) {
    p.set_fill_style(fill);
    p.set_font(Font::new(KORAIL, weight as u16, size));
    p.fill_text(msg.as_ref(), x, y, width);
}
fn box_(p: &Pen, x: f64, y: f64, w: f64, h: f64, fill: Ink, r: f64) {
    p.set_fill_style(fill);
    if r == 0. {
        p.fill_rect(x, y, w, h);
        return;
    }
    p.begin_path();
    p.round_rect(x, y, w, h, r);
    p.fill();
}
fn dot(p: &Pen, x: f64, y: f64, r: f64, fill: Ink) {
    p.set_fill_style(fill);
    p.begin_path();
    p.arc(x, y, r, 0., js::PI * 2.);
    p.fill();
}
fn stroke(p: &Pen, fill: Ink, w: f64, xy: &[f64]) {
    p.set_stroke_style(fill);
    p.set_line_width(w);
    p.set_line_cap(Cap::Round);
    p.set_line_join(Join::Round);
    p.begin_path();
    p.move_to(xy[0], xy[1]);
    for at in xy[2..].chunks_exact(2) {
        p.line_to(at[0], at[1]);
    }
    p.stroke();
}
fn arc(p: &Pen, x: f64, y: f64, r: f64, a: f64, b: f64, w: f64, tint: Ink) {
    p.set_line_width(w);
    p.set_stroke_style(tint);
    p.begin_path();
    p.arc(x, y, r, a, b);
    p.stroke();
}
fn prohibition(p: &Pen, lean: bool) {
    dot(p, 100., 100., 96., RED);
    dot(p, 100., 100., 84., WHITE);
    if lean {
        stroke(p, DARK, 7., &[139., 39., 139., 160.]);
        dot(p, 108., 57., 13., DARK);
        stroke(p, DARK, 19., &[112., 81., 88., 115.]);
        stroke(p, DARK, 12., &[116., 83., 119., 108., 129., 116.]);
        stroke(p, DARK, 12., &[92., 112., 89., 151., 70., 154.]);
        stroke(p, DARK, 12., &[88., 113., 60., 127., 51., 151.]);
    } else {
        box_(p, 72., 73., 65., 68., DARK, 22.);
        box_(p, 91., 121., 40., 42., DARK, 4.);
        for i in 0..4 {
            let i = i as f64;
            let x = 79. + i * 17.;
            stroke(p, DARK, 13., &[x, 90., x + (i - 1.) * 2., [51., 36., 44., 61.][i as usize]]);
        }
        stroke(p, DARK, 16., &[91., 123., 53., 90.]);
    }
    stroke(p, RED, 13., &[36., 36., 164., 164.]);
}
// 100 × 100 pictograms. Each is usable on the wall strip and the AREX
// car-by-car facilities diagram without fonts or web image requests.
fn person(p: &Pen, kind: f64) {
    if kind == 4. {
        arc(p, 42., 65., 25., 0.18, 4.41, 7., WHITE);
        dot(p, 40., 16., 8., WHITE);
        stroke(p, WHITE, 8., &[41., 30., 44., 54., 67., 54., 77., 75., 85., 72.]);
        stroke(p, WHITE, 6., &[41., 41., 61., 41.]);
        return;
    }
    // Seat, head and torso.
    stroke(p, WHITE, 5., &[20., 39., 20., 71., 51., 71.]);
    dot(p, 38., 16., 8., WHITE);
    stroke(p, WHITE, 15., &[36., 32., 35., 58.]);
    stroke(p, WHITE, 10., &[36., 60., 60., 60., 60., 88.]);
    if kind == 0. {
        stroke(p, WHITE, 7., &[37., 34., 54., 46., 69., 43.]);
        stroke(p, WHITE, 4., &[68., 43., 77., 43., 77., 92.]);
    } else if kind == 1. {
        stroke(p, WHITE, 7., &[37., 33., 49., 43., 57., 31.]);
        stroke(p, WHITE, 6., &[58., 60., 75., 79.]);
        stroke(p, WHITE, 4., &[74., 30., 81., 90.]);
        stroke(p, WHITE, 5., &[67., 31., 82., 29.]);
    } else if kind == 2. {
        dot(p, 62., 27., 6.5, WHITE);
        stroke(p, WHITE, 7., &[38., 39., 52., 49., 66., 40.]);
        stroke(p, WHITE, 7., &[59., 39., 55., 48., 72., 56.]);
    } else {
        dot(p, 47., 47., 13., WHITE);
        stroke(p, WHITE, 6., &[35., 32., 46., 40.]);
    }
}
// https://commons.wikimedia.org/wiki/File:Designated_seats_for_pregnant_women_of_Seoul_Metro_Line_1_in_2018.jpg
// https://centers.ibs.re.kr/img/living_en/transport/subway-preg-sign-seoul-blue-sm.jpg
fn maternity(p: &Pen) {
    for y in js::upto(0., 372., 13.) {
        for x in js::upto(y % 2. * 9., 372., 18.) {
            dot(p, x, y - 4., 1.1, css("#be8c9e"));
            stroke(p, css("#be8c9e"), 1.3, &[x, y + 5., x, y - 1., x + 2., y - 1.]);
            arc(p, x + 2., y + 0.5, 1.5, -js::PI / 2., js::PI / 2., 1.3, css("#be8c9e"));
        }
    }
    dot(p, 186., 157., 123., css("#f5dce2"));
    p.save();
    p.begin_path();
    p.arc(186., 157., 119., 0., 2. * js::PI);
    p.clip();
    let pink_checks =
        [css("#c73470"), css("#d95a92"), css("#cd4d8c"), css("#c23874"), css("#e5669a"), css("#b52464"), css("#bd3577")];
    for y in 0..5 {
        let y = y as f64;
        for x in 0..5 {
            let x = x as f64;
            box_(p, 66. + x * 48., 37. + y * 48., 49., 49., pink_checks[((3. * x + 2. * y) % 7.) as usize], 0.);
        }
    }
    p.restore();
    let words = "내일의 주인공을 맞이하는 핑크카펫";
    for (i, s) in words.chars().enumerate() {
        let i = i as f64;
        p.save();
        p.translate(186., 157.);
        p.rotate(-1.21 + i * 2.42 / (js::length(words) as f64 - 1.));
        label(p, s.to_string(), 0., -101., 12.6, WHITE, 12., 720.);
        p.restore();
    }
    box_(p, 51., 199., 234., 39., css("#ae1750"), 16.);
    dot(p, 61., 226., 12., css("#ae1750"));
    arc(p, 61., 226., 7., 0., 1.77 * js::PI, 2.5, css("#f7bbd9"));
    arc(p, 176., 92., 12., 0., 2. * js::PI, 7., WHITE);
    stroke(p, WHITE, 8., &[150., 112., 134., 130., 150., 147.]);
    stroke(p, WHITE, 9., &[176., 194., 176., 118., 195., 118.]);
    arc(p, 195., 138., 20., -js::PI / 2., js::PI / 2., 9., WHITE);
    stroke(p, WHITE, 9., &[195., 158., 176., 158.]);
    label(p, "임산부 배려석", 177., 218., 18., WHITE, 194., 720.);
    dot(p, 285., 183., 26., WHITE);
    label(p, "♥", 285., 185., 25., PINK, 920., 720.);
}
fn passenger_call(p: &Pen) {
    box_(p, 2., 2., 220., 89., RED, 0.);
    label(p, "비상통화장치", 112., 32., 33., WHITE, 206., 720.);
    label(p, "EMERGENCY CALL", 112., 68., 20., WHITE, 205., 720.);
    box_(p, 8., 99., 88., 158., RED, 6.);
    stroke(p, WHITE, 19., &[43., 140., 38., 157., 45., 181., 65., 199.]);
    stroke(p, WHITE, 24., &[38., 137., 48., 133.]);
    stroke(p, WHITE, 24., &[66., 199., 72., 192.]);
    label(p, "SOS", 52., 232., 26., WHITE, 920., 720.);
    label(p, "승무원", 158., 125., 24., DARK, 103., 720.);
    label(p, "통화용", 158., 158., 24., DARK, 103., 720.);
    label(p, "Intercom", 158., 200., 18., DARK, 106., 720.);
    label(p, "비상시 사용", 112., 287., 27., RED, 201., 720.);
}
// Printed over the right-hand leaf of 9523, door 8. See the Sapyeong
// sequence at https://www.youtube.com/watch?v=YK4iWpAFJ-Y&t=59s
pub fn line_nine_door(p: &Pen, number: &str, door: f64) {
    label(p, "이 위치는", 45., 20., 16., DARK, 72., 550.);
    label(p, number, 115., 18., 26., DARK, 65., 690.);
    label(p, "호", 157., 20., 16., DARK, 16., 720.);
    label(p, js::string(door), 177., 18., 26., DARK, 18., 690.);
    label(p, "번 출입문입니다.", 244., 20., 16., DARK, 111., 550.);
    stroke(p, css("#8c9091"), 1.3, &[156., 41., 156., 73.]);
    label(p, "고객지원센터", 77., 48., 13., DARK, 136., 510.);
    label(p, "(TEL) 02-2656-0009", 77., 68., 14., DARK, 140., 580.);
    label(p, "문자서비스", 235., 48., 13., DARK, 134., 510.);
    label(p, "(SMS) 1544-4009", 235., 68., 14., DARK, 137., 580.);
    dot(p, 128., 91., 7., css("#1e2b44"));
    label(p, "9", 128., 91., 11., WHITE, 920., 720.);
    label(p, "METRO9", 165., 91., 11., css("#1e2b44"), 53., 800.);
}
fn equipment(p: &Pen, n: f64, x: f64, y: f64, s: f64) {
    let colors = [css("#aa2126"), css("#aa2126"), css("#b72869"), css("#183972"), css("#242326"), css("#203b6b"), css("#b92328")];
    p.save();
    p.translate(x, y);
    p.scale(s / 100., s / 100.);
    box_(p, 0., 0., 100., 100., colors[n as usize], 7.);
    if n == 0. {
        box_(p, 42., 33., 28., 55., WHITE, 6.);
        stroke(p, WHITE, 7., &[56., 37., 56., 20., 73., 23.]);
        stroke(p, WHITE, 6., &[57., 20., 43., 21., 28., 40., 25., 68.]);
    } else if n == 1. {
        stroke(p, WHITE, 17., &[37., 22., 34., 37., 45., 52., 60., 59.]);
        label(p, "SOS", 50., 80., 24., WHITE, 920., 720.);
    } else if n == 2. || n == 3. || n == 4. {
        person(
            p,
            if n == 2. {
                3.
            } else if n == 3. {
                4.
            } else {
                0.
            },
        );
    } else if n == 5. {
        box_(p, 24., 34., 52., 45., WHITE, 7.);
        stroke(p, WHITE, 5., &[42., 35., 42., 20., 58., 20., 58., 35.]);
        for x in [39., 51., 63.] {
            stroke(p, colors[n as usize], 4., &[x, 42., x, 71.]);
        }
        for x in [33., 67.] {
            dot(p, x, 84., 4., WHITE);
        }
    } else {
        for x in [32., 68.] {
            stroke(p, WHITE, 7., &[x, 16., x, 85.]);
        }
        for y in [28., 49., 70.] {
            stroke(p, WHITE, 6., &[32., y, 68., y]);
        }
    }
    p.restore();
}
// 223 set: the car sequence skips 5 and 6. See the passenger's photo
// of the end-wall diagram at https://wmiraew.tistory.com/374
fn airport_facilities(p: &Pen) {
    let navy = css("#162343");
    let blue = css("#185395");
    box_(p, 3., 3., 634., 314., navy, 0.);
    box_(p, 6., 6., 628., 308., WHITE, 0.);
    box_(p, 9., 9., 622., 44., navy, 0.);
    label(p, "열차 내 객실정보 안내", 320., 31., 27., WHITE, 920., 720.);
    let numbers = [1., 2., 3., 4., 7., 8.];
    for (i, n) in numbers.into_iter().enumerate() {
        let i = i as f64;
        let x = 14. + 102. * i;
        label(p, &format!("{}호차", n), x + 51., 68., 16., navy, 920., 720.);
        let end = i == 0. || i == 5.;
        if end || i == 3. {
            box_(p, x + 28., 76., 48., 7., css("#6389b1"), 3.);
        }
        p.set_fill_style(blue);
        p.begin_path();
        p.round_rect(x, 81., 102., 22., [if i == 0. { 16. } else { 2. }, if i == 5. { 16. } else { 2. }, 1., 1.]);
        p.fill();
        box_(p, x + 1., 92., 100., 11., css("#8bafcf"), 0.);
        box_(p, x + 2., 101., 98., 2., blue, 0.);
        for w in 0..4 {
            let w = w as f64;
            let u = x + 11. + 25. * w;
            for d in [0., 4.] {
                box_(p, u + d, 89., 4., 12., blue, 0.);
                box_(p, u + d + 1., 90., 2., 9., WHITE, 0.);
            }
            if w < 3. {
                box_(p, u + 11., 89., 11., 7., css("#b7d2e3"), 1.);
            }
        }
        if i != 5. {
            box_(p, x + 101., 108., 1., 135., css("#63717b"), 0.);
        }
        for side in [0., 1.] {
            let end = i * 2. + side;
            let mut items = vec![0., 1., 2.];
            if end > 0. && end < 11. {
                items.extend([if side == 1. || end == 10. { 3. } else { 5. }, 4.]);
            }
            if [3., 5., 7., 9.].contains(&end) {
                items.push(6.);
            }
            for (r, id) in items.into_iter().enumerate() {
                let r = r as f64;
                equipment(p, id, x + 7. + side * 68., 108. + 22. * r, 20.);
            }
        }
    }
    box_(p, 321., 245., 100., 22., css("#2585a2"), 0.);
    label(p, "«   약냉방차   »", 371., 256., 13., WHITE, 920., 720.);
    let items = ["소화기", "비상통화장치", "임산부 배려석", "휠체어석", "교통약자석", "짐 보관대", "비상사다리"];
    for (i, n) in [0., 1., 6., 4., 2., 3., 5.].into_iter().enumerate() {
        let i = i as f64;
        let x = 27. + i * 84.;
        equipment(p, n, x, 281., 19.);
        label(p, items[n as usize], x + 49., 291., 11., DARK, 58., 720.);
    }
}
// Right side of the gangway in car 2823. The small cabinet and maker
// plaques occupy the space between the printed map and the end plate.
fn airport_end(p: &Pen) {
    let sign = |region: Region, bg: Ink, paint: &dyn Fn(f64, f64)| draw(p, region, bg, paint);
    let a = AIRPORT_LABELS;
    let navy = css("#192c63");
    let burgundy = css("#81182a");
    let cream = css("#eee4b1");
    sign(a.maker, css("#c8c9c7"), &|_, _| {
        box_(p, 0., 82., 222., 11., css("#ece7d3"), 0.);
        label(p, "2024", 32., 18., 12., WHITE, 920., 720.);
        label(p, "HYUNDAI", 124., 34., 16., navy, 82., 720.);
        label(p, "Rotem", 147., 64., 33., navy, 107., 830.);
        stroke(p, burgundy, 4., &[139., 44., 146., 40.]);
    });
    sign(a.cctv, WHITE, &|_, _| {
        box_(p, 0., 0., 281., 39., navy, 0.);
        label(p, "CCTV 설치안내", 143., 14., 16., WHITE, 920., 720.);
        label(p, "CCTV Camera", 143., 29., 10., WHITE, 920., 720.);
        let rows = [
            ["목  적", "고객 안전 · 질서 유지"],
            ["촬영시간", "24시간 연속 촬영"],
            ["촬영범위", "전동차 내부"],
            ["관리주체", "공항철도"],
        ];
        for (i, [key, value]) in rows.into_iter().enumerate() {
            let i = i as f64;
            let y = 41. + i * 33.;
            stroke(p, navy, 1., &[4., y, 277., y]);
            label(p, key, 46., y + 17., 15., DARK, 76., 720.);
            label(p, value, 182., y + 17., 15., DARK, 176., 560.);
        }
        stroke(p, navy, 1., &[88., 36., 88., 172.]);
        stroke(p, navy, 3., &[4., 36., 4., 172., 277., 172., 277., 36.]);
    });
    sign(a.controller, css("#e9ebea"), &|_, _| {
        stroke(p, DARK, 3., &[6., 6., 216., 6., 216., 112., 6., 112., 6., 6.]);
        label(p, "제어기 배전반", 111., 40., 27., DARK, 184., 720.);
        label(p, "(CC, AMP)", 111., 81., 23., DARK, 185., 720.);
    });
    sign(a.panto, css("#e4e3c5"), &|_, _| label(p, "PANTO", 92., 35., 43., DARK, 161., 720.));
    for (i, id) in [a.intercom, a.extinguisher].into_iter().enumerate() {
        let i = i as f64;
        sign(id, cream, &|w, h| {
            box_(p, w * 0.6, 3., w * 0.4, h - 6., burgundy, 0.);
            label(p, if i != 0. { "소화기 사용법" } else { "비상인터폰 사용법" }, w * 0.3, 28., 24., DARK, w * 0.55, 720.);
            label(p, if i != 0. { "Fire extinguisher" } else { "Emergency interphone" }, w * 0.3, 60., 13., DARK, w * 0.55, 720.);
            stroke(p, DARK, 2., &[3., 80., w * 0.6, 80.]);
            equipment(p, if i != 0. { 0. } else { 1. }, w * 0.63, 38., w * 0.34);
            label(p, if i != 0. { "소화기" } else { "비상통화" }, w * 0.8, 184., 26., WHITE, w * 0.35, 720.);
            for (j, n) in (if i != 0. { ["소화기", "보관 위치"] } else { ["통화 버튼", "승무원 통화"] }).into_iter().enumerate()
            {
                let j = j as f64;
                let y = 118. + j * 77.;
                label(p, n, 56., y - 10., 15., DARK, 94., 720.);
                label(
                    p,
                    (if i != 0. { ["Extinguisher", "Location"] } else { ["Call button", "Intercom"] })[j as usize],
                    56.,
                    y + 11.,
                    11.,
                    DARK,
                    91.,
                    720.,
                );
                if i != 0. {
                    equipment(p, 0., 113., y - 23., 44.);
                } else if j == 0. {
                    dot(p, 131., y - 8., 16., burgundy);
                    stroke(p, DARK, 9., &[131., y - 4., 131., y + 19.]);
                    box_(p, 126., y + 6., 29., 22., DARK, 6.);
                } else {
                    for k in 0..9 {
                        let k = k as f64;
                        dot(p, 117. + k % 3. * 5., y + js::floor(k / 3.) * 5., 1.8, DARK);
                    }
                    for r in [9., 15., 21.] {
                        arc(p, 131., y + 5., r, -0.8, 0.8, 2.5, burgundy);
                    }
                }
            }
        });
    }
    sign(a.priority_floor, css("#211f1e"), &|_, _| {
        for (i, icon) in [1., 0., 3., 2.].into_iter().enumerate() {
            let i = i as f64;
            p.save();
            p.translate(5. + i % 2. * 77., 7. + js::floor(i / 2.) * 78.);
            p.scale(0.76, 0.76);
            person(p, icon);
            p.restore();
        }
        label(p, "교통약자석", 81., 179., 24., WHITE, 147., 720.);
        label(p, "Priority Seat", 81., 205., 18., WHITE, 147., 720.);
        label(p, "優先席     优先座位", 81., 226., 12., WHITE, 142., 720.);
    });
}
pub fn passenger_signs(p: &Pen, code: &str) {
    let a = A;
    let airport = code == "Ke";
    let five = code == "K5";
    let sign = |region: Region, bg: Ink, paint: &dyn Fn(f64, f64)| draw(p, region, bg, paint);
    sign(a.doornote, css("#c5c5c3"), &|w, h| {
        p.scale(w / 200., h / 200.);
        prohibition(p, false);
    });
    sign(a.lean, css("#c5c5c3"), &|w, h| {
        p.scale(w / 200., h / 200.);
        prohibition(p, true);
    });
    sign(a.korail, css("#e4e4e0"), &|w, h| {
        p.translate(w / 2., h / 2.);
        p.scale(w / 640., h / 154.);
        p.transform(1., 0., -0.18, 1., 0., 0.);
        label(p, "KORAIL", 0., 4., 139., css("#174796"), 626., 870.);
        p.save();
        p.scale(1.28, 1.);
        arc(p, -92., 0., 49., 0., js::PI * 2., 5., css("#e6ebee"));
        p.restore();
    });
    sign(a.access_bar, css("#333733"), &|w, h| {
        p.scale(w / 972., h / 216.);
        for i in 0..4 {
            let i = i as f64;
            p.save();
            p.translate(40. + i * 243., 9.);
            p.scale(1.94, 1.94);
            person(p, i);
            p.restore();
        }
        box_(p, 0., 213., 972., 3., css("#454947"), 0.);
    });
    sign(a.access, css("#2a3131"), &|_, _| {
        p.save();
        p.translate(9., 21.);
        p.scale(1.45, 1.45);
        person(p, 4.);
        p.restore();
        label(p, "교통약자석", 255., 75., 45., WHITE, 214., 720.);
        label(p, "Priority Seats", 255., 127., 25., WHITE, 208., 720.);
    });
    let metro = matches!(code, "K2" | "K3" | "K4" | "K5" | "K6" | "K7" | "K8");
    sign(a.maternity, if metro { css("#ead6d8") } else { css("#d6d6d2") }, &|w, h| {
        p.scale(w / 372., h / 372.);
        maternity(p);
    });
    sign(a.maternity_floor, if airport { css("#c52e5d") } else { css("#da337e") }, &|w, h| {
        p.scale(w / 372., h / 372.);
        let lines: &[&str] = if metro {
            &["핑크카펫,", "내일의 주인공을 위한", "자리입니다."]
        } else {
            &["이 자리는", "임산부를 위한", "자리입니다.", "양보해 주세요!"]
        };
        for (i, s) in lines.iter().enumerate() {
            let i = i as f64;
            label(p, s, 186., 87. + 46. * i, if metro { 33. } else { 35. }, WHITE, 335., 720.);
        }
    });
    if five {
        sign(a.ad[5], css("#ead6d8"), &|w, h| {
            p.scale(w / 372., h / 372.);
            maternity(p);
        });
    }
    if airport {
        sign(a.airport_chart, WHITE, &|w, h| {
            p.scale(w / 640., h / 320.);
            airport_facilities(p);
        });
        airport_end(p);
    }
    sign(a.call, WHITE, &|_, _| passenger_call(p));
    sign(a.staff, css("#e7e8e6"), &|_, _| {
        label(p, "운 전 실", 256., 84., 84., DARK, 412., 720.);
        label(p, "Crew only", 256., 186., 49., DARK, 430., 720.);
    });
    sign(a.door_label, WHITE, &|w, _| {
        box_(p, 0., 0., w, 73., RED, 0.);
        label(p, "출입문 주의", 212., 38., 48., WHITE, 920., 720.);
        label(p, "문에 기대지 마세요", 212., 119., 39., DARK, 396., 720.);
        label(p, "Do not lean on doors", 212., 182., 27., DARK, 395., 570.);
    });
    sign(a.caution, css("#f3d338"), &|_, _| {
        for (i, s) in "손끼임주의".chars().enumerate() {
            let i = i as f64;
            label(p, s.to_string(), 32., 42. + i * 59., 42., DARK, 54., 720.);
        }
    });
    sign(a.label, WHITE, &|w, _| {
        box_(p, 2., 2., w - 4., 45., css("#26364b"), 0.);
        label(p, "객실 이용 안내", 240., 23., 29., WHITE, 920., 720.);
        for i in 0..4 {
            let i = i as f64;
            equipment(p, [0., 1., 2., 3.][i as usize], 30. + i * 119., 64., 64.);
        }
        for (i, s) in ["소화기", "비상통화", "임산부석", "휠체어석"].into_iter().enumerate() {
            let i = i as f64;
            label(p, s, 62. + i * 119., 153., 19., DARK, 98., 720.);
        }
    });
}
