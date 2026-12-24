//! 4호선, 수인분당선, 9호선, 공항철도(K4 Kd K9 K9X Ke).
//!
//! 급행과 직통은 자기 점열이 아니라 각역 열차의 기준 선형을 달린다. OSM 관계에서 두
//! 열차의 점열은 통과역과 전용 승강장의 앞뒤 50~300 m에서만 다르고, 그 자리의 차이는
//! 각역 선로와 대피선의 간격이다.
use super::Shared;
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::scene::way::{gap_at, siding_at};
use crate::seoul::trunk::{main_road, siding};

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[];
/// 줄기 위를 달리는 구간. 한 줄에 하나.
pub const SHARED: &[Shared] = &[
    Shared::new("K4", "K4", "진접", "오이도").only(&["급행"]),
    Shared::new("Kd", "Kd", "청량리", "인천").only(&["급행"]),
    // 한대앞 뒤 370 m의 분기기부터 오이도 앞 300 m까지 두 노선은 같은 OSM 선로를 쓴다.
    // 역 자리도 4호선의 것이다. 오이도의 OSM 승강장(625745866, 625745863)은 4호선 역
    // 자리에서 -103~96 m, 수인분당선 역 자리에서 -77~127 m라 4호선 쪽이 가운데다.
    Shared::new("Kd", "K4", "한대앞", "오이도").beside(suin_road).only(&["일반"]).reach(200., 130.),
    // 청량리에서 740~2060 m는 경의중앙선과 같은 OSM 선로다. 두 역의 승강장은 서로 다르다.
    Shared::new("Kd", "Kc", "청량리", "왕십리").only(&["일반"]).reach(-740., -423.),
    Shared::new("K9", "K9", "개화", "중앙보훈병원").beside(siding).only(&["급행"]),
    Shared::new("K9X", "K9", "김포공항", "중앙보훈병원").beside(siding),
    Shared::new("Ke", "Ke", "서울역", "인천공항2터미널").beside(direct_road).only(&["직통"]),
];

/// 공항철도 일반열차에서 본 직통열차의 선로. 디지털미디어시티와 영종에서 바깥 두 선로로
/// 지난다(OSM 627050936, 627050937, 627050956, 627050957). 검암의 바깥 두 선로는 KTX가
/// 쓰던 것이라 직통열차도 안쪽으로 지난다. 서울역과 인천공항의 전용 승강장은 역 모형에
/// 직통열차가 설 선로가 없어 일반열차와 같은 선로에 둔다.
fn direct_road(c: &Course, d: f64) -> [f64; 2] {
    if c.nearest(d).stop.code == "A07" { main_road(c, d) } else { siding(c, d) }
}
/// 4호선에서 본 수인분당선의 선로. 한대앞에서는 네 선로의 바깥 둘(1, 4번), 오이도에서는
/// 안쪽 둘(2, 3번)에 서고 그 사이에서는 4호선과 같은 선로다.
fn suin_road(c: &Course, d: f64) -> [f64; 2] {
    let s = c.nearest(d);
    match s.stop.code.as_str() {
        // 상록수 쪽과 달월 쪽에서는 합치지 않고 나란히 나간다.
        "449" | "456" => {
            let x = siding_at(c, if apart(c, s, d) { s.d } else { d });
            [x, gap_at(c, d) - x]
        }
        _ => main_road(c, d),
    }
}
/// 한대앞의 상록수 쪽과 오이도의 달월 쪽. 두 노선의 선로 사이에 분기기가 없다.
fn apart(c: &Course, s: &Platform, d: f64) -> bool {
    let down = (d - s.d) * c.dir;
    if s.stop.code == "449" { down < 0. } else { down > 0. }
}

/// 검암의 청라 쪽. 역 중심에서 간 거리와 두 본선의 간격. 일반열차가 안쪽 승강장에서 바깥
/// 본선으로 나가고, 두 본선 사이에 유치선 네 가닥이 있다(OSM 233790949, 228171570).
const GEOMAM: [[f64; 2]; 11] = [
    [60., 4.2],
    [130., 4.6],
    [200., 13.4],
    [300., 27.4],
    [350., 28.4],
    [450., 26.7],
    [550., 22.6],
    [650., 14.7],
    [750., 8.2],
    [850., 4.5],
    [930., 4.2],
];
/// 점들을 지나는 매끄러운 곡선.
fn curve(points: &[[f64; 2]], x: f64) -> f64 {
    let last = points.len() - 1;
    let i = points[1..last].iter().filter(|p| p[0] <= x).count();
    let slope = |k: usize| {
        if k == 0 || k == last {
            return 0.;
        }
        (points[k + 1][1] - points[k - 1][1]) / (points[k + 1][0] - points[k - 1][0])
    };
    let ([a, p], [z, q]) = (points[i], points[i + 1]);
    let run = z - a;
    let t = js::min(1., js::max(0., (x - a) / run));
    let u = 1. - t;
    u * u * (1. + 2. * t) * p + t * t * (3. - 2. * t) * q + run * t * u * (u * slope(i) - t * slope(i + 1))
}
/// 공항철도에서 검암의 중심으로부터 청라 쪽으로 간 거리.
fn past_geomam(c: &Course, d: f64) -> Option<f64> {
    if c.line.code != "Ke" {
        return None;
    }
    let s = c.stations.iter().find(|s| s.stop.code == "A07")?;
    let out = (d - s.d) * c.dir;
    (out > 0. && out < GEOMAM[GEOMAM.len() - 1][0]).then_some(out)
}
/// 반대 선로까지의 거리. `own`은 역과 구간의 식이 낸 값이다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    let Some(out) = past_geomam(c, d) else { return own };
    let [a, z] = [GEOMAM[0][0], GEOMAM[GEOMAM.len() - 1][0]];
    mix(own, curve(&GEOMAM, out), smoothstep(0., 60., js::min(out - a, z - out)))
}
/// 대피선까지의 거리.
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    // 검암의 바깥 선로는 곧게 나가고, 일반열차의 선로가 거기로 다가간다. 끝은 way.rs의
    // 분기기 자리(승강장 끝에서 164 m)에 맞춘다.
    let s = c.nearest(d);
    if s.stop.code != "A07" || past_geomam(c, d).is_none() {
        return own;
    }
    let away = js::abs(d - s.d) - s.half;
    js::min(own, siding_at(c, s.d) * (1. - smoothstep(30., 164., away)))
}
