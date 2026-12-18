//! src/train/gtx-lcd.ts
use super::passenger_art::*;
use super::printing::StopLabel;
use super::saloon_profile::saloon_profile_of;
use super::seated_load::{Stock, seat_density, seat_tier};
use crate::canvas::*;
use crate::js;
use crate::lines::Network;
use crate::seoul::stock::seoul_label;

// The 37-inch wide panels use a single feed across the full width.
// 2025 Seoul arrival (oeiz5VCmUB0), Dongtan route (xZdNQbAoyVo),
// car occupancy (3tdAel8qfFg). The gangway has its own amber LED strip.
const PURPLE: Ink = css("#913983");
const MUTED: Ink = css("#9294a0");
const PAPER: Ink = css("#f8f8fa");

fn diagram(p: &Pen, calls: &[StopLabel], network: Option<&Network>, i: f64) {
    // Keep both sections visible when the network is available. Do not
    // colour stations served by a different service as upcoming calls.
    let order: Vec<&StopLabel> = match (super::passenger_art::route(network, "Ko"), super::passenger_art::route(network, "KoS")) {
        (Some(north), Some(south)) => north.stops.iter().chain(&south.stops).collect(),
        _ => {
            let mut all: Vec<_> = calls.iter().collect();
            all.sort_by(|a, b| js::compare(&a.code, &b.code));
            all
        }
    };
    let gap = 1120. / js::max(1., order.len() as f64 - 1.);
    let point = |n: f64| [80. + gap * n, 168. - 40. * js::sin(n * js::PI / 3.)];
    for (n, s) in order.iter().enumerate() {
        let n = n as f64;
        let [x, y] = point(n);
        let visit = index_of(calls, |c| c.code == s.code);
        let [u, v] = point(n + 1.);
        let to = order.get(n as usize + 1).map_or(-1., |next| index_of(calls, |c| c.code == next.code));
        if n < order.len() as f64 - 1. {
            if (to < 0. && visit >= 0.) || (to >= 0. && visit < 0.) {
                for k in 1..9 {
                    let k = k as f64;
                    dot(p, x + k * gap / 9., y + (v - y) * k / 9., 3., css("#cdced4"));
                }
            } else {
                let active = visit >= 0. && js::max(visit, to) >= i;
                path(p, if active { PURPLE } else { MUTED }, &[x, y - 7., u, v - 7., u, v + 7., x, y + 7.]);
                if active {
                    for k in 1..4 {
                        let k = k as f64;
                        let a = x + k * gap / 4.;
                        let b = y + (v - y) * k / 4.;
                        let d = if visit < to { 1. } else { -1. };
                        path(p, WHITE, &[a - 4. * d, b - 4., a + 4. * d, b, a - 4. * d, b + 4.]);
                    }
                }
            }
        }
    }
    for (n, s) in order.iter().enumerate() {
        let n = n as f64;
        let [x, y] = point(n);
        let visit = index_of(calls, |c| c.code == s.code);
        let active = visit >= 0. && visit == i;
        let color = if visit < 0. { MUTED } else { INK };
        dot(p, x, y, if active { 17. } else { 12. }, if visit < 0. || visit < i { MUTED } else { PURPLE });
        dot(p, x, y, if active { 10. } else { 7. }, if active { css("#ffda72") } else { PAPER });
        label(p, &s.name, x, y + 34., if active { 26. } else { 22. }, color, gap - 8., 700., false);
        label(p, &s.en, x, y + 58., 16., color, gap - 10., 500., false);
        let lines = links(Some(s));
        for (k, id) in lines.iter().enumerate() {
            let k = k as f64;
            transfer_badge(p, id, x + (k - (lines.len() as f64 - 1.) / 2.) * 24., y - 30., 12.);
        }
    }
}
fn arrival(p: &Pen, stop: Option<&StopLabel>, next: &str, side: f64, previous: Option<&StopLabel>) {
    if let Some(previous) = previous {
        rect(p, 54., 177., 373., 20., PURPLE, 0.);
        dot(p, 209., 187., 20., PURPLE);
        dot(p, 209., 187., 14., PAPER);
        label(p, &previous.name, 209., 229., 26., INK, 276., 700., false);
        label(p, &previous.en, 209., 256., 19., INK, 276., 500., false);
        for x in js::upto(87., 183., 33.) {
            path(p, WHITE, &[x, 181., x + 11., 187., x, 193.]);
        }
    }
    rect(p, 308., 88., 645., 192., PURPLE, 6.);
    rect(p, 312., 92., 637., 184., PAPER, 4.);
    label(p, "이번 역", 396., 171., 27., INK, 130., 700., false);
    label(p, "This Station", 396., 201., 20., INK, 149., 700., false);
    let links = links(stop);
    label(p, next, 627., 161., 63., INK, 278., 700., false);
    label(p, english(stop, ""), 627., 221., 34., INK, 275., 500., false);
    if !links.is_empty() {
        let step = js::min(34., 130. / links.len() as f64);
        label(p, "환승", 859., 112., 19., INK, 120., 700., false);
        for (k, id) in links.iter().enumerate() {
            let k = k as f64;
            let y = 136. + (k + 0.5) * step;
            rect(p, 784., y - (step - 3.) / 2., 150., step - 3., line_ink(id).unwrap_or(PURPLE), 10.);
            label(p, seoul_label(id).name, 859., y, js::min(19., step - 5.), WHITE, 135., 700., false);
        }
    }
    if side == 0. {
        return;
    }
    let left = side < 0.;
    let d = if left { -1. } else { 1. };
    rect(p, 1073., 103., 83., 111., css("#555762"), 6.);
    rect(p, 1084., 121., 33., 55., PAPER, 4.);
    rect(p, 988., 210., 258., 6., css("#555762"), 0.);
    path(
        p,
        PURPLE,
        &[
            1115. + 60. * d,
            135.,
            1115. + 86. * d,
            135.,
            1115. + 86. * d,
            119.,
            1115. + 120. * d,
            147.,
            1115. + 86. * d,
            175.,
            1115. + 86. * d,
            159.,
            1115. + 60. * d,
            159.,
        ],
    );
    label(p, "내리는 문은", 1054., 244., 21., INK, 133., 700., false);
    label(p, if left { "왼쪽" } else { "오른쪽" }, 1182., 244., 27., css("#088066"), 116., 700., false);
}
fn occupancy(p: &Pen, now: f64, next: &str, transfers: f64) {
    let spec = Stock { code: "Ko", number: "A017" };
    let row_size = saloon_profile_of(spec.code, spec.number).map_or(7., |s| s.count);
    let density = seat_density(now / 3600., next, transfers);
    label(p, &format!("{}역 안내", next.strip_suffix('역').unwrap_or(next)), 1022., 105., 27., INK, 396., 700., false);
    rect(p, 64., 148., 1152., 110., css("#cfd7de"), 52.);
    for k in 0..8 {
        let k = k as f64;
        let tier = seat_tier(k, density, row_size, 4., spec);
        let x = 192. + k * 128.;
        rect(p, x - 60., 145., 120., 100., [css("#217dc7"), css("#75b349"), css("#df6740")][tier as usize], 8.);
        label(p, ["여유", "보통", "혼잡"][tier as usize], x, 183., 29., WHITE, 108., 700., false);
        label(p, &format!("{}호차", js::string(k + 1.)), x, 222., 19., WHITE, 105., 700., false);
    }
}
pub fn gtx(
    p: &Pen,
    stops: &[StopLabel],
    network: Option<&Network>,
    i: f64,
    next: &str,
    destination: &str,
    side: f64,
    arriving: bool,
    page: f64,
    now: Option<f64>,
    speed: f64,
) {
    let stop = at(stops, i);
    let en = page % 2. == 1.;
    rect(p, 0., 0., 1280., 300., PAPER, 0.);
    if speed > 0. {
        rect(p, -10., -15., 258., 66., PURPLE, 20.);
        label(p, &format!("Speed {} Km/h", js::string(js::round(speed))), 122., 25., 24., WHITE, 215., 700., false);
    } else {
        label(p, "GTX-A", 98., 27., 30., PURPLE, 152., 700., false);
    }
    label(p, &format!("{}행", destination), 640., 26., 40., INK, 587., 700., false);
    let dest = english(stops.iter().find(|s| s.name == destination), destination);
    label(p, &format!("To {}", dest), 640., 61., 23., INK, 574., 700., false);
    if let Some(now) = now {
        label(p, local_time(now, true), 1162., 27., 25., INK, 200., 500., false);
    }
    if arriving && page % 4. != 2. {
        arrival(p, stop, next, side, at(stops, i - 1.));
    } else if let (true, Some(now)) = (page % 4. == 1., now) {
        occupancy(p, now, next, links(stop).len() as f64);
    } else {
        diagram(p, stops, network, i);
    }
    rect(p, 0., 300., 1280., 60., css("#121419"), 0.);
    let led = css("#ff9f31");
    label(
        p,
        if en {
            if arriving { "This Station" } else { "Next" }
        } else if arriving {
            "이번 역"
        } else {
            "다음 역"
        },
        238.,
        331.,
        43.,
        led,
        288.,
        700.,
        false,
    );
    label(p, if en { english(stop, next) } else { next }, 660., 331., 50., led, 532., 700., false);
    if side != 0. {
        label(p, if side < 0. { "◀" } else { "▶" }, if side < 0. { 63. } else { 1217. }, 331., 43., led, 78., 700., false);
    }
}
