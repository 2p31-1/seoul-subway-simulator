//! 동탄: GTX 승강장과 고속열차 승강장이 한 섬에 나란하다. 바깥이 GTX, 가운데가 고속열차 선로다.
//!
//! GTX 쪽 높은 바닥은 fitout.rs가 그린다. 여기서는 그 너머를 그린다: 개찰구와 난간, 네 단 낮은 바닥,
//! 굵은 기둥, 고속열차 쪽 안전문과 그 위의 벽, 두 고속열차 선로 사이의 벽.
//!
//! 개찰구 너머의 안전문, 계단 네 단, 기둥 줄은 <https://m.blog.naver.com/digmon2001/223415114981>,
//! 고속열차 쪽은 <https://commons.wikimedia.org/wiki/File:%EB%8F%99%ED%83%84%EC%97%AD_002.jpg>에서 보았다.
//! 바닥의 높이차, 폭, 기둥 간격, 개찰구의 자리, 색이 바뀌는 자리는 추정이다. 사진의 네 단은 승강장 끝에서
//! 선로를 따라 내려가고, 개찰구 뒤에 놓은 것은 사진 속 안전문의 발치가 낮은 데서 끌어낸 추정이다.
//! 개찰구 위의 행선지와 기둥에 두른 노란 판의 글은 같은 글의 사진(하행 쪽 7·26번째, 상행 쪽 84번째, 노란 판
//! 20·21번째)에서 읽었다. 운영사의 표지는 그리지 않고, 이름은 '고속열차'로 적는다. 판의 크기는 추정이다.
use super::nine_desk::sign;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::geom::Color;
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::arrow;
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::split_side::DONGTAN_DECK;

/// 레일에서 낮은 바닥까지.
const LOW: f64 = 0.55;
const STEPS: f64 = 4.;
const TREAD: f64 = 0.3;
/// GTX 안전문에서 고속열차 쪽 가장자리와 안전문까지. 가장자리는 고속열차 선로에서 1.7 m다.
const FAR: f64 = 10.3;
const DOORS: f64 = 10.1;
/// 안전문의 두께의 절반.
const THICK: f64 = 0.08;
const PITCH: f64 = 9.6;
const COLUMN: (f64, f64) = (5.2, 0.92);
/// 개찰구가 있는 칸에서 계단과 개찰구가 차지하는 길이의 절반.
const GATES: f64 = 2.36;
const PALE: u32 = 0xcfcac3;
const RAIL: u32 = 0xb9bdbf;

pub struct Place<'a> {
    pub b: &'a Batch,
    /// 역의 가운데와 달리는 쪽.
    pub mid: f64,
    pub dir: f64,
    pub ends: [f64; 2],
    /// GTX 쪽 바닥, 천장, 그 위 구조물의 높이.
    pub floor: f64,
    pub roof: f64,
    pub top: f64,
    /// 계단마다 시작하는 자리, 방향, 길이.
    pub flights: &'a [[f64; 3]],
}
impl Place<'_> {
    /// 구간의 색: 초록, 분홍, 하늘색. 두 방향에서 같은 자리다.
    fn paint(&self, d: f64) -> u32 {
        let t = (d - self.mid) * self.dir;
        if t < -16. {
            0x9dc05a
        } else if t < 16. {
            0xc78fb0
        } else {
            0x8fa9c4
        }
    }
    /// 위로 가는 계단이 `p`에서 `q` 사이에 있는가. `room`은 계단 앞에 비울 길이다.
    fn stairs(&self, p: f64, q: f64, room: f64) -> bool {
        self.flights.iter().any(|&[from, e, long]| {
            let (u, v) = (from - e * room, from + e * long);
            js::max(u, v) > p && js::min(u, v) < q
        })
    }
    /// 길이로 이어지는 각진 막대.
    fn bar(&self, key: Mat, [p, q]: [f64; 2], [low, high]: [f64; 2], color: Color) {
        let [a, z] = self.ends;
        self.b
            .sweep(key, a, z, &[P(p, low), P(p, high), P(q, high), P(q, low), P(p, low)], color, 1., 3.2);
    }
}

