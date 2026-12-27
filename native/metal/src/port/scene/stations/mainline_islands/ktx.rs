//! 상봉역 KTX 승강장의 지붕과 시설(내 손안에 서울 2000352, 2021-02의 사진).
//!
//! 가운데에서 처마로 올라가는 회색 골판, 그 밑의 크림색 보, 넓고 밝은 처마판, 가장자리의
//! 살대 난간, 유리 대기실, 매단 호차 번호가 보인다. 대기실의 자리와 수, 난간이 열린 곳, 치수는 추정이다.
use super::*;

const PALE: u32 = 0xd3d0c8;
const STEEL: u32 = 0xa3a8aa;
/// 처마판의 너비와 높이.
const SOFFIT_WIDE: f64 = 0.55;
const FASCIA: f64 = 0.62;
const MID: f64 = 3.9;
const EDGE: f64 = 4.4;
/// 지붕 밑면의 높이. `t`는 가운데 0에서 처마 1까지이다.
fn deck(t: f64) -> f64 {
    mix(MID, EDGE, t)
}
pub(super) fn canopy(d: &Draw, i: &Island, [p, q]: [f64; 2]) {
    // 왼쪽 처마에서 오른쪽 처마까지 `s` -1에서 1.
    let at = |s: f64, inward: f64, h: f64, z: f64| {
        let ([l, r], f) = (i.edges(z), d.floor(i, z));
        let (m, half) = ((l + r) / 2., (r - l) / 2. - 0.3);
        d.at(m + s * (half - inward), f + h, z)
    };
    let half = |z: f64| {
        let [l, r] = i.edges(z);
        d.at((l + r) / 2., d.floor(i, z) + MID, z)
    };
    for s in [-1., 1.] {
        let row = |a: Vector3, b: Vector3| if s < 0. { [a, b] } else { [b, a] };
        let under = |z: f64| row(at(s, SOFFIT_WIDE, deck(0.87), z), half(z));
        d.down(ROOF_DECK, under(p), under(q), 0x8f8d88, 0.8);
        let top = |z: f64| {
            let mut m = half(z);
            m.y += 0.12;
            row(at(s, 0., EDGE + 0.12, z), m)
        };
        d.up(Mat::BASE, top(p), top(q), 0xa9acab, 1.);
        // 처마판: 밑을 보는 면과 바깥면.
        let sill = |z: f64| row(at(s, 0., deck(0.87) - 0.06, z), at(s, SOFFIT_WIDE, deck(0.87) - 0.06, z));
        d.down(Mat::BASE, sill(p), sill(q), PALE, 1.);
        let face = |z: f64| at(s, 0.03, deck(0.87) - 0.06 + FASCIA / 2., z);
        d.bar(Mat::PAINT, face(p), face(q), 0.06, FASCIA, PALE);
        let lip = |z: f64| at(s, SOFFIT_WIDE, deck(0.87) - 0.03, z);
        d.bar(Mat::PAINT, lip(p), lip(q), 0.04, 0.12, PALE);
        let tube = |z: f64| at(s, 1.75, deck(0.5) - 0.2, z);
        d.bar(CANOPY_LAMP, tube(p), tube(q), 0.09, 0.05, 0xffffff);
    }
}
/// 기둥에서 처마로 올라가는 보 한 쌍. `post`이면 그 밑에 기둥이 선다.
pub(super) fn rib(d: &Draw, i: &Island, z: f64, post: bool) {
    let ([l, r], f) = (i.edges(z), d.floor(i, z));
    let m = (l + r) / 2.;
    let (w, h) = if post { (0.2, 0.26) } else { (0.1, 0.14) };
    for x in [l + 0.9, r - 0.9] {
        d.bar(Mat::PAINT, d.at(m, f + MID - h / 2., z), d.at(x, f + deck(0.84) - h / 2., z), w, h, CREAM);
    }
    if post {
        d.block(Mat::PAINT, [m, f + MID / 2., z], [0.34, MID, 0.34], CREAM);
    }
}
/// 가장자리의 살대 난간. 5 m마다 문이 설 자리를 비운다.
pub(super) fn railings(d: &Draw, i: &Island, stands: &dyn Fn(f64) -> bool) {
    const LONG: f64 = 5.;
    const TALL: f64 = 1.15;
    let [a, z] = i.ends();
    for k in js::range(0., js::floor((z - a - 4.) / (2. * LONG))) {
        let from = a + 4. + k * 2. * LONG;
        let mid = from + LONG / 2.;
        if !d.mine(i.middle(mid), mid) || !stands(from) || !stands(from + LONG) {
            continue;
        }
        for s in [0, 1] {
            let at = |v: f64, h: f64| d.at(i.edges(v)[s] + if s == 0 { 0.4 } else { -0.4 }, d.floor(i, v) + h, v);
            for (h, thick) in [(TALL, 0.06), (0.16, 0.04)] {
                d.bar(Mat::STEEL, at(from, h), at(from + LONG, h), thick, thick, STEEL);
            }
            for o in [0., LONG / 2., LONG] {
                d.bar(Mat::STEEL, at(from + o, 0.), at(from + o, TALL), 0.07, 0.07, STEEL);
            }
            for o in js::upto(0.2, LONG - 0.1, 0.2) {
                d.bar(Mat::STEEL, at(from + o, 0.16), at(from + o, TALL), 0.022, 0.022, STEEL);
            }
        }
    }
}
/// 유리 대기실: 가로 골이 진 회색 띠를 두른 상자. 사진에는 하나가 보인다.
pub(super) fn room(d: &Draw, i: &Island, z: f64) {
    const WIDE: f64 = 3.6;
    const LONG: f64 = 8.;
    const HEAD: f64 = 2.45;
    let (x, f) = (i.middle(z), d.floor(i, z));
    let frame = |[o, y, v]: [f64; 3], size: [f64; 3], color: u32| d.block(Mat::PAINT, [x + o, f + y, z + v], size, color);
    for s in [-1., 1.] {
        d.block(Mat::GLASS, [x + s * WIDE / 2., f + HEAD / 2., z], [0.02, HEAD, LONG], 0xc4d6d8);
        d.block(Mat::GLASS, [x, f + HEAD / 2., z + s * LONG / 2.], [WIDE, HEAD, 0.02], 0xc4d6d8);
        frame([s * WIDE / 2., 0.06, 0.], [0.08, 0.12, LONG], 0x7d8386);
        frame([0., 0.06, s * LONG / 2.], [WIDE, 0.12, 0.08], 0x7d8386);
        for k in js::range_to(0., 6.) {
            frame([s * WIDE / 2., HEAD / 2., LONG * (k / 6. - 0.5)], [0.07, HEAD, 0.07], 0x7d8386);
        }
        for o in [-0.6, 0.6] {
            frame([o, HEAD / 2., s * LONG / 2.], [0.07, HEAD, 0.07], 0x7d8386);
        }
        for k in js::range(0., 5.) {
            let (y, out) = (HEAD + 0.07 + 0.13 * k, 0.07);
            for (o, tone) in [(0., 0x54585b), (out, 0x777c80)] {
                let (y, tall) = (y + if o > 0. { 0.03 } else { 0. }, if o > 0. { 0.06 } else { 0.13 });
                frame([s * (WIDE / 2. + o / 2.), y, 0.], [0.08 + o, tall, LONG + 0.08 + 2. * o], tone);
                frame([0., y, s * (LONG / 2. + o / 2.)], [WIDE, tall, 0.08 + o], tone);
            }
        }
        // 등을 맞댄 의자와 문 옆의 이름판.
        frame([s * 1.1, 0.44, 0.], [0.42, 0.06, LONG - 2.4], 0xb07a45);
        for v in [-2., 0., 2.] {
            frame([s * 1.1, 0.21, v], [0.34, 0.42, 0.08], 0x6d7275);
        }
        let key = sign(d.b, "KTX waiting room", 192., 256., 0.7, |p| {
            p.set_fill_style(css("#1d4f9c"));
            p.fill_rect(0., 0., 192., 256.);
            text(p, "고객대기실", 96., 100., 34., 176.);
            text(p, "Waiting Room", 96., 150., 22., 176.);
        });
        d.plate(key, [x - s * 1.2, f + 1.55, z + s * (LONG / 2. + 0.05)], 0.42, 0.56, if s > 0. { 0. } else { PI });
    }
    d.block(Mat::BASE, [x, f + HEAD + 0.64, z], [WIDE, 0.06, LONG], 0x6b7073);
}
fn text(p: &Pen, s: &str, x: f64, y: f64, size: f64, wide: f64) {
    p.set_fill_style(css("#ffffff"));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(true, s), 700, size));
    p.fill_text(s, x, y, Some(wide));
}
/// 매단 호차 번호. 상봉 쪽이 1호차, 망우 쪽이 8호차이다(같은 글). 섬의 거리는 망우 쪽에서 센다.
pub(super) fn cars(d: &Draw, i: &Island) {
    const CAR: f64 = 25.;
    let [a, q] = i.ends();
    for n in 1..=8 {
        let z = (a + q) / 2. + (4.5 - f64::from(n)) * CAR;
        if !d.mine(i.middle(z), z) {
            continue;
        }
        let f = d.floor(i, z);
        let key = sign(d.b, &format!("KTX car {n}"), 192., 192., 0.9, |p| {
            p.set_fill_style(css("#1b55b4"));
            p.fill_rect(0., 0., 192., 192.);
            p.set_fill_style(css("#0f1c33"));
            p.fill_rect(16., 62., 160., 114.);
            text(p, "타는곳", 96., 34., 38., 160.);
            text(p, &format!("{n:02}"), 96., 122., 104., 150.);
        });
        for x in [i.edges(z)[0] + 1.35, i.edges(z)[1] - 1.35] {
            d.block(Mat::PAINT, [x, f + 2.95, z], [0.66, 0.66, 0.1], 0x174a9c);
            for o in [-0.22, 0.22] {
                d.block(Mat::STEEL, [x + o, f + 3.72, z], [0.03, 0.9, 0.03], 0x6b7073);
            }
            for s in [-1., 1.] {
                d.plate(key, [x, f + 2.95, z + s * 0.06], 0.6, 0.6, if s > 0. { 0. } else { PI });
            }
        }
    }
}
/// 대기실의 자리: 두 기둥의 가운데.
pub(super) fn room_at(i: &Island) -> f64 {
    i.ends()[0] + 2. + PITCH * 7.5
}
