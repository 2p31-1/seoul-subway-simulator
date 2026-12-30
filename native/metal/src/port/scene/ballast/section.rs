//! 자갈 도상의 수치와 단면. 길이는 미터이고 높이는 레일 윗면에서 잰다. 자갈의 꼴, 크기, 색을 고칠 때는 이 파일만 본다.
//! 장면의 다른 것에 기대지 않는다.
use crate::js;

/// 침목 사이의 거리.
pub(super) const TIE_PITCH: f64 = 0.625;
/// 레일의 가운데.
pub(super) const RAIL: f64 = 0.751;
/// 침목의 가운데에서 자갈이 침목 옆면에 닿는 데까지. 침목은 너비가 0.26 m이고 위로 좁아진다.
pub(super) const TIE_SIDE: f64 = 0.118;
/// 돌을 놓는 간격. 가까운 꼴과 먼 꼴. KR C-14060의 22.4~63 mm를 따르고, 먼 돌은 드물어서 크다.
pub(super) const GRAIN: f64 = 0.045;
pub(super) const GRAIN_AWAY: f64 = 0.078;
/// 간격에 곱하는 돌의 반지름: 가장 작은 것과 더해지는 폭.
pub(super) const SIZE: [f64; 2] = [0.46, 0.3];
pub(super) const SIZE_AWAY: [f64; 2] = [0.40, 0.18];
/// 색이 갈리는 돌의 몫과 바탕색에 곱하는 값: 붉은 갈색, 어두운 회색, 흰 돌. 나머지는 바탕색이다.
pub(super) static MIXED: [(f64, [f64; 3]); 3] = [(0.2, [1.16, 0.95, 0.80]), (0.14, [0.70, 0.71, 0.74]), (0.08, [1.30, 1.30, 1.27])];
/// 레일 옆의 쇳가루가 빛깔마다 줄이는 몫.
pub(super) const RUST: [f64; 3] = [0.10, 0.36, 0.54];
/// 침목 폭 안의 돌은 쇳가루와 먼지로 갈색이고, 어깨의 돌은 깨끗해 밝다(구로 27484, 세류 27563, 여주 27565).
/// 바탕색에 곱한다. `look.rs`의 `seoul-ballast`와 `seoul-yard-ballast`도 같은 값을 쓴다.
pub(super) const INNER: [f64; 3] = [0.93, 0.84, 0.74];
pub(super) const OUTER: [f64; 3] = [1.10, 1.10, 1.09];
/// 비탈의 발치 밖에 흩어진 돌이 나가는 거리와, 침목 한 칸에 드는 수(가까운 꼴, 먼 꼴). 추정이다.
pub(super) const STRAY: [f64; 2] = [1.98, 2.36];
pub(super) const STRAYS: [usize; 2] = [16, 4];
/// 침목 끝의 윗면을 덮은 돌: 덮는 안쪽 끝, 침목 윗면의 높이, 한쪽 끝에 드는 수(가까운 꼴, 먼 꼴).
/// 도원(25512)과 백마(52876)에서 침목의 끝은 어깨에서 흘러든 돌에 반쯤 묻힌다. 수는 추정이다.
pub(super) const BURIED: f64 = 1.03;
pub(super) const TIE_END: f64 = -0.181;
pub(super) const BURYING: [usize; 2] = [15, 6];
/// 이보다 높이 떠 있는 노반은 다리나 고가로 보고 발치 밖에 흩어진 돌을 놓지 않는다. 추정이다.
pub(super) const HIGH: f64 = 1.5;
/// 1호선과 3호선, 경춘선과 경의중앙선, 경강선의 바탕색. 경강선은 여주(27565)의 돌이 희어 더 밝다. 밝기는 추정이다.
/// 신길(27897)과 도원(25512)에서 선로 사이의 돌은 빨강이 파랑의 1.4배쯤(선형)이다. 빛의 색이 섞인 값이라 추정이다.
pub(super) const BROWNISH: u32 = 0xa7a099;
pub(super) const GREY: u32 = 0xaaa9a5;
/// 2호선의 지상. 용답(26597)의 선로 사이는 어두운 회색이다. 밝기는 추정이다.
pub(super) const DARK_GREY: u32 = 0x9d9a95;
pub(super) const WHITISH: u32 = 0xc0bfba;
/// 넓은 자갈 바닥을 부르는 쪽이 주는 흔한 색과, 돌 모형이 덮인 본선에 견준 밝기.
pub(super) const FLOOR_ASKED: u32 = 0xb9b2a4;
pub(super) const FLOOR: f64 = 0.85;
/// 본선 노반의 색. 자갈 사진에 곱한다.
pub const BED_TONE: u32 = 0xa99f92;
/// 자갈 사진의 평균색(선형 0.421, 0.404, 0.344)에서 색조만 옮긴 값. 붉은 돌이 섞인 만큼 붉어진 모형을 바닥의 색조로
/// 되돌린다. 바닥이 돌과 같은 밝기로 보이는 몫은 `look.rs`의 `stone_light`에 있고, `heap/matching.rs`가 둘을 견준다.
pub(super) const PICTURE: [f64; 3] = [0.413, 0.402, 0.357];
/// 돌의 면이 위쪽으로 돌려 놓은 노멀의 몫. 해를 등진 면이 바닥과 달리 검게 꺼지지 않게 한다. 빛의 셈으로 맞춘 값이다.
pub(super) const LEVELLED: f64 = 0.3;
/// 침목 사이의 돌 끝이 옆 침목의 윗면보다 높은 만큼(가까운 꼴, 먼 꼴). 0보다 크면 멀리서 비스듬히 볼 때 돌이 침목을
/// 가려, 돌이 없는 바닥과 침목이 보이는 몫이 달라진다. 침목의 윗면은 세마(52853)와 의왕(52898)에서 돌에 가리지 않는다.
pub(super) const OVER_TIES: [f64; 2] = [0., -0.006];
/// 침목 윗면의 높이. `concrete_mould`의 모서리다.
pub(super) fn tie_top(x: f64) -> f64 {
    const TOP: [[f64; 2]; 5] = [[0., -0.1934], [0.296, -0.1934], [0.538, -0.161], [0.993, -0.161], [1.228, -0.179]];
    let x = x.abs();
    let i = TOP.iter().position(|p| p[0] >= x).unwrap_or(TOP.len() - 1).max(1);
    let ([a, y], [b, h]) = (TOP[i - 1], TOP[i]);
    y + (h - y) * js::min(1., (x - a) / (b - a))
}