/// 높은 바닥의 끝에서 고속열차 선로까지. `s`는 GTX 안전문에서 멀어지는 쪽이다.
pub fn beyond(p: &Place, edge: f64, s: f64) {
    let &Place {
        b, mid, ends: [a, z], roof, ..
    } = p;
    let at = &|u: f64| edge + s * u;
    b.sweep(Mat::GRANITE, a, z, &[P(at(DONGTAN_DECK), LOW), P(at(FAR), LOW)], 0xa9a8a4, 1.6, 3.2);
    b.sweep(Mat::CEMENT, a, z, &[P3(at(FAR), -0.41, 0.3), P3(at(FAR), LOW, 0.6)], 0xa4a39d, 2., 3.2);
    b.sweep(
        Mat::BUMPS,
        a,
        z,
        &[P(at(DOORS - 0.9), LOW + 0.0105), P(at(DOORS - 0.6), LOW + 0.0105)],
        tint(0xfff0dc, 0.9),
        0.3,
        3.2,
    );
    b.sweep(
        Mat::LIGHT,
        a,
        z,
        &[P(at(DONGTAN_DECK), roof), P(at(DOORS - THICK), roof)],
        tint(0xc6c5c2, 0.75),
        1.,
        3.2,
    );
    // 안전문을 따라 끊김 없는 줄등이, 그 옆에 가로 등이 있다.
    b.sweep(
        Mat::STRIP,
        a,
        z,
        &[P(at(8.9), roof - 0.012), P(at(9.08), roof - 0.012)],
        0xf8faf8,
        1.,
        3.2,
    );
    let half = js::floor((z - a) / 2. / PITCH) + 1.;
    for k in js::range_to(-2. * half, 2. * half) {
        let d = mid + k * PITCH / 2.;
        if d > a + 0.8 && d < z - 0.8 {
            b.box_(Mat::STRIP, d, at(7.4), roof - 0.02, 1.16, 0.014, 0.26, 0xfafcfa);
        }
    }
    for k in js::range_to(-half, half) {
        let d = mid + (k + 0.5) * PITCH;
        if d > a + COLUMN.1 + 0.2 && d < z - COLUMN.1 - 0.2 {
            column(p, d, at(COLUMN.0));
        }
    }
    let gates = [-1., 1.].map(|way: f64| {
        js::range(4., half)
            .map(|k| way * k)
            .find(|k| !p.stairs(mid + k * PITCH - 3.4, mid + k * PITCH + 3.4, 1.8))
    });
    for k in js::range_to(-half, half) {
        let d = mid + k * PITCH;
        let (from, to) = (js::max(a + 0.2, d - PITCH / 2.), js::min(z - 0.2, d + PITCH / 2.));
        if gates.contains(&Some(k)) && from < d - GATES && to > d + GATES {
            railing(p, at, from, d - GATES);
            railing(p, at, d + GATES, to);
            row(p, at, d);
            // 두 방향의 승강장이 한 장면에 있다. `s`가 1이면 달리는 쪽의 승강장이다.
            guide(p, at(3.45 - 0.066), d, s);
            let beside = d - s * PITCH / 2.;
            if beside > a + COLUMN.1 + 0.2 && beside < z - COLUMN.1 - 0.2 {
                way_out(p, at(COLUMN.0), beside, s);
            }
            steps(p, at, d);
        } else if to > from + 0.5 {
            railing(p, at, from, to);
        }
    }
    doors(p, at);
    for d in [a, z] {
        let (u, v) = (DONGTAN_DECK, DOORS + THICK);
        b.box_(Mat::CEMENT, d, at((u + v) / 2.), (LOW + p.top) / 2., v - u, p.top - LOW, 0.28, 0xa4a8a7);
        let inside = if d == a { 0.17 } else { -0.17 };
        b.box_(
            Mat::PAINT,
            d + inside,
            at((u + v) / 2.),
            (LOW + roof) / 2.,
            v - u,
            roof - LOW,
            0.05,
            tint(PALE, 1.56),
        );
    }
}
/// 낮은 바닥에서 선 기둥. 세로 줄무늬가 둘러 있다.
fn column(p: &Place, d: f64, x: f64) {
    let &Place { b, floor, roof, .. } = p;
    let r = COLUMN.1;
    b.pole(Mat::PAINT, d, x, (LOW + roof) / 2., r, roof - LOW, tint(0x9d948c, 1.8));
    b.pole(Mat::BASE, d, x, LOW + 0.07, r + 0.012, 0.14, 0x8d8b87);
    b.face(Mat::SHADOW, d, x, LOW + 0.027, r * 4., r * 4., 0., 0xffffff, -HALF);
    let paint = tint(p.paint(d), 1.5);
    let (low, high) = (floor + 1.475, floor + 2.425);
    let n = js::round(r * js::PI / 0.13);
    let half = 0.52 * js::PI / n;
    let point = |t: f64, y: f64| b.coord(d + js::sin(t) * (r + 0.012), x + js::cos(t) * (r + 0.012), y);
    for k in js::range(0., n) {
        let t = 2. * js::PI * k / n;
        b.quad(
            Mat::PAINT,
            point(t - half, low),
            point(t + half, low),
            point(t + half, high),
            point(t - half, high),
            paint,
            1.,
        );
    }
}
/// 높은 바닥 끝의 둥근 스테인리스 난간. 위로 가는 계단의 옆벽이 있는 데서는 비운다.
fn railing(p: &Place, at: &dyn Fn(f64) -> f64, from: f64, to: f64) {
    let &Place { b, floor: f, .. } = p;
    let x = at(DONGTAN_DECK - 0.06);
    let parts = js::max(1., js::round((to - from) / 1.6));
    let place = |i: f64| from + (to - from) * i / parts;
    for i in js::range(0., parts) {
        let (u, v) = (place(i), place(i + 1.));
        if p.stairs(u, v, 0.) {
            continue;
        }
        for d in [u + 0.03, v - 0.03] {
            b.pole(Mat::STEEL, d, x, f + 0.475, 0.022, 0.95, RAIL);
        }
        for (h, r) in [(0.95, 0.024), (0.64, 0.013), (0.33, 0.013)] {
            b.pipe(Mat::STEEL, u, v, x, f + h, r, RAIL);
        }
    }
}
/// 개찰구 다섯 대: 검은 몸통에 은빛 앞뒤, 넓은 통로의 하나는 분홍이다. 그 위에 짙은 안내판이 걸린다.
fn row(p: &Place, at: &dyn Fn(f64) -> f64, d: f64) {
    let &Place { b, floor: f, roof, .. } = p;
    let (middle, long) = (3.45, 1.4);
    for (i, o) in [-2.1, -1.2, -0.3, 0.6, 1.9].into_iter().enumerate() {
        let (q, pink) = (d + o, i == 4);
        let steel = if pink { 0xd0609a } else { 0xb4b8ba };
        b.box_(Mat::BASE, q, at(middle), f + 0.5, long, 0.84, 0.15, 0x2a2c2f);
        b.box_(Mat::STEEL, q, at(middle), f + 0.95, long, 0.06, 0.19, 0x8f9496);
        for u in [middle - long / 2., middle + long / 2.] {
            b.box_(if pink { Mat::PAINT } else { Mat::STEEL }, q, at(u), f + 0.49, 0.06, 0.98, 0.2, steel);
            let out = if u < middle { -0.034 } else { 0.034 };
            b.box_(Mat::LIGHT, q, at(u + out), f + 0.78, 0.01, 0.09, 0.09, 0x45bd6a);
        }
        // 닫힌 날개.
        if i < 4 {
            let wide = [0.9, 0.9, 0.9, 1.3][i];
            for (from, k) in [(q + 0.1, 1.), (q + wide - 0.1, -1.)] {
                let leaf = wide / 2. - 0.13;
                b.box_(Mat::RUBBER, from + k * leaf / 2., at(middle), f + 0.72, 0.03, 0.26, leaf, 0x232527);
            }
        }
    }
    for o in [-1., 1.] {
        let q = d + o * (GATES - 0.04);
        b.pole(Mat::STEEL, q, at(middle - long / 2.), f + 0.475, 0.024, 0.95, RAIL);
        b.rod(
            Mat::STEEL,
            b.coord(q, at(middle - long / 2.), f + 0.95),
            b.coord(q, at(DONGTAN_DECK - 0.06), f + 0.95),
            0.024,
            RAIL,
            0.,
        );
        b.pole(Mat::STEEL, d + o * 1.4, at(middle), roof - 0.19, 0.015, 0.38, 0x3a3d40);
    }
    b.box_(Mat::PAINT, d, at(middle), roof - 0.55, 0.12, 0.34, 3.4, 0x2e3238);
}
/// 왼쪽에 맞춘 흰 글.
fn text(p: &Pen, words: &str, [x, y]: [f64; 2], size: f64, weight: u16, color: &str) {
    p.set_fill_style(css(color));
    p.set_text_align(Align::Left);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(true, words), weight, size));
    p.fill_text(words, x, y, None);
}
/// 개찰구 너머의 고속열차가 가는 곳. `way`가 1이면 하행이다.
fn places(way: f64) -> &'static [(&'static str, &'static str, f64)] {
    if way > 0. {
        &[("부산", "Busan", 330.), ("포항", "Pohang", 560.), ("진주", "Jinju", 790.), ("목포", "Mokpo", 1020.), ("여수EXPO", "YeosuEXPO", 1250.)]
    } else {
        &[("수서", "Suseo", 330.)]
    }
}
/// 개찰구 위 안내판의 앞면: 화살표, 열차 그림, 가는 곳.
fn guide(p: &Place, x: f64, d: f64, s: f64) {
    let way = p.dir * s;
    let name = if way > 0. { "dongtan-guide-down" } else { "dongtan-guide-up" };
    let key = sign(p.b, name, 1760., 160., 0.8, |c| {
        c.set_fill_style(css("#2e3238"));
        c.fill_rect(0., 0., 1760., 160.);
        arrow(c, 90., 82., 48., 0., "#ffffff");
        c.set_fill_style(css("#ffffff"));
        c.fill_rect(180., 30., 100., 100.);
        // 앞에서 본 열차.
        c.set_fill_style(css("#2e3238"));
        c.fill_rect(204., 44., 52., 58.);
        c.fill_rect(196., 112., 68., 6.);
        c.set_fill_style(css("#ffffff"));
        c.fill_rect(212., 54., 36., 20.);
        for lamp in [212., 240.] {
            c.fill_rect(lamp, 86., 8., 8.);
        }
        for (i, &(name, english, at)) in places(way).iter().enumerate() {
            if i > 0 {
                text(c, "·", [at - 62., 62.], 62., 700, "#ffffff");
            }
            text(c, name, [at, 62.], 68., 700, "#ffffff");
            text(c, english, [at, 122.], 34., 500, "#ffffff");
        }
        if way < 0. {
            text(c, "타는 곳", [1010., 80.], 76., 700, "#ffffff");
            text(c, "Tracks", [1270., 52.], 36., 500, "#ffffff");
            text(c, "乘车处 のりば", [1270., 108.], 34., 500, "#ffffff");
        }
    });
    p.b.face(key, d, x, p.roof - 0.55, 3.3, 0.3, -s * HALF, WHITE, 0.);
}
/// 개찰구 옆 기둥에 두른 노란 판. 개찰구가 늘 왼쪽에 있는 기둥이다.
fn way_out(p: &Place, x: f64, d: f64, s: f64) {
    let r = COLUMN.1 + 0.02;
    let (w, h) = (640., js::round(640. * 1.8 / (r * WRAP_ANGLE)));
    let key = sign(p.b, "dongtan-way-out", w, h, 0.5, |c| {
        const INK: &str = "#26282a";
        c.set_fill_style(css("#e6dc1e"));
        c.fill_rect(0., 0., w, h);
        arrow(c, w * 0.3, h * 0.25, w * 0.19, -HALF, INK);
        text(c, "나가는 곳", [w * 0.1, h * 0.52], w * 0.17, 700, INK);
        text(c, "Exit 出口", [w * 0.1, h * 0.64], w * 0.075, 500, INK);
        text(c, "고속열차 승강장을 통해", [w * 0.1, h * 0.76], w * 0.07, 700, INK);
        text(c, "나가실 수 있습니다.", [w * 0.1, h * 0.83], w * 0.07, 700, INK);
    });
    p.b.wrap(key, d, x, p.floor + 1.25, r, 1.8, -s * HALF, WHITE);
}
/// 개찰구 뒤에서 낮은 바닥으로 내려가는 네 단과 양쪽 손잡이.
fn steps(p: &Place, at: &dyn Fn(f64) -> f64, d: f64) {
    let &Place { b, floor: f, .. } = p;
    let rise = (f - LOW) / STEPS;
    let long = 2. * GATES - 0.1;
    for i in js::range(1., STEPS) {
        let (h, u) = (f - i * rise, DONGTAN_DECK + (i - 0.5) * TREAD);
        b.box_(Mat::GRANITE, d, at(u), (LOW + h) / 2., TREAD, h - LOW, long, 0xa3a29e);
        b.box_(Mat::PAINT, d, at(u + TREAD / 2. - 0.03), h + 0.002, 0.04, 0.012, long, 0x55585a);
    }
    let foot = DONGTAN_DECK + (STEPS - 1.) * TREAD + 0.1;
    for o in [-1., 1.] {
        let q = d + o * (GATES - 0.02);
        b.pole(Mat::STEEL, q, at(foot), LOW + 0.475, 0.024, 0.95, RAIL);
        for h in [0.95, 0.5] {
            b.rod(
                Mat::STEEL,
                b.coord(q, at(DONGTAN_DECK - 0.06), f + h),
                b.coord(q, at(foot), LOW + h),
                0.022,
                RAIL,
                0.,
            );
        }
    }
}
/// 고속열차 쪽 안전문: 회베이지 틀에 짙은 유리, 문마다 붉은 가로대. 그 위 밝은 벽에 구간의 색으로
/// 비스듬히 끊긴 긴 띠가 있다. 문짝은 움직이지 않는다.
fn doors(p: &Place, at: &dyn Fn(f64) -> f64) {
    let &Place {
        b,
        mid,
        ends: [a, z],
        roof,
        top,
        ..
    } = p;
    let (low, high) = (LOW + 0.1, LOW + 2.3);
    let sides = [at(DOORS - THICK), at(DOORS + THICK)];
    let frame = tint(0xa39b91, 1.5);
    p.bar(Mat::PAINT, sides, [LOW, low], tint(0x55585a, 1.));
    p.bar(Mat::PAINT, sides, [high, high + 0.2], frame);
    p.bar(Mat::PAINT, sides, [high + 0.2, top], tint(PALE, 1.6));
    let front = at(DOORS - THICK - 0.006);
    for h in [high + 0.2, high + 0.85] {
        b.sweep(Mat::BASE, a, z, &[P(front, h), P(front, h + 0.012)], 0x6c6863, 1., 3.2);
    }
    // 사진의 큰 문 두 짝과 붙박이 두 짝의 차례. 칸의 길이는 추정이다.
    const BAY: f64 = 2.4;
    let toward = if at(1.) > at(0.) { -1. } else { 1. };
    let count = js::floor((z - a) / 2. / BAY);
    for k in js::range_to(-count, count) {
        let d = mid + k * BAY;
        if d > a + 0.2 && d < z - 0.2 {
            b.box_(Mat::PAINT, d, at(DOORS), (low + high) / 2., 2. * THICK, high - low, 0.14, frame);
        }
        let c = d + BAY / 2.;
        if c - BAY / 2. < a || c + BAY / 2. > z {
            continue;
        }
        let (y, tall, long) = ((low + high) / 2., high - low, BAY - 0.14);
        b.face(Mat::DARK_GLASS, c, at(DOORS - 0.02), y, long, tall, toward * HALF, 0xffffff, 0.);
        b.face(Mat::TRACK_GLASS, c, at(DOORS + 0.02), y, long, tall, -toward * HALF, 0x66747a, 0.);
        if k.rem_euclid(4.) < 2. {
            b.box_(Mat::PAINT, c, at(DOORS - 0.05), LOW + 1.05, 0.03, 0.06, 1.3, tint(0xb02a2c, 1.3));
        }
    }
    let count = js::floor((z - a) / 2. / PITCH);
    for k in js::range_to(-count, count) {
        let d = mid + k * PITCH;
        if d - 4. < a || d + 4. > z {
            continue;
        }
        let paint = tint(p.paint(d), 1.5);
        let middle = (high + 0.85 + roof) / 2.;
        for (from, to, h, tall) in [(-3.6, 2.2, middle - 0.14, 0.11), (-2.2, 3.6, middle + 0.12, 0.17)] {
            let point = |t: f64, y: f64| b.coord(d + p.dir * (t + y * 1.6), at(DOORS - THICK - 0.012), h + y);
            b.quad(
                Mat::PAINT,
                point(from, -tall / 2.),
                point(to, -tall / 2.),
                point(to, tall / 2.),
                point(from, tall / 2.),
                paint,
                1.,
            );
        }
    }
}
/// 두 고속열차 선로 사이의 벽. 사진에는 안전문 너머가 어두워 보이지 않아 추정이다.
pub fn between(p: &Place, middle: f64) {
    p.bar(Mat::CEMENT, [middle - 0.08, middle + 0.08], [-0.41, p.top], tint(0x8f8f8b, 0.7));
}
/// GTX 선로 건너 벽의 역명판. 높은 바닥에 벽이 없어 여기에 걸며, 자리는 추정이다.
pub fn boards(p: &Place, [x, s]: [f64; 2], (board, w, h): (Mat, f64, f64)) {
    let [a, z] = p.ends;
    let count = js::floor((z - a) / 2. / 16.);
    for k in js::range_to(-count, count) {
        let d = p.mid + 8. + k * 16.;
        if d > a + w && d < z - w {
            p.b.face(board, d, x + s * 0.05, p.floor + 1.88, w, h, s * HALF, WHITE, 0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::split_side::split_aprons;

    /// 하행 승강장의 개찰구는 부산 쪽으로, 상행 승강장의 것은 수서로 이끈다. 이름은 서로 겹치지 않는다.
    #[test]
    fn the_guides_name_the_way_of_the_high_speed_trains() {
        assert_eq!(places(1.).first().map(|p| p.0), Some("부산"));
        assert_eq!(places(-1.).iter().map(|p| p.0).collect::<Vec<_>>(), ["수서"]);
        assert!(places(1.).windows(2).all(|w| w[1].2 - w[0].2 > 200.));
    }
    use crate::scene::way::{far_siding_at, gap_at, siding_at};
    use crate::seoul::network::Database;

    /// 동탄과 수서는 두 방향 모두 오른쪽, 성남과 구성은 왼쪽 문이 열린다.
    #[test]
    fn the_doors_open_towards_the_high_speed_roads() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for c in db.trunk("KoS") {
            for (name, side, layout) in [
                ("수서", 1., "island"),
                ("성남", -1., "side"),
                ("구성", -1., "side"),
                ("동탄", 1., "island"),
            ] {
                let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
                assert_eq!(c.door_side(st), side, "{name} {}", c.dir);
                assert_eq!(st.layout.as_deref(), Some(layout), "{name} {}", c.dir);
                let beside = [siding_at(&c, st.d), gap_at(&c, st.d) - far_siding_at(&c, st.d)];
                let width = [("수서", 0.), ("성남", 13.2), ("구성", 19.2), ("동탄", 13.7)].iter().find(|w| w.0 == name).unwrap().1;
                assert!(beside.iter().all(|x| (x - width).abs() < 0.01), "{name} {}: {beside:?}", c.dir);
            }
            // 고속열차의 두 선로는 가까이 나란하고, 승강장은 GTX와 그 사이에 들어간다.
            let st = c.stations.iter().find(|s| s.stop.code == "X111").unwrap();
            let (own, far, gap) = (siding_at(&c, st.d), far_siding_at(&c, st.d), gap_at(&c, st.d));
            assert!((3.6..4.3).contains(&(far - own)), "{own} {far}");
            let aprons = split_aprons(&c, st).unwrap();
            assert_eq!((aprons[0].left, aprons[1].right), (st.edge, gap - st.edge));
            assert!(aprons[0].left + FAR <= own - 1.69 && aprons[1].right - FAR >= far + 1.69);
        }
    }
}
