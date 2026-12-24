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
/// 각역 열차의 선로가 본선에서 갈라지는 역의 점열(seoul/map/roads.rs).
pub const ROADS: &[super::roads::Road] = &[];
/// 줄기 위를 달리는 구간. 한 줄에 하나.
pub const SHARED: &[Shared] = &[
    Shared::new("K4", "K4", "진접", "오이도").only(&["급행"]),
    Shared::new("Kd", "Kd", "청량리", "인천").only(&["급행"]),
    // 한대앞 뒤 370 m의 분기기부터 오이도 앞 300 m까지 두 노선은 같은 OSM 선로를 쓴다.
    // 역 자리도 4호선의 것이다. 오이도의 OSM 승강장(625745866, 625745863)은 4호선 역
    // 자리에서 -103~96 m, 수인분당선 역 자리에서 -77~127 m라 4호선 쪽이 가운데다.
    Shared::new("Kd", "K4", "한대앞", "오이도").beside(suin_road).only(&["일반"]).reach(HANYANG_END, 130.),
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
/// 한대앞의 중심에서 상록수 쪽으로 바깥 선로가 4호선과 나란한 거리. 수인분당선은 여기서부터
/// 200 m에 걸쳐 자기 선로로 옮겨 간다. way.rs의 분기기 자리(승강장 끝에서 164 m)다.
const HANYANG_END: f64 = 269.;
/// 한대앞의 상록수 쪽과 오이도의 달월 쪽. 두 노선의 선로 사이에 분기기가 없다.
fn apart(c: &Course, s: &Platform, d: f64) -> bool {
    let down = (d - s.d) * c.dir;
    if s.stop.name == "한대앞" { down < 0. } else { down > 0. }
}

/// 두 선로가 역 사이에서 멀리 갈라지는 구간. `points`는 역 중심에서 하행 쪽으로 간 거리와
/// OSM에서 잰 간격이고, 양 끝 60 m에서 구간의 보통 간격으로 돌아온다. 어천~사리처럼
/// 2.3 m에서 9 m까지 흔들리는 곳은 지도의 오차로 보고 넣지 않았다.
struct Apart {
    line: &'static str,
    code: &'static str,
    points: &'static [[f64; 2]],
}
const APART: [Apart; 3] = [
    // 검암의 계양 쪽. 바깥 본선이 먼저 벌어지고 일반열차는 역 앞 350 m에서 안쪽으로 든다.
    Apart {
        line: "Ke",
        code: "A07",
        points: &[
            [-540., 4.2],
            [-475., 4.7],
            [-424., 9.2],
            [-374., 13.4],
            [-345., 13.8],
            [-299., 11.5],
            [-249., 8.4],
            [-200., 6.3],
            [-110., 4.2],
        ],
    },
    // 검암의 청라 쪽. 일반열차가 안쪽 승강장에서 바깥 본선으로 나가고, 두 본선 사이에
    // 유치선 네 가닥이 있다(OSM 233790949, 228171570).
    Apart {
        line: "Ke",
        code: "A07",
        points: &[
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
        ],
    },
    // 한대앞의 사리 쪽. 4호선의 두 선로가 가운데를 지난다(OSM 833822496, 700350356).
    Apart {
        line: "Kd",
        code: "K251",
        points: &[
            [-1300., 4.2],
            [-1120., 8.6],
            [-1025., 10.7],
            [-925., 15.4],
            [-825., 20.6],
            [-760., 24.6],
            [-690., 25.4],
            [-600., 25.2],
            [-400., 25.6],
            [-200., 26.8],
            [0., 26.8],
        ],
    },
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
/// 이 자리가 드는 갈라진 구간과, 거기서 역 중심으로부터 하행 쪽으로 간 거리.
fn apart_at(c: &Course, d: f64) -> Option<(&'static Apart, f64)> {
    APART.iter().filter(|p| p.line == c.line.code).find_map(|p| {
        let s = c.stations.iter().find(|s| s.stop.code == p.code)?;
        let out = (d - s.d) * c.dir;
        (out > p.points[0][0] && out < p.points[p.points.len() - 1][0]).then_some((p, out))
    })
}
/// 4호선이 남태령과 선바위 사이에서 좌우 통행을 바꾸는 자리에서 떨어진 거리. 두 선로는
/// 서로 다른 굴로 위아래로 엇갈린다(OSM 1041617770은 층 -3, 1041617771은 -2).
fn from_change(c: &Course, d: f64) -> f64 {
    c.track.change_at.map_or(f64::INFINITY, |at| js::abs(d - at))
}
/// 반대 선로가 기준 선로보다 높은 만큼. 엇갈리는 자리에서 상행이 위로 지난다. 7 m와 앞뒤
/// 길이는 추정이고, 비탈은 가장 급한 곳이 3%쯤이다.
pub fn fit_rise(c: &Course, d: f64) -> f64 {
    7. * (1. - smoothstep(60., 410., from_change(c, d)))
}
/// 반대 선로까지의 거리. `own`은 역과 구간의 식이 낸 값이다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    // 좌우 부호가 바뀌는 점에서 0을 지나야 상행 선로가 옆으로 뛰지 않는다.
    let own = own * smoothstep(0., 60., from_change(c, d));
    let Some((p, out)) = apart_at(c, d) else { return own };
    let [a, z] = [p.points[0][0], p.points[p.points.len() - 1][0]];
    mix(own, curve(p.points, out), smoothstep(0., 60., js::min(out - a, z - out)))
}
/// 안쪽 상행 선로까지의 거리. 자료가 없으면 좌우 대칭인 `own`이다.
pub fn fit_far(_: &Course, _: f64, own: f64) -> f64 {
    own
}
/// 대피선 분기기의 끝(m). 자료가 없는 역은 `own`이다.
pub fn fit_turnout(_: &Course, _: &Platform, _: f64, own: f64) -> f64 {
    own
}
/// 대피선까지의 거리.
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    let s = c.nearest(d);
    let away = js::abs(d - s.d) - s.half;
    // 한대앞의 상록수 쪽은 네 선로가 약 570 m 나란하다. 역이 그리는 옆 선로는 분기기
    // 자리(way.rs, 승강장 끝에서 164 m)까지 곧고, 그 뒤는 구내(hanyang_yard.rs)가 잇는다.
    if s.stop.name == "한대앞" && d != s.d && apart(c, s, d) {
        return if away < 164. { siding_at(c, s.d) } else { 0. };
    }
    // 검암의 바깥 선로는 곧게 나가고, 일반열차의 선로가 거기로 다가간다.
    if s.stop.code == "A07" && apart_at(c, d).is_some() {
        return js::min(own, siding_at(c, s.d) * (1. - smoothstep(30., 164., away)));
    }
    own
}