/// 침목 사이의 무더기를 한 묶음으로 놓는 칸의 수. 묶음마다 거리를 재어 가까운 꼴과 먼 꼴을 바꾼다.
pub(super) const BUNCH: i64 = 10;
/// 가까운 꼴과 먼 꼴이 바뀌는 거리와, 바닥의 그림만 남는 거리.
pub(super) const CLOSE: f64 = 9.;
pub(super) const AWAY_FAR: f64 = 32.;
/// 옆 선로는 먼 꼴만 쓴다. 거리는 묶음의 가운데에서 잰다.
pub(super) const BESIDE_BUNCH: i64 = 20;
pub(super) const BESIDE_FAR: f64 = 32.;

/// 옆 선로의 침목이 어깨에 드는 거리와, 둔덕이 다 서는 거리.
pub(super) const BESIDE_TIES: [f64; 2] = [3., 3.4];
/// 한 자갈로 메우는 두 선로의 가운데 사이. KR C-14030은 5 m까지 메우는 것을 원칙으로 한다.
pub(super) const PAIR: f64 = 5.;

// Main track, in metres. The grain size is independent of the rail batch
// length. Darken the ballast next to sleeper ends and under the rail feet,
// leaving the less contaminated stone on the shoulders a little lighter.
//
// 자갈은 침목 윗면(레일 자리 -0.161, 끝 -0.179, 가운데 -0.193 m)의 바로 밑까지 찬다. 세마(52853)와 의왕(52898),
// 청평(18913)에서 침목은 윗면만 보인다. 이 단면은 분기기처럼 옆에 다른 선로가 붙은 곳의 것이고, 다른 곳에서는
// 침목 끝의 바깥에 `HEAP_PROFILE`의 둔덕이 선다. 침목 사이의 높이는 사진에서 읽은 추정이다.
#[rustfmt::skip]
pub(super) const BED_PROFILE: [[f64; 3]; 23] = [
    [-2.04, -0.414, 0.50], [-1.93, -0.405, 0.72], [-1.70, -0.335, 0.96], [-1.54, -0.262, 1.08], [-1.38, -0.202, 1.10],
    [-1.24, -0.182, 1.04], [-1.08, -0.189, 0.94], [-0.89, -0.202, 0.78], [-0.75, -0.218, 0.54], [-0.59, -0.204, 0.77],
    [-0.36, -0.198, 0.95], [0., -0.198, 0.89], [0.36, -0.198, 0.95],
    [0.59, -0.204, 0.77], [0.75, -0.218, 0.54], [0.89, -0.202, 0.78], [1.08, -0.189, 0.94], [1.24, -0.182, 1.04],
    [1.38, -0.202, 1.10], [1.54, -0.262, 1.08], [1.70, -0.335, 0.96], [1.93, -0.405, 0.72], [2.04, -0.414, 0.50],
];
/// 침목 끝 바깥의 꼴. `HEAP_PROFILE`의 몇째 값을 쓰는지이기도 하다.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Form {
    Mound = 1,
    /// 옆 선로까지 이어진 자갈.
    Joined = 2,
    /// 둔덕이 없는 굴의 어깨.
    Flat = 3,
}
/// 침목 끝 바깥의 둔덕과 비탈: 레일 가운데에서의 거리와 `Form`마다의 높이.
///
/// 국가철도공단 KR C-14030(2025-12-29) 4.2.2와 해설 1의 그림 1~3, 시속 200 km 이하의 장대레일: 침목 끝에서 0.30 m에
/// 어깨 윗면보다 0.10 m 높은 마루를 두고, 어깨는 0.45 m 이상, 바깥 비탈은 1:1.6이다. 어깨 윗면을 침목 끝 윗면과
/// 같은 높이(-0.180 m)로 본 것과 이어진 자갈의 높이는 추정이다.
/// 굴에는 둔덕을 두지 않는다(같은 해설의 그림 10). 합정~홍대입구(2019-11)와 잠실~잠실새내(2019-09)의 사진에서도
/// 어깨가 솟은 데 없이 낮게 이어진다. 실제로는 벽의 턱까지 차지만 여기서는 야외와 같은 자리에서 끝낸다.
pub(super) const HEAP_PROFILE: [[f64; 4]; 7] = [
    [1.24, -0.182, -0.182, -0.182],
    [1.38, -0.126, -0.150, -0.192],
    [1.54, -0.080, -0.136, -0.198],
    [1.70, -0.180, -0.133, -0.200],
    [1.93, -0.324, -0.136, -0.344],
    [2.04, -0.414, -0.140, -0.414],
    [JOINED, -0.414, -0.172, -0.414],
];
/// 옆 선로까지 이어진 자갈이 닿는 거리. 두 선로의 것이 가운데에서 엇갈려 겹친다.
pub(super) const JOINED: f64 = 2.56;

