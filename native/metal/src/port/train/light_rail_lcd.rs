//! src/train/light-rail-lcd.ts
use super::passenger_art::*;
use super::printing::StopLabel;
use crate::canvas::*;
use crate::js;
use crate::scene::sign_readings::readings;
use crate::seoul::stock::seoul_label;

/// What the simulation tells the displays.
pub struct Feed<'a> {
    pub stops: &'a [StopLabel],
    pub line_stops: &'a [StopLabel],
    pub i: f64,
    pub next: &'a str,
    pub destination: &'a str,
    pub side: f64,
    pub arriving: bool,
    pub page: f64,
    pub ad: f64,
    pub now: Option<f64>,
    pub speed: f64,
    pub remaining: f64,
    pub vehicle: &'a str,
}
const RED: Ink = css("#ff3039");
const GOLD: Ink = css("#bd9535");

fn destination_name<'a>(f: &Feed<'a>) -> &'a str {
    english(f.stops.iter().find(|s| s.name == f.destination), f.destination)
}
// Tap-seok (vAx_dks79_Y) has one RED line. EverLine has two,
// left aligned, as on the approach to Dongbaek (y2zzqXJeXcI).
fn led(p: &Pen, f: &Feed, ever: bool) {
    let en = f.page % 2. == 1.;
    let stop = at(f.stops, f.i);
    let name = if en { english(stop, f.next) } else { f.next };
    rect(p, 0., 0., 1280., 360., css("#131417"), 0.);
    if ever {
        let header = if en {
            if f.arriving { "This station is" } else { "Next station is" }
        } else if f.arriving {
            "이번 역은"
        } else {
            "다음 역은"
        };
        let message = if en { name.to_owned() } else { format!("{name}역 입니다") };
        for (k, s) in [header, &*message].into_iter().enumerate() {
            let k = k as f64;
            let width = js::min(1180., js::length(s) as f64 * (if en { 65. } else { 119. }));
            label(p, s, 42. + width / 2., 99. + k * 165., 139., RED, width, 600., false);
        }
    } else {
        let terminal = f.arriving && f.i == f.stops.len() as f64 - 1. && f.page >= 2.;
        let header = if en {
            if f.arriving { "This station is " } else { "Next station is " }
        } else if f.arriving {
            "이번역 : "
        } else {
            "다음역 : "
        };
        label(
            p,
            if terminal {
                if en { "Terminus station" } else { "종착역입니다" }.to_owned()
            } else {
                format!("{}{}", header, name)
            },
            640.,
            184.,
            242.,
            RED,
            1210.,
            600.,
            false,
        );
    }
    // LED texture is compressed vertically onto the narrow end sign.
    let pitch = if ever { 10. } else { 16. };
    for y in js::upto(0., 360., pitch) {
        rect(p, 0., y, 1280., 2., css("#1e1414aa"), 0.);
    }
    for x in js::upto(0., 1280., 9.) {
        rect(p, x, 0., 2., 360., css("#1e1414aa"), 0.);
    }
}
// Two independently fed screens. The orange/blue Incheon 2 passenger
// screen changes to ads without interrupting the route map (DhWIPOGDvlM).
fn incheon(p: &Pen, f: &Feed) {
    let stop = at(f.stops, f.i);
    let blue = css("#153681");
    rect(p, 0., 0., 1280., 360., css("#f4f3ee"), 0.);
    rect(p, 0., 0., 640., 64., css("#ee7d32"), 0.);
    label(p, f.destination, 157., 33., 42., blue, 275., 700., false);
    rect(p, 0., 64., 640., 235., blue, 0.);
    if f.page == 2. && !f.arriving {
        label(p, "This train is bound for", 320., 147., 43., WHITE, 553., 500., false);
        label(p, destination_name(f), 320., 216., 68., WHITE, 577., 500., false);
    } else if f.page == 3. && !f.arriving {
        campaign(p, f.ad, 640., 360.);
    } else {
        label(p, if f.arriving { "이번역" } else { "다음역" }, 111., 132., 45., WHITE, 177., 700., false);
        label(p, if f.arriving { "This stop" } else { "Next stop" }, 111., 178., 29., WHITE, 180., 500., false);
        rect(p, 212., 91., 2., 176., css("#b0c7e3"), 0.);
        label(p, f.next, 424., 137., 67., WHITE, 373., 700., false);
        label(p, english(stop, ""), 424., 201., 32., WHITE, 375., 500., false);
        label(p, readings(f.next).unwrap_or_default(), 424., 250., 22., WHITE, 358., 500., false);
        if f.side != 0. {
            label(
                p,
                if f.side < 0. { "내리실 문은 왼쪽입니다" } else { "내리실 문은 오른쪽입니다" },
                316.,
                331.,
                33.,
                INK,
                555.,
                700.,
                false,
            );
        }
    }
    p.save();
    p.translate(640., 0.);
    label(p, f.destination, 136., 31., 34., blue, 226., 700., false);
    label(p, &format!("For {}", destination_name(f)), 378., 32., 21., blue, 224., 700., false);
    rect(p, 20., 55., 600., 2., blue, 0.);
    let mut order: Vec<_> = f.line_stops.iter().collect();
    order.sort_by(|a, b| js::compare(&a.code, &b.code));
    let count = js::ceil(order.len() as f64 / 2.);
    let dx = 506. / js::max(1., count - 1.);
    rect(p, 57., 121., 525., 8., css("#138375"), 0.);
    rect(p, 57., 261., 525., 8., css("#138375"), 0.);
    rect(p, 56., 121., 8., 148., css("#138375"), 0.);
    for (k, s) in order.iter().enumerate() {
        let k = k as f64;
        let upper = k < count;
        let x = 76. + dx * (if upper { count - 1. - k } else { k - count });
        let y = if upper { 125. } else { 265. };
        let active = stop.is_some_and(|v| v.code == s.code);
        dot(p, x, y, if active { 9. } else { 6. }, if active { css("#ef6c37") } else { blue });
        p.save();
        p.translate(x, if upper { y - 4. } else { y + 4. });
        p.rotate(if upper { -0.76 } else { 0.76 });
        label(p, &s.name, 34., 0., if active { 16. } else { 13. }, if active { INK } else { blue }, 61., 700., false);
        p.restore();
    }
    label(p, f.next, 320., 187., 31., INK, 315., 700., false);
    label(p, english(stop, ""), 320., 219., 21., INK, 310., 700., false);
    if let Some(now) = f.now {
        label(p, local_time(now, false), 75., 340., 19., INK, 115., 700., false);
    }
    p.restore();
}
// Ui-Sinseol, Sungshin Women's University (UCJWUhuBpvs). Door LCD plus
// an independent media screen with live train speed above the gangway.
fn ui(p: &Pen, f: &Feed) {
    let violet = css("#555384");
    let lime = css("#a4bb46");
    let en = f.page % 2. == 1.;
    let stop = at(f.stops, f.i);
    let links = links(stop);
    rect(p, 0., 0., 640., 360., css("#faf9fe"), 0.);
    rect(p, 0., 0., 640., 51., violet, 0.);
    rect(p, 0., 304., 640., 56., violet, 0.);
    label(p, &format!("{} 행", f.destination), 136., 28., 31., css("#d6ee94"), 236., 700., false);
    if !f.vehicle.is_empty() {
        label(p, &format!("편성번호  {}", f.vehicle), 511., 28., 25., WHITE, 226., 700., false);
    }
    dot(p, 320., 8., 74., lime);
    dot(p, 320., 8., 65., violet);
    label(p, "Ui", 320., 28., 55., WHITE, 76., 800., false);
    for (k, id) in links.iter().enumerate() {
        let k = k as f64;
        transfer_badge(p, id, 167. + k * 46., 106., 20.);
    }
    if !links.is_empty() {
        label(p, if en { "Transfer" } else { "환승" }, 345., 107., 24., violet, 126., 700., false);
    }
    rect(p, 0., 192., 640., 15., lime, 0.);
    rect(p, 39., 127., 562., 148., lime, 73.);
    rect(p, 47., 135., 546., 132., WHITE, 66.);
    label(p, if en { english(stop, f.next) } else { f.next }, 320., 204., if en { 54. } else { 64. }, INK, 498., 700., false);
    if f.side != 0. {
        let words = if en {
            format!("THE DOORS ARE ON YOUR {}", if f.side < 0. { "LEFT" } else { "RIGHT" })
        } else {
            format!("내리실문은  {}  입니다", if f.side < 0. { "왼쪽" } else { "오른쪽" })
        };
        label(p, words, 320., 333., if en { 29. } else { 36. }, WHITE, 598., 700., false);
    }
    p.save();
    p.translate(640., 0.);
    rect(p, 0., 0., 640., 360., violet, 0.);
    p.save();
    p.translate(138., 0.);
    campaign(p, f.ad, 502., 284.);
    p.restore();
    label(p, js::string(js::round(f.speed)), 69., 110., 51., WHITE, 125., 700., false);
    label(p, "km/h", 69., 162., 25., WHITE, 108., 700., false);
    if let Some(now) = f.now {
        label(p, local_time(now, true), 142., 322., 32., WHITE, 236., 700., false);
    }
    label(p, "우이신설선", 489., 322., 32., WHITE, 233., 700., false);
    p.restore();
}
// Gimpo Goldline, Gochon (rLe0y2uWt9E). The destination, number and
// current stop stay in the header throughout the door animation.
fn gimpo(p: &Pen, f: &Feed) {
    let stop = at(f.stops, f.i);
    rect(p, 0., 0., 640., 360., css("#f6f7fa"), 0.);
    label(p, if f.arriving { "이번역" } else { "다음역" }, 67., 42., 29., INK, 117., 700., false);
    label(p, if f.arriving { "This station" } else { "Next station" }, 67., 72., 17., INK, 121., 700., false);
    label(p, f.next, 221., 43., 41., INK, 166., 700., false);
    label(p, english(stop, ""), 221., 80., 17., INK, 172., 700., false);
    dot(p, 363., 55., 47., GOLD);
    dot(p, 363., 55., 33., WHITE);
    label(
        p,
        stop.map_or("", |s| s.code.strip_prefix('G').unwrap_or(&s.code)),
        363.,
        55.,
        24.,
        INK,
        62.,
        700.,
        false,
    );
    label(p, "종착역", 526., 19., 17., INK, 118., 700., false);
    label(p, f.destination, 526., 53., 34., INK, 188., 700., false);
    label(p, destination_name(f), 526., 84., 15., INK, 187., 700., false);
    rect(p, 0., 104., 640., 5., css("#18276c"), 0.);
    if f.arriving && f.side != 0. && f.page % 4. != 0. {
        label(p, "출입문 정보", 147., 146., 25., INK, 220., 700., false);
        label(p, "Door Information", 147., 174., 17., INK, 230., 500., false);
        let closed = f.page == 1.;
        for d in [-1., 1.] {
            let x = 145. + d * (31. + (if closed { 0. } else { 34. }));
            rect(p, x - 30., 192., 60., 121., GOLD, 4.);
            rect(p, x - 20., 205., 40., 54., WHITE, 5.);
            if closed {
                continue;
            }
            path(
                p,
                css("#e74325"),
                &[
                    x,
                    265.,
                    x + d * 34.,
                    265.,
                    x + d * 34.,
                    257.,
                    x + d * 48.,
                    272.,
                    x + d * 34.,
                    287.,
                    x + d * 34.,
                    279.,
                    x,
                    279.,
                ],
            );
        }
        label(p, if f.side < 0. { "왼쪽" } else { "오른쪽" }, 145., 336., 23., INK, 138., 700., false);
        p.save();
        p.translate(280., 126.);
        campaign(p, f.ad, 344., 215.);
        p.restore();
    } else {
        let mut order: Vec<_> = f.line_stops.iter().collect();
        order.sort_by(|a, b| js::compare(&a.code, &b.code));
        rect(p, 58., 165., 524., 110., GOLD, 44.);
        rect(p, 65., 172., 510., 96., WHITE, 37.);
        for (k, s) in order.iter().enumerate() {
            let k = k as f64;
            let x = 73. + 121. * (if k < 5. { k } else { 9. - k });
            let y = if k < 5. { 170. } else { 271. };
            dot(p, x, y, 18., if stop.is_some_and(|v| v.code == s.code) { css("#009267") } else { GOLD });
            dot(p, x, y, 12., WHITE);
            label(p, s.code.strip_prefix('G').unwrap_or(&s.code), x, y, 11., INK, 23., 700., false);
            label(p, &s.name, x, y + 34., 19., INK, 114., 700., false);
            label(p, &s.en, x, y + 54., 13., INK, 112., 500., false);
        }
    }
}
// Sillim station (EZWxgZA7sMQ) and the single amber gangway LED,
// 2427junction.com/61a-8sl13.jpg.
fn sillim(p: &Pen, f: &Feed) {
    let stop = at(f.stops, f.i);
    let en = f.page % 2. == 1.;
    let links = links(stop);
    let blue = css("#183362");
    let dark = css("#090e17");
    let amber = css("#ff9c28");
    let mut bg = Gradient::linear(0., 0., 0., 360.);
    bg.add_color_stop(0., blue);
    bg.add_color_stop(1., dark);
    p.set_fill_style(&bg);
    p.fill_rect(0., 0., 640., 360.);
    rect(p, 0., 0., 640., 62., css("#f5f4ea"), 0.);
    label(p, "신림선", 70., 32., 24., blue, 111., 700., false);
    let destination = if f.destination == "관악산" { "관악산(서울대)" } else { f.destination };
    label(
        p,
        if en { format!("Bound for {}", destination_name(f)) } else { format!("{} 행", destination) },
        314.,
        33.,
        32.,
        blue,
        361.,
        700.,
        false,
    );
    if let Some(now) = f.now {
        label(p, local_time(now, false), 562., 33., 28., blue, 114., 700., false);
    }
    if !links.is_empty() && f.page >= 2. {
        let link = seoul_label(&links[((f.page - 2.) % links.len() as f64) as usize]);
        label(p, &format!("환승    {}", link.name), 320., 149., 48., YELLOW, 575., 700., false);
        label(p, &format!("Transfer for    {}", link.en), 320., 227., 35., WHITE, 576., 700., false);
        rect(p, 0., 284., 640., 76., dark, 0.);
        label(p, f.next, 320., 325., 28., WHITE, 600., 700., false);
    } else {
        label(
            p,
            if en {
                "STATION"
            } else if f.arriving {
                "이번 역"
            } else {
                "다음 역"
            },
            99.,
            159.,
            31.,
            WHITE,
            162.,
            700.,
            false,
        );
        label(p, if en { english(stop, f.next) } else { f.next }, 339., 159., 45., YELLOW, 263., 700., false);
        if f.side != 0. {
            label(p, if en { "DOOR" } else { "내리실문" }, 99., 264., 30., WHITE, 162., 700., false);
            label(
                p,
                if en {
                    if f.side < 0. { "LEFT" } else { "RIGHT" }
                } else if f.side < 0. {
                    "왼쪽"
                } else {
                    "오른쪽"
                },
                339.,
                264.,
                43.,
                css("#ade9d4"),
                213.,
                700.,
                false,
            );
        }
        rect(p, 488., 62., 7., 298., css("#7196c2"), 0.);
        let start = js::max(0., js::min(f.i - 1., f.stops.len() as f64 - 3.));
        for (k, s) in f.stops.iter().skip(start as usize).take(3).enumerate() {
            let k = k as f64;
            let y = 302. - k * 91.;
            let active = start + k == f.i;
            dot(p, 491., y, if active { 10. } else { 6. }, if active { YELLOW } else { WHITE });
            label(p, if en { &s.en } else { &s.name }, 566., y, 20., if active { YELLOW } else { WHITE }, 124., 700., false);
        }
    }
    rect(p, 640., 0., 640., 360., dark, 0.);
    label(p, if en { english(stop, f.next) } else { f.next }, 960., 182., 202., amber, 468., 600., false);
    if f.side != 0. {
        label(
            p,
            if f.side < 0. { "◀" } else { "▶" },
            if f.side < 0. { 689. } else { 1231. },
            182.,
            182.,
            amber,
            72.,
            700.,
            false,
        );
    }
}
// Maglev (31zixzD6F_w, NvaynRUl_OM, n3-y9DXYzHM). Bottom miniature
// uses the distance to the active stop, including on the return trip.
fn maglev(p: &Pen, f: &Feed) {
    let current = at(f.stops, f.i);
    let previous = at(f.stops, f.i - 1.);
    let distance = js::abs(current.map_or(0., |s| s.d) - previous.map_or(0., |s| s.d));
    let progress = if distance != 0. && f.remaining.is_finite() {
        js::max(0., js::min(1., 1. - f.remaining / distance))
    } else if f.arriving {
        1.
    } else {
        0.
    };
    rect(p, 0., 0., 640., 360., css("#101415"), 0.);
    label(p, &format!("{}행", f.destination), 166., 26., 26., YELLOW, 282., 700., false);
    label(p, &format!("{} km/h", js::string(js::round(f.speed))), 530., 26., 27., YELLOW, 182., 700., false);
    p.save();
    p.translate(47., 53.);
    campaign(p, f.ad, 546., 221.);
    p.restore();
    if f.arriving && f.side != 0. {
        let x = if f.side < 0. { 42. } else { 598. };
        path(p, css("#38dc4e"), &[x, 110., x + 39. * f.side, 164., x, 218.]);
    }
    if let Some(previous) = previous {
        rect(p, 99., 301., 442., 3., WHITE, 0.);
        label(p, &previous.name, 100., 333., 21., WHITE, 197., 700., false);
        dot(p, 99., 303., 7., WHITE);
    }
    let x = if previous.is_some() { 99. + progress * 442. } else { 541. };
    label(p, f.next, 540., 333., 21., WHITE, 193., 700., false);
    dot(p, 541., 303., 7., WHITE);
    rect(p, x - 39., 280., 78., 22., css("#f9cc51"), 11.);
    rect(p, x - 35., 283., 70., 13., css("#213875"), 6.);
    for k in -2..=2 {
        let k = k as f64;
        rect(p, x + k * 11. - 3., 286., 7., 7., css("#b6d6e9"), 0.);
    }
}
pub fn light_rail(p: &Pen, line: &str, f: &Feed) {
    rect(p, 0., 0., 1280., 360., css("#101415"), 0.);
    match line {
        "Kb" => incheon(p, f),
        "Kj" | "Kk" => led(p, f, line == "Kk"),
        "Kl" => ui(p, f),
        "Km" => gimpo(p, f),
        "Kn" => sillim(p, f),
        "Kp" => maglev(p, f),
        _ => {}
    }
}