/// 구로 27484·세류 27563. 침목 끝의 골에서 밝은 마루를 지나 바깥 비탈이 어두워지고,
/// 흩돌이 닿는 발치에서는 넓은 자갈 바닥에 가까워진다. 반사율의 상대값은 추정이다.
/// 돌 모형과 그 아래 단면 모두 선로 중심에서 같은 거리를 쓴다.
pub(super) fn mound_light(x: f64) -> f64 {
    let x = x.abs();
    let ramp = |a: f64, b: f64| {
        let t = ((x - a) / (b - a)).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    1. - 0.29 * ramp(BURIED, 1.24) + 0.40 * ramp(1.24, 1.54) - 0.37 * ramp(1.54, 1.82)
        + 0.20 * ramp(1.82, 2.08)
}

/// 둔덕이 `share`만큼 선 곳의 높이.
pub(super) fn heap_height(x: f64, share: f64, form: Form) -> f64 {
    let x = x.abs();
    let low = surface_height(x);
    if x <= HEAP_PROFILE[0][0] {
        return low;
    }
    let k = form as usize;
    let i = HEAP_PROFILE.iter().position(|p| p[0] >= x).unwrap_or(HEAP_PROFILE.len() - 1);
    let (p, q) = (HEAP_PROFILE[i - 1], HEAP_PROFILE[i]);
    let t = js::min(1., (x - p[0]) / (q[0] - p[0]));
    low + (p[k] + (q[k] - p[k]) * t - low) * share
}

pub(super) fn surface_height(x: f64) -> f64 {
    for i in 10..BED_PROFILE.len() {
        let [right, y, _] = BED_PROFILE[i];
        if x > right {
            continue;
        }
        let [left, h, _] = BED_PROFILE[i - 1];
        return h + (y - h) * (x - left) / (right - left);
    }
    BED_PROFILE[BED_PROFILE.len() - 1][1]
}
