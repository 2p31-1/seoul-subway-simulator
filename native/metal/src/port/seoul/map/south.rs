//! 4호선, 수인분당선, 9호선, 공항철도(K4 Kd K9 K9X Ke).
//!
//! 급행과 직통은 자기 점열이 아니라 각역 열차의 기준 선형을 달린다. OSM 관계에서 두
//! 열차의 점열은 통과역과 전용 승강장의 앞뒤 50~300 m에서만 다르고, 그 자리의 차이는
//! 각역 선로와 대피선의 간격이다.
use super::Shared;
use crate::course::{Course, Platform, Track, TrackStop};
use crate::js;
use crate::lines::{Line, clamp, mix, smoothstep};
use crate::scene::gayang::PAIR;
use crate::scene::turnout::{platform_reach, turnout_end};
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use crate::seoul::lanes::mapped_spread;
use crate::seoul::track_spacing::spacing;
use crate::seoul::trunk::{REFUGE, beside_view, main_road, siding};
use std::collections::HashMap;
use std::sync::LazyLock;

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[
    "K9", "K9X", //
    "Ke",
    "K4", "Kd",
];
/// 각역 열차의 선로가 본선에서 갈라지는 역의 점열(seoul/map/roads.rs).
pub const ROADS: &[super::roads::Road] = &[];
/// 줄기 위를 달리는 구간. 한 줄에 하나.
pub const SHARED: &[Shared] = &[
    Shared::new("K4", "K4", "진접", "오이도").only(&["급행", REFUGE]),
    Shared::new("Kd", "Kd", "청량리", "인천").only(&["급행", REFUGE]),
    // 한대앞 뒤 370 m의 분기기부터 오이도 앞 300 m까지 두 노선은 같은 OSM 선로를 쓴다.
    // 역 자리도 4호선의 것이다. 오이도의 OSM 승강장(625745866, 625745863)은 4호선 역
    // 자리에서 -103~96 m, 수인분당선 역 자리에서 -77~127 m라 4호선 쪽이 가운데다.
    Shared::new("Kd", "K4", "한대앞", "오이도").beside(suin_road).only(&["일반"]).reach(HANYANG_END, OIDO_END),
    // 청량리에서 740~2060 m는 경의중앙선과 같은 OSM 선로다. 두 역의 승강장은 서로 다르다.
    // 청량리의 한 선로는 645 m에서 경의중앙선 하행과 만나므로 그 뒤에서만 옮겨 간다. 상행은 거기까지 그 하행 위다.
    // 왕십리 쪽은 앞 362 m의 분기기(OSM 778783883의 끝)에서 갈라진다. 그보다 일찍 옮기기 시작하면 두 레일이
    // 50 m 넘게 겹쳐 놓인다.
    Shared::new("Kd", "Kc", "청량리", "왕십리").only(&["일반"]).reach(-740., -378.).tapers([95., 50.]),
    Shared::new("K9", "K9", "개화", "중앙보훈병원").beside(siding).only(&["급행"]),
    Shared::new("K9X", "K9", "김포공항", "중앙보훈병원").beside(siding),
    // 직통열차는 디지털미디어시티와 영종에서 바깥 두 선로로 지난다(OSM 627050936, 627050937,
    // 627050956, 627050957). 시각표에서 직통열차는 이 두 역과 검암에서 2분씩 서 있는
    // 일반열차를 앞지르므로 검암에서도 바깥의 본선이다(OSM 관계는 안쪽을 지난다).
    // 서울역과 인천공항의 전용 승강장은 역 모형에 직통열차가 설 선로가 없어 일반열차와
    // 같은 선로에 둔다.
    Shared::new("Ke", "Ke", "서울역", "인천공항2터미널").beside(siding).only(&["직통"]),
];

/// 자기 선로로 옆을 달리는 계통. 한대앞의 상록수 쪽에서 두 노선은 분기기 없이 나란히 나간다.
pub const BESIDE: &[(&str, &[&str])] = &[("K4", &["Kd", "K1S"]), ("Kd", &["K4", "Kc", "Kf"]), ("Ke", &["Ka"]), ("Ka", &["Ke"])];

/// 4호선에서 본 수인분당선의 선로. 한대앞에서는 네 선로의 바깥 둘(1, 4번), 오이도에서는
/// 안쪽 둘(2, 3번)에 서고 그 사이에서는 4호선과 같은 선로다.
fn suin_road(c: &Course, d: f64) -> [f64; 2] {
    let s = c.nearest(d);
    match s.stop.code.as_str() {
        // 상록수 쪽과 달월 쪽에서는 합치지 않고 나란히 나간다.
        "449" | "456" => {
            if !apart(c, s, d) {
                return [siding_at(c, d), far_siding_at(c, d)];
            }
            let x = siding_at(c, s.d);
            [x, gap_at(c, d) - x]
        }
        _ => main_road(c, d),
    }
}
/// 한대앞의 중심에서 상록수 쪽으로 바깥 선로가 4호선과 나란한 거리. 수인분당선은 여기서부터
/// 200 m에 걸쳐 자기 선로로 옮겨 간다.
const HANYANG_END: f64 = 269.;
/// 오이도의 중심에서 달월 쪽으로 두 노선의 네 선로가 승강장 옆 그대로 나란한 거리. 수인분당선은 여기서부터
/// 자기 선로로 옮겨 간다. OSM의 바깥 두 가닥은 180 m까지 나란하다.
const OIDO_END: f64 = 130.;
/// 한대앞의 상록수 쪽과 오이도의 달월 쪽. 두 노선의 선로 사이에 분기기가 없다.
fn apart(c: &Course, s: &Platform, d: f64) -> bool {
    let down = (d - s.d) * c.dir;
    if s.stop.name == "한대앞" { down < 0. } else { down > 0. }
}

/// 그쪽에서 역이 그리는 옆 선로가 곧게 끝나는 거리.
fn parallel(c: &Course, s: &Platform, d: f64) -> Option<f64> {
    let end = if s.stop.name == "한대앞" { HANYANG_END } else { OIDO_END };
    (matches!(s.stop.code.as_str(), "449" | "456" | "K251") && apart(c, s, d)).then_some(end)
}

/// 섬식 승강장 바깥의 대피선이 본선에서 벌어진 거리. 역의 가운데에서 하행 쪽으로 10 m마다
/// [하행 대피선, 상행 대피선]이고, 양 끝은 0이다.
pub(super) struct Loops {
    from: f64,
    at: Vec<[f64; 2]>,
}
static LOOPS: LazyLock<HashMap<&'static str, Loops>> = LazyLock::new(|| {
    let mut out = Loops::table(include_str!("../../data/south-loops.txt"));
    let bend = GEOMAM.iter().skip_while(|r| r[3] == 0. && r[4] == 0.);
    let mut at: Vec<[f64; 2]> = bend.map(|r| [r[3], r[4]]).collect();
    while at[at.len() - 2..] == [[0.; 2]; 2] {
        at.pop();
    }
    let from = GEOMAM.iter().find(|r| r[3] != 0. || r[4] != 0.).expect("a loop")[0];
    at.insert(0, [0.; 2]);
    out.insert("A07", Loops { from: from - Loops::STEP, at });
    out
});
/// 검암은 바깥의 본선 둘이 곧고 일반열차가 안쪽 승강장으로 갈라진다. 열은 표의 머리에 적혀 있다.
static GEOMAM: LazyLock<Vec<[f64; 5]>> = LazyLock::new(|| {
    let rows = include_str!("../../data/geomam-roads.txt").lines().filter(|l| !l.starts_with('#'));
    rows.map(|l| {
        let row: Vec<f64> = l.split(' ').map(|v| v.parse().expect("a number")).collect();
        row.try_into().expect("five columns")
    })
    .collect()
});
/// 검암의 가운데에서 `t`만큼 간 자리의 값. 표의 밖은 None이다.
fn geomam(t: f64, column: usize) -> Option<f64> {
    let (from, to) = (GEOMAM[0][0], GEOMAM[GEOMAM.len() - 1][0]);
    if t <= from || t >= to {
        return None;
    }
    let i = (((t - from) / Loops::STEP) as usize).min(GEOMAM.len() - 2);
    let near = &GEOMAM[i.saturating_sub(1)..(i + 3).min(GEOMAM.len())];
    let points: Vec<[f64; 2]> = near.iter().map(|r| [r[0], r[column]]).collect();
    Some(curve(&points, t))
}
impl Loops {
    const STEP: f64 = 10.;
    /// scripts/seoul/south-loops.py가 만든 표를 역 번호마다 읽는다.
    pub(super) fn table(text: &'static str) -> HashMap<&'static str, Self> {
        let mut out: HashMap<&str, Loops> = HashMap::new();
        let mut code = "";
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            if let Some(next) = line.strip_prefix("@ ") {
                code = next;
                continue;
            }
            let row: Vec<f64> = line.split(' ').map(|v| v.parse().expect("a number")).collect();
            let [t, down, up] = row[..] else { panic!("{code}: {line}") };
            out.entry(code).or_insert(Loops { from: t, at: vec![] }).at.push([down, up]);
        }
        out
    }
    fn to(&self) -> f64 {
        self.from + (self.at.len() - 1) as f64 * Self::STEP
    }
    /// 이웃한 네 점을 지나는 매끄러운 값.
    pub(super) fn read(&self, t: f64, side: usize) -> f64 {
        if t <= self.from || t >= self.to() {
            return 0.;
        }
        let x = (t - self.from) / Self::STEP;
        let i = (x as usize).min(self.at.len() - 2);
        let v = |k: usize| self.at[k.min(self.at.len() - 1)][side];
        let (u, a, b) = (x - i as f64, v(i), v(i + 1));
        let (p, q) = ((b - v(i.saturating_sub(1))) / 2., (v(i + 2) - a) / 2.);
        let (u2, u3) = (u * u, u * u * u);
        js::max(0., a * (2. * u3 - 3. * u2 + 1.) + p * (u3 - 2. * u2 + u) + b * (3. * u2 - 2. * u3) + q * (u3 - u2))
    }
    /// 승강장 옆(가운데에서 `half`까지)에서 대피선까지의 거리. 역 모형은 두 섬의 너비가 같으므로
    /// 두 쪽의 평균이다.
    pub(super) fn hall(&self, half: f64) -> f64 {
        let near = js::through(-half, half, 10.).flat_map(|t| [self.read(t, 0), self.read(t, 1)]);
        let (sum, n) = near.fold((0., 0.), |(s, n), x| (s + x, n + 1.));
        sum / n
    }
    /// `side` 쪽(하행 쪽이 +)에서 두 대피선이 모두 본선에 닿은 자리까지.
    pub(super) fn end(&self, side: f64) -> f64 {
        if side < 0. { -self.from } else { self.to() }
    }
}
/// 4호선 오이도의 표는 수인분당선의 것이다. 그 역의 가운데가 4호선보다 28 m 정왕 쪽이라 표의 거리가 그만큼 길다.
const OIDO_SHIFT: f64 = 28.;
/// 오이도의 안쪽 두 가닥은 4.8 m 떨어져 있다. 구간의 보통 간격보다 이만큼 넓다.
const OIDO_PAIR: f64 = 0.95;
/// 오이도의 정왕 쪽. 4호선 하행의 기준 선형에서 잰 거리로, 열은 [역의 가운데에서 간 거리, 수인분당선 하행,
/// 수인분당선 상행, 4호선 상행]이다. 기준 선형이 갈라지는 자리를 길게 다듬은 것이라, 본선에서 벌어지는 폭으로
/// 셈하면 상행이 그 차이를 다 떠안아 반지름 157 m로 꺾인다. -270~-200 m는 OSM과 0.25 m 안이고, 승강장 끝까지는
/// 역의 너비에 닿는 고른 호, 분기기 앞은 다듬은 값이다.
const OIDO: [[f64; 4]; 24] = [
    [-340., 0., 4.42, 4.42],
    [-330., 0., 4.44, 4.44],
    [-320., 0., 4.45, 4.45],
    [-310., 0., 4.46, 4.47],
    [-300., 0.04, 4.49, 4.58],
    [-290., 0.17, 4.55, 4.86],
    [-280., 0.5, 4.75, 5.42],
    [-270., 0.96, 5.16, 6.27],
    [-260., 1.52, 5.73, 7.45],
    [-250., 2.18, 6.41, 8.91],
    [-240., 2.94, 7.18, 10.57],
    [-230., 3.78, 8.03, 12.25],
    [-220., 4.66, 8.92, 13.99],
    [-210., 5.56, 9.83, 15.74],
    [-200., 6.45, 10.74, 17.48],
    [-190., 7.27, 11.65, 19.15],
    [-180., 7.99, 12.46, 20.63],
    [-170., 8.61, 13.18, 21.92],
    [-160., 9.15, 13.78, 23.02],
    [-150., 9.59, 14.28, 23.92],
    [-140., 9.93, 14.68, 24.63],
    [-130., 10.18, 14.96, 25.15],
    [-120., 10.34, 15.14, 25.48],
    [-110., 10.41, 15.22, 25.62],
];
/// 표에서 하행의 두 선로가 갈라지기 시작하는 자리.
const OIDO_TOE: f64 = -310.;
/// 오이도의 정왕 쪽에서 [`OIDO`]의 세 값과, 본선의 보통 간격에서 표로 옮겨 온 몫.
fn oido(c: &Course, s: &Platform, d: f64) -> Option<([f64; 3], f64)> {
    let out = (d - s.d) * c.dir;
    let ends = OIDO[0][0]..=OIDO[OIDO.len() - 1][0];
    if c.line.code != "K4" || s.stop.code != "456" || !ends.contains(&out) {
        return None;
    }
    let read = |i: usize| curve(&OIDO.map(|r| [r[0], r[i]]), out);
    Some(([read(1), read(2), read(3)], smoothstep(OIDO[0][0], -300., out)))
}
/// 표대로 두면 역의 너비에서 지도의 값으로 옮겨 가는 60 m가 짧거나 지도의 꺾인 점이 남아, 대피선이 반지름
/// 230 m 아래로 급해지는 쪽. 승강장 옆에서 곧게 나와 두 호와 그 사이의 곧은 선으로 본선에 닿는다. 두 호는
/// 반지름 260 m 위에서 표에 가장 가까운 값을 고른 것이라 지도의 자리와는 다르다(망포의 매탄권선 쪽이 가장 멀어 6 m쯤).
struct Bend {
    code: &'static str,
    /// 하행의 앞쪽이 +1이다.
    side: f64,
    /// 두 대피선이 모두 본선에 닿은 자리. 역의 너비는 분기기의 끝을 물어 정해지므로 여기서 셈하지 않고 적어 둔다.
    end: f64,
    /// [하행 대피선, 상행 대피선]마다 [역의 가운데에서 꺾이기 시작하는 거리, 곧은 선의 각(rad), 첫 호의 반지름, 둘째 호의 반지름].
    roads: [[f64; 4]; 2],
}
#[rustfmt::skip]
const BENDS: [Bend; 30] = [
    Bend { code: "444", side: -1., end: 262., roads: [[112., 0.09, 450., 260.], [140., 0.115, 260., 260.]] },
    Bend { code: "444", side: 1., end: 242., roads: [[108., 0.115, 320., 260.], [116., 0.115, 260., 320.]] },
    Bend { code: "448", side: -1., end: 243., roads: [[108., 0.095, 260., 320.], [108., 0.11, 260., 450.]] },
    Bend { code: "448", side: 1., end: 273., roads: [[120., 0.085, 450., 320.], [128., 0.09, 320., 260.]] },
    Bend { code: "453", side: -1., end: 332., roads: [[152., 0.08, 700., 260.], [132., 0.08, 700., 450.]] },
    Bend { code: "453", side: 1., end: 284., roads: [[132., 0.09, 320., 260.], [108., 0.115, 260., 260.]] },
    Bend { code: "454", side: -1., end: 364., roads: [[172., 0.08, 700., 260.], [180., 0.08, 700., 320.]] },
    Bend { code: "454", side: 1., end: 252., roads: [[108., 0.115, 450., 320.], [116., 0.165, 450., 260.]] },
    Bend { code: "K232", side: -1., end: 264., roads: [[68., 0.08, 700., 320.], [84., 0.09, 700., 260.]] },
    Bend { code: "K232", side: 1., end: 256., roads: [[84., 0.1, 700., 260.], [92., 0.11, 700., 260.]] },
    Bend { code: "K233", side: -1., end: 180., roads: [[68., 0.205, 260., 260.], [72., 0.205, 260., 260.]] },
    Bend { code: "K233", side: 1., end: 271., roads: [[148., 0.13, 260., 320.], [104., 0.09, 700., 260.]] },
    Bend { code: "K237", side: -1., end: 189., roads: [[68., 0.215, 260., 260.], [76., 0.215, 260., 260.]] },
    Bend { code: "K237", side: 1., end: 209., roads: [[68., 0.13, 260., 450.], [96., 0.215, 260., 260.]] },
    Bend { code: "K241", side: -1., end: 237., roads: [[124., 0.215, 260., 260.], [120., 0.195, 260., 260.]] },
    Bend { code: "K241", side: 1., end: 181., roads: [[68., 0.215, 260., 260.], [68., 0.215, 260., 260.]] },
    Bend { code: "K246", side: -1., end: 268., roads: [[88., 0.09, 700., 260.], [76., 0.08, 450., 450.]] },
    Bend { code: "K246", side: 1., end: 304., roads: [[152., 0.1, 320., 260.], [92., 0.08, 700., 450.]] },
    Bend { code: "K249", side: -1., end: 245., roads: [[68., 0.08, 450., 260.], [72., 0.1, 450., 260.]] },
    Bend { code: "K249", side: 1., end: 244., roads: [[76., 0.095, 450., 260.], [72., 0.08, 320., 260.]] },
    Bend { code: "K258", side: 1., end: 350., roads: [[208., 0.145, 700., 260.], [180., 0.1, 700., 260.]] },
    Bend { code: "K260", side: -1., end: 199., roads: [[68., 0.11, 260., 450.], [68., 0.105, 260., 320.]] },
    Bend { code: "K262", side: -1., end: 242., roads: [[108., 0.105, 260., 260.], [68., 0.09, 700., 260.]] },
    Bend { code: "K262", side: 1., end: 241., roads: [[104., 0.105, 320., 260.], [68., 0.09, 700., 260.]] },
    Bend { code: "K267", side: -1., end: 223., roads: [[76., 0.105, 700., 260.], [72., 0.085, 450., 320.]] },
    Bend { code: "K267", side: 1., end: 223., roads: [[88., 0.12, 450., 260.], [68., 0.095, 700., 320.]] },
    Bend { code: "A04", side: -1., end: 174., roads: [[68., 0.2, 260., 260.], [68., 0.2, 260., 260.]] },
    Bend { code: "A04", side: 1., end: 174., roads: [[68., 0.2, 260., 260.], [68., 0.2, 260., 260.]] },
    Bend { code: "A072", side: -1., end: 175., roads: [[68., 0.155, 260., 320.], [68., 0.15, 260., 320.]] },
    Bend { code: "A072", side: 1., end: 174., roads: [[68., 0.19, 260., 260.], [68., 0.18, 260., 320.]] },
];
impl Bend {
    fn at(s: &Platform, out: f64) -> Option<&'static Self> {
        BENDS.iter().find(|b| b.code == s.stop.code && out * b.side > 0.)
    }
    /// 두 호가 끝나는 자리 셋: 첫 호의 끝, 둘째 호의 처음, 본선에 닿는 곳.
    fn joints(&self, hall: f64, up: bool) -> [f64; 3] {
        let [start, turn, near, far] = self.roads[up as usize];
        let first = start + near * turn;
        let second = first + js::max(0., hall / turn - (near + far) * turn / 2.);
        [first, second, second + far * turn]
    }
    /// 가운데에서 `away`만큼 나간 자리에서 본선까지의 거리.
    fn read(&self, hall: f64, up: bool, away: f64) -> f64 {
        let [start, turn, near, far] = self.roads[up as usize];
        let [first, second, toe] = self.joints(hall, up);
        if away <= start {
            hall
        } else if away < first {
            hall - (away - start) * (away - start) / (2. * near)
        } else if away < second {
            hall - near * turn * turn / 2. - (away - first) * turn
        } else if away < toe {
            (toe - away) * (toe - away) / (2. * far)
        } else {
            0.
        }
    }
}
/// 이 자리의 대피선이 표가 아니라 `BENDS`의 굽이로 나가는가.
pub fn bends(c: &Course, d: f64) -> bool {
    let s = c.nearest(d);
    loops_at(c, s).is_some() && Bend::at(s, (d - s.d) * c.dir).is_some()
}
/// 이 역의 표와, 표에 더할 거리.
fn loops_at(c: &Course, s: &Platform) -> Option<(&'static Loops, f64)> {
    if c.line.code == "K4" && s.stop.code == "456" {
        return Some((LOOPS.get("K258")?, OIDO_SHIFT));
    }
    let loops = LOOPS.get(s.stop.code.as_str()).filter(|_| s.siding.as_deref() == Some("inner"))?;
    Some((loops, 0.))
}
/// 섬식 승강장 바깥의 대피선이 자기 쪽 본선에서 떨어진 거리. 승강장 옆은 섬의 너비대로
/// 곧고, 승강장 끝에서 60 m에 걸쳐 OSM에서 잰 값으로 옮겨 간다. `up`은 상행 쪽인가.
fn loop_width(c: &Course, s: &Platform, d: f64, up: bool) -> Option<f64> {
    let (loops, shift) = loops_at(c, s)?;
    // 두 노선이 분기기 없이 나란히 나가는 쪽.
    if matches!(s.stop.code.as_str(), "449" | "456") && apart(c, s, d) {
        return None;
    }
    if let Some(([down, far, gap], on)) = oido(c, s, d) {
        return Some(if up { (gap - far) * on } else { down });
    }
    let hall = js::abs(siding_at(c, s.d));
    if let Some(bend) = Bend::at(s, (d - s.d) * c.dir) {
        return Some(bend.read(hall, up, js::abs(d - s.d)));
    }
    let away = js::abs(d - s.d) - platform_reach(c, s, d - s.d);
    Some(mix(hall, loops.read((d - s.d) * c.dir + shift, up as usize), smoothstep(5., 65., away)))
}

/// 공항철도는 김포공항을 떠나 5호선 송정~마곡의 굴 밑을 두 번 지난다. 5호선 높이는 공표값이다. 위아래
/// 두 층이던 공항철도의 두 선로가 여기서 같은 높이가 되고, 두 굴이 닿지 않게 레일을 8 m 넘게 낮춘
/// 추정이다. 김포공항에서 잰 거리와 레일 높이다.
const UNDER_LINE_5: [f64; 2] = [538., -19.5];
/// 9호선의 두 층은 공항시장 앞 336 m에서 한 높이가 된다. 거기서부터 두 선로가 한 아치 굴을 지나는 것이
/// 운전실 영상에 보인다(scene/seoul_tunnel.rs VAULTS). 레일 높이는 아래층에서 비탈 한도 안으로
/// 올라올 수 있는 만큼인 추정이다.
const ONE_VAULT: [f64; 2] = [336., -9.65];
/// 수인분당선은 왕십리의 서울숲 쪽에서 두 선로를 잇는 건널선(OSM 1465570747, 1465570748)과 구내로 가는
/// 갈림(1465570749), 행당지하보차도(379944883)의 위를 땅 가까이에서 지난 뒤에 굴로 내려간다(405479645,
/// 역에서 625 m). 내려가기 시작하는 자리(역에서 잰 거리)와 레일 높이는 중랑천 밑까지 `STEEPEST`로 닿게
/// 정한 추정이다. 이 값에서 레일은 갈림의 마디에서 경의중앙선보다 0.2 m, 지하보차도 위에서 1.4 m쯤 낮다.
const WANGSIMNI_BRINK: [f64; 2] = [205., 22.1];
/// 그 비탈의 한도. 본선에 허용되는 가장 급한 기울기가 35‰이고, 이 구간의 실제 값은 찾지 못했다.
const STEEPEST: f64 = 0.03498;
/// 보통의 한도보다 급한 비탈을 두는 구간의 두 끝과 그 한도.
pub fn steep(key: &str, stops: &[(&str, f64)]) -> Option<([f64; 2], f64)> {
    let at = |name: &str| stops.iter().find(|s| s.0 == name).map(|s| s.1);
    let (a, b) = (at("왕십리").filter(|_| key == "Kd")?, at("서울숲")?);
    Some(([js::min(a, b), js::max(a, b)], STEEPEST))
}
/// 금정의 앞뒤에서 4호선이 1호선과 같은 높이로 가는 구간. 두 노선을 잇는 건넘선 넷이 역에서 범계 쪽 154 m와
/// 산본 쪽 318 m 사이에서 4호선에 닿으므로(OSM 943468148, 496135089, 496135084, 496135085) 그 사이는 거의
/// 평평해야 한다. 범계 쪽 끝은 굴에서 30‰로 올라와 닿는 높이여서 1호선보다 0.35 m 낮고, 건넘선이 그만큼
/// 비스듬하다. 고가는 지도에서 467 m와 539 m부터이고, 1호선 위를 넘는 700 m 앞뒤에서 레일 사이가 8 m쯤 되게 오른다.
/// [역에서 산본 쪽으로 간 거리, 레일 높이]이며 높이와 비탈(29‰)은 추정이다.
const GEUMJEONG_LEVEL: [[f64; 2]; 3] = [[-150., 41.45], [325., 41.8], [725., 51.6]];
pub fn fit_profile(key: &str, stops: &[(&str, f64)], profile: &mut Vec<[f64; 3]>) {
    let at = |name: &str| stops.iter().find(|s| s.0 == name).map(|s| s.1);
    if let (Some(station), Some(sanbon)) = (at("금정").filter(|_| key == "K4"), at("산본")) {
        let way = js::sign(sanbon - station);
        // 범계 쪽 503 m의 낮은 점은 새 비탈이 거의 그대로 지나간다.
        profile.retain(|p| p[2] != 0. || !(-600. ..750.).contains(&((p[0] - station) * way)));
        profile.extend(GEUMJEONG_LEVEL.map(|[out, y]| [station + way * out, y, 0.]));
        profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
    }
    if let (Some(from), Some(to)) = (at("왕십리").filter(|_| key == "Kd"), at("서울숲")) {
        profile.push([from + js::sign(to - from) * WANGSIMNI_BRINK[0], WANGSIMNI_BRINK[1], 0.]);
        profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
    }
    if let (Some(gimpo), Some(market)) = (at("김포공항").filter(|_| key.starts_with("K9")), at("공항시장")) {
        profile.push([market + js::sign(gimpo - market) * ONE_VAULT[0], ONE_VAULT[1], 0.]);
        profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
    }
    let (Some(gimpo), Some(magok)) = (at("김포공항").filter(|_| key == "Ke"), at("마곡나루")) else { return };
    let way = js::sign(magok - gimpo);
    profile.push([gimpo + way * UNDER_LINE_5[0], UNDER_LINE_5[1], 0.]);
    profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
}
/// 두 선로가 역 사이에서 멀리 갈라지는 구간. `points`는 역 중심에서 하행 쪽으로 간 거리와
/// OSM에서 잰 간격이고, 양 끝 60 m에서 구간의 보통 간격으로 돌아온다. 어천~사리처럼
/// 2.3 m에서 9 m까지 흔들리는 곳은 지도의 오차로 보고 넣지 않았다.
struct Apart {
    line: &'static str,
    code: &'static str,
    points: &'static [[f64; 2]],
}
const APART: [Apart; 8] = [
    // 왕십리의 청량리 쪽. 상행은 승강장을 나와 OSM 782655749와 1465570750으로 경의중앙선 상행 선로에 닿고,
    // 405451628로 그것을 건너 하행 선로로 옮긴다. 지도의 꺾인 점은 반지름 200 m 남짓으로 둥글게 이었다.
    Apart {
        line: "Kd",
        code: "K210",
        points: &[
            [-430., 5.7],
            [-400., 6.05],
            [-380., 6.55],
            [-365., 7.1],
            [-350., 7.55],
            [-340., 7.55],
            [-330., 7.4],
            [-310., 7.03],
            [-290., 6.79],
            [-275., 6.68],
            [-260., 6.85],
            [-250., 7.3],
            [-240., 8.],
            [-230., 8.95],
            [-220., 9.85],
            [-210., 10.45],
            [-200., 10.75],
            [-185., 10.86],
            [-170., 11.],
            [-160., 11.35],
            [-150., 11.9],
            [-140., 12.45],
            [-130., 12.85],
            [-120., 13.],
            [-50., 13.],
        ],
    },
    // 왕십리의 서울숲 쪽. 상행은 승강장을 지나 OSM 1025048903과 405479643을 따라 경의중앙선 상행에서
    // 5 m 떨어져 곧게 가고 하행이 다가온다. 승강장 옆 65 m는 역의 너비대로고, 거기서 115 m까지는
    // 매끄럽게 이은 값이라 지도보다 최대 1.1 m 안쪽이다.
    Apart {
        line: "Kd",
        code: "K210",
        points: &[
            [5., 13.],
            [65., 13.],
            [75., 12.77],
            [85., 12.26],
            [95., 11.47],
            [105., 10.45],
            [115., 9.3],
            [125., 8.21],
            [135., 7.3],
            [145., 6.6],
            [155., 6.09],
            [165., 5.67],
            [175., 5.29],
            [185., 4.89],
            [195., 4.5],
            [205., 4.15],
            [215., 3.88],
            [225., 3.74],
            [285., 3.72],
        ],
    },
    // 개화의 김포공항 쪽. 승강장을 지난 두 선로가 건넘선을 지나 400 m에 걸쳐 모인다(OSM
    // 226245411과 226245430). 승강장 옆은 OSM에서 15.3 m지만 사진에서 어림한 폭(안전문
    // 사이 9~10 m)과 맞지 않아 역 모형의 너비를 쓰고, 거기서 160 m까지는 이은 값이다.
    Apart {
        line: "K9",
        code: "901",
        points: &[
            [100., 11.94],
            [130., 10.8],
            [160., 8.7],
            [200., 6.9],
            [250., 6.2],
            [300., 5.9],
            [350., 5.6],
            [400., 5.1],
            [450., 4.4],
            [510., 3.86],
        ],
    },
    // 검암의 계양 쪽과 청라 쪽. 역에 가까운 곳은 표(geomam-roads.txt)를 따른다. 청라 쪽의 두 본선
    // 사이에는 유치선 네 가닥이 있다(OSM 233790949, 228171570).
    Apart { line: "Ke", code: "A07", points: &[[-540., 4.2], [-475., 4.7], [-424., 9.2], [-374., 13.4], [-345., 13.8]] },
    Apart {
        line: "Ke",
        code: "A07",
        points: &[[300., 27.4], [350., 28.4], [450., 26.7], [550., 22.6], [650., 14.7], [750., 8.2], [850., 4.5], [930., 4.2]],
    },
    // 금정의 범계 쪽. 상행은 역 앞 2.1 km에서 하행과 갈라져 제 굴로 1호선 밑을 지나고, 1호선
    // 건너편에서 나온다(OSM 156815579와 195715990, 626510489와 626510488). 두 굴 사이가
    // 1.3 km 앞에서 100 m 만에 11 m 벌어지는 것은 지도의 꺾임으로 보고 둥글게 이었다. 승강장
    // 옆은 두 선로가 나란해야 하므로 역의 너비로 곧다(OSM과 1 m 안).
    Apart {
        line: "K4",
        code: "443",
        points: &[
            [-2260., 3.86],
            [-2180., 4.4],
            [-2100., 6.2],
            [-2000., 8.4],
            [-1900., 10.],
            [-1800., 11.4],
            [-1700., 12.6],
            [-1600., 13.2],
            [-1500., 13.6],
            [-1400., 13.9],
            [-1340., 14.6],
            [-1280., 17.6],
            [-1220., 22.3],
            [-1160., 26.4],
            [-1100., 29.4],
            [-1050., 31.4],
            [-1000., 32.7],
            [-950., 33.6],
            [-900., 34.4],
            [-850., 34.8],
            [-800., 34.9],
            [-750., 34.3],
            [-700., 33.],
            [-650., 31.7],
            [-600., 31.4],
            [-550., 32.2],
            [-500., 33.7],
            [-450., 36.2],
            [-400., 39.4],
            [-350., 42.5],
            [-300., 44.1],
            [-250., 42.6],
            [-200., 39.6],
            [-150., 36.7],
            [-115., 36.6],
            [-50., 36.57],
        ],
    },
    // 금정의 산본 쪽. 두 선로는 1호선 양쪽에서 저마다의 고가로 올라 산본 앞에서 만난다
    // (OSM 943477893과 156815572, 943477894와 226702951). 지도의 꺾인 점은 상행이 반지름 230 m
    // 위가 되게 고르게 이었고, 지도에서 최대 1.2 m 떨어진다. 표는 역의 너비가 곧은 곳에서
    // 시작해야 한다. 승강장 밖에서 시작하면 이미 줄어든 간격과 섞여 상행이 안쪽으로 꺾였다가 나온다.
    Apart {
        line: "K4",
        code: "443",
        points: &[
            [50., 36.57],
            [115., 36.6],
            [170., 37.15],
            [220., 37.5],
            [300., 37.2],
            [330., 36.74],
            [350., 36.77],
            [370., 37.69],
            [390., 40.05],
            [410., 44.07],
            [430., 49.49],
            [450., 55.72],
            [470., 62.1],
            [490., 68.08],
            [510., 73.27],
            [530., 77.42],
            [550., 80.42],
            [570., 82.27],
            [590., 83.08],
            [610., 82.95],
            [630., 82.03],
            [650., 80.48],
            [670., 78.46],
            [690., 76.15],
            [710., 73.63],
            [730., 70.97],
            [750., 68.15],
            [770., 65.1],
            [790., 61.8],
            [810., 58.18],
            [830., 54.25],
            [850., 49.99],
            [870., 45.39],
            [890., 40.44],
            [910., 35.18],
            [930., 29.68],
            [950., 24.14],
            [970., 18.81],
            [990., 14.05],
            [1010., 10.17],
            [1030., 7.36],
            [1050., 5.62],
            [1070., 4.79],
            [1090., 4.56],
            [1110., 4.62],
            [1130., 4.73],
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
    /// 이 노선의 줄과 그 역의 거리. 거리마다 묻는 값이라 역은 한 번만 찾는다.
    struct Rows(Vec<(&'static Apart, f64)>);
    let find = || {
        let rows = APART.iter().filter(|p| p.line == c.line.code);
        Rows(rows.filter_map(|p| Some((p, c.stations.iter().find(|s| s.stop.code == p.code)?.d))).collect())
    };
    c.shape.peek(find).0.iter().find_map(|&(p, at)| {
        let out = (d - at) * c.dir;
        (out > p.points[0][0] && out < p.points[p.points.len() - 1][0]).then_some((p, out))
    })
}
/// 4호선이 남태령과 선바위 사이에서 좌우 통행을 바꾸는 자리에서 떨어진 거리. 두 선로는
/// 서로 다른 굴로 위아래로 엇갈린다(OSM 1041617770은 층 -3, 1041617771은 -2).
fn from_change(c: &Course, d: f64) -> f64 {
    c.track.change_at.map_or(f64::INFINITY, |at| js::abs(d - at))
}
/// 반대 선로가 기준 선로보다 높은 만큼. 엇갈리는 자리에서 상행이 위로 지난다. 7 m와 앞뒤
/// 길이는 추정이다. 기준 선로의 비탈 0.13%를 더해도 가장 급한 곳이 3%를 넘지 않는 길이다.
pub fn fit_rise(c: &Course, d: f64) -> f64 {
    7. * (1. - smoothstep(60., 440., from_change(c, d)))
}
/// 두 선로가 저마다의 노반이나 고가를 갖는 곳. 상판 둘의 끝이 닿지 않는 간격부터다.
pub fn own_decks(c: &Course, d: f64) -> bool {
    match &*c.line.code {
        "K4" => apart_at(c, d).is_some_and(|(p, _)| p.code == "443") && gap_at(c, d) > 7.,
        // 한대앞의 사리 쪽에서는 벌어진 두 선로 사이로 4호선이 고가로 올라간다.
        "Kd" => c.stations.iter().find(|s| s.stop.name == "한대앞").is_some_and(|s| (-1200. ..-360.).contains(&((d - s.d) * c.dir))) && gap_at(c, d) > 7.,
        _ => false,
    }
}
/// 금정의 범계 쪽에서 두 선로가 저마다의 굴에 드는 곳. 범계 앞에서는 두 굴이 한 상자로 모인다. 모이는
/// 자리의 모양은 추정이다.
const BORES: f64 = -2050.;
pub fn own_bores(c: &Course, d: f64) -> bool {
    c.line.code == "K4" && apart_at(c, d).is_some_and(|(p, out)| p.code == "443" && (BORES..0.).contains(&out))
}
/// 한 상자가 두 굴로 갈라지는 거리.
pub fn bores_part(c: &Course) -> Option<f64> {
    let s = c.stations.iter().find(|s| s.stop.code == "443").filter(|_| c.line.code == "K4")?;
    Some(s.d + BORES * c.dir)
}
/// 반대 선로까지의 거리. `own`은 역과 구간의 식이 낸 값이다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    let own = mapped_spread(c, d, own);
    // 동작대교의 거더와 아치는 두 선로가 나란한 것으로 지었다. OSM은 4.3~5.3 m로 흔들린다.
    let own = if c.line.code == "K4" { mix(4.8, own, super::solo::off_bridge(c, d)) } else { own };
    // 좌우 부호가 바뀌는 점에서 0을 지나야 상행 선로가 옆으로 뛰지 않는다.
    let own = own * smoothstep(0., 60., from_change(c, d));
    let s = c.nearest(d);
    if c.line.code == "K4" && s.stop.code == "456" {
        // 달월 쪽에서 간격이 줄면 여기서 재는 수인분당선의 상행이 하행을 가로지른다.
        if apart(c, s, d) {
            return gap_at(c, s.d);
        }
        if let Some(([.., gap], on)) = oido(c, s, d) {
            return mix(own - 2. * siding_at(c, d), gap, on);
        }
        // 4호선은 바깥 두 가닥이다. 상행 쪽의 폭은 따로 잰 값이다.
        let down = siding_at(c, d);
        let up = if d == s.d { down } else { loop_width(c, s, d, c.dir > 0.).unwrap_or(down) };
        return own - down + up + OIDO_PAIR * down / siding_at(c, s.d);
    }
    // 송파나루의 두 방향은 지도에서 20 m 넘게 떨어진 저마다의 굴로 지난다. 앱은 앞뒤를 한 굴로 잇되,
    // 상행 급행이 승강장 끝에서 꺾이지 않게 길게 모은다. 각역 열차가 거기서 갈라진다. 모이는
    // 길이는 추정이다.
    if c.line.code.starts_with("K9") && s.siding.as_deref() == Some("flank") {
        let away = js::abs(d - s.d);
        let aside = -nine_loop(&s.stop.code, s);
        return spacing(c, d) + (island(s.width) + aside) * (1. - smoothstep(66., 290., away)) - aside * spread(&s.stop.code, s, (d - s.d) * c.dir, away - s.half);
    }
    let far = apart_at(c, d).map_or(own, |(p, out)| {
        let [a, z] = [p.points[0][0], p.points[p.points.len() - 1][0]];
        mix(own, curve(p.points, out), smoothstep(0., 60., js::min(out - a, z - out)))
    });
    let out = (d - s.d) * c.dir;
    match geomam(out, 2).filter(|_| s.stop.code == "A07") {
        Some(gap) => mix(far, gap, smoothstep(0., 60., js::min(out - GEOMAM[0][0], GEOMAM[GEOMAM.len() - 1][0] - out))),
        None => far,
    }
}
/// 섬식 승강장의 폭에서 두 선로 사이에 더해지는 거리. way.rs의 island_width와 같다.
fn island(width: Option<f64>) -> f64 {
    clamp(js::or(width.unwrap_or(0.), 8.), 7.4, 11.4) - 0.92
}
/// 9호선 각역 열차에서 본 급행 선로까지의 거리(승강장 옆). 섬이 없는 역은 두 선로가 붙어 있다.
fn nine_loop(code: &str, stop: &TrackStop) -> f64 {
    match (code, stop.siding.as_deref()) {
        ("907", Some("outer")) => PAIR,
        // 승강장 폭에서 두 선로의 중심까지.
        (_, Some("outer")) => 4.15 + island(stop.width),
        (_, Some("through")) => 4.15,
        // 송파나루는 섬이 가운데 있고 급행이 바깥을 지난다.
        (_, Some("flank")) => -4.15,
        _ => 0.,
    }
}
/// 각역 선로가 승강장 끝에서 벌어져 있는 거리와 본선에 닿는 거리(m). 두 선로가 붙어 있는 역은
/// OSM에서 잰 값이다: 사평, 삼성중앙, 삼전, 송파나루의 여덟 자리에서 55~80 m에 걸쳐
/// 모이고, 앞뒤가 같은 송파나루에서는 분기점이 역에서 154~159 m다.
/// 갈라진 구간의 가운데는 사평과 삼성중앙에서 역의 가운데보다 10 m 남짓 개화 쪽이다.
/// 섬을 사이에 두고 9~12 m 벌어지는 역은 자료가 없어 way.rs의 분기기 자리를 쓴다. 12.2 m인
/// 마곡나루와 동작에서 가장 급한 곳이 반지름 약 270 m다.
///
/// 사평(승강장 끝에서 7 m와 35 m)과 삼성중앙 앞쪽(31 m)의 지도 분기점은 두 선로가 4 m 벌어지기에
/// 너무 가까워 따르지 않는다. 삼전은 앞쪽(하행의 진행 방향)만 272 m로 멀다(OSM 650568207).
/// `side`는 하행의 앞쪽이 +다.
fn loop_ends(code: &str, stop: &TrackStop, side: f64) -> [f64; 2] {
    match (code, stop.siding.as_deref()) {
        (_, Some("outer")) => [24., 164.],
        ("931", _) if side > 0. => [205., 285.],
        _ => [10., 90.],
    }
}
/// 승강장 끝에서 `away`만큼 나간 자리에서 각역 선로가 벌어진 몫.
fn spread(code: &str, stop: &TrackStop, side: f64, away: f64) -> f64 {
    let [from, to] = loop_ends(code, stop, side);
    1. - smoothstep(from, to, away)
}
/// 9호선의 곧은 선로는 급행이 달리는 안쪽 두 가닥(송파나루는 바깥)이고, 각역 열차가 승강장
/// 앞에서 갈라져 나간다. OSM의 삼전은 급행 두 가닥이 곧고 각역 두 가닥이 양옆으로 벌어진다.
/// 마곡나루, 가양, 선유도, 샛강, 동작은 OSM에 본선 두 가닥만 있어 같은 모양으로 추정했다.
pub fn aside(line: &Line, track: &Track, half: &dyn Fn(&TrackStop) -> f64, d: f64) -> f64 {
    let near = track.stops.iter().min_by(|a, b| js::abs(a.d - d).total_cmp(&js::abs(b.d - d)));
    let Some(s) = near.filter(|s| s.siding.is_some()) else { return 0. };
    let code = &line.stops[s.i].code;
    -nine_loop(code, s) * spread(code, s, d - s.d, js::abs(d - s.d) - half(s)) * track.opposite.unwrap_or(1.)
}
/// 검암의 하행 본선을 배치의 자리에서 옮기는 거리(배치의 좌표). 그 밖에서는 0이다. 기준 선형은 일반열차의
/// 중심선에 놓이므로(pairs.rs의 `hold`) 일반열차는 그대로 두고 본선만 옮긴다. 일반열차까지 비키면 상행과의 사이가 3.2 m까지
/// 좁아진다. 승강장 옆에서는 섬의 폭을 두 쪽의 평균으로 두므로, 지도의 본선까지 남는 거리를 이것이 메운다.
pub fn straight_main(c: &Course, d: f64) -> f64 {
    let s = c.nearest(d);
    if c.line.code != "Ke" || s.stop.code != "A07" {
        return 0.;
    }
    geomam((d - s.d) * c.dir, 1).unwrap_or(0.)
}
/// 반대쪽 대피선까지의 거리. 자료가 없으면 좌우 대칭인 `own`이다.
pub fn fit_far(c: &Course, d: f64, own: f64) -> f64 {
    let s = c.nearest(d);
    if d == s.d {
        return own;
    }
    let out = if s.siding.as_deref() == Some("outer") { -1. } else { 1. };
    loop_width(c, s, d, c.dir > 0.).map_or(own, |x| gap_at(c, d) + out * x)
}
/// 대피선 분기기의 끝(m). 자료가 없는 역은 `own`이다.
pub fn fit_turnout(c: &Course, s: &Platform, side: f64, own: f64) -> f64 {
    // 급행이 지나는 분기기는 각역 열차의 것이다.
    if c.line.code == "K9X" {
        let (down, at, way) = c.track.lane.as_ref().map_or((c, s.d, side), |lane| (&*lane.course, lane.reference(s.d), -side));
        if let Some((trunk, at, _)) = beside_view(down, at) {
            return s.d + side * js::abs(turnout_end(trunk, trunk.nearest(at), way) - at);
        }
    }
    if c.line.code.starts_with("K9") && nine_loop(&s.stop.code, s) != 0. {
        return own + side * (loop_ends(&s.stop.code, s, side * c.dir)[1] - 164.);
    }
    // 옆 선로가 끝나는 곳에서 장면의 토막도 나뉘어야 난간이 선로를 가로지르지 않는다.
    if let Some(end) = parallel(c, s, s.d + side) {
        return s.d + side * end;
    }
    if c.line.code == "K4" && s.stop.code == "456" && side * c.dir < 0. {
        return s.d - side * OIDO_TOE;
    }
    if let Some(bend) = Bend::at(s, side * c.dir).filter(|_| loops_at(c, s).is_some()) {
        return s.d + side * bend.end;
    }
    if let Some((loops, shift)) = loops_at(c, s) {
        return s.d + side * (loops.end(side * c.dir) - side * c.dir * shift);
    }
    own
}
/// 대피선까지의 거리.
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    let s = c.nearest(d);
    let away = js::abs(d - s.d) - s.half;
    if c.line.code == "K9" {
        let wide = nine_loop(&s.stop.code, s);
        if wide != 0. {
            return wide * spread(&s.stop.code, s, (d - s.d) * c.dir, away);
        }
    }
    // 한대앞의 상록수 쪽은 네 선로가 약 570 m 나란하다. 역이 그리는 옆 선로는 HANYANG_END까지
    // 곧고, 그 뒤는 구내(hanyang_yard.rs)와 옆 계통의 선로가 잇는다. 오이도의 달월 쪽도 같다.
    if let Some(end) = parallel(c, s, d).filter(|_| d != s.d) {
        // 토막의 끝도 옆 선로의 것이다. 거기서 0을 주면 마지막 1 m에서 레일이 본선까지 옆으로 꺾인다. 바깥 토막의 난간은 끝에서 1e-6 m
        // 떨어진 데서 재므로(way.rs의 `inside`) 여유는 그보다 작아야 한다. 같으면 반올림에 따라 난간이 옆 선로를 가로지른다.
        return if js::abs(d - s.d) < end + 1e-7 { siding_at(c, s.d) } else { 0. };
    }
    let side = if s.siding.as_deref() == Some("outer") { 1. } else { -1. };
    // 지하역은 OSM의 자리가 흐려서 섬의 너비를 바꾸지 않는다.
    if d == s.d {
        let hall = loops_at(c, s).filter(|_| s.outside).map(|(loops, _)| loops.hall(s.half));
        return hall.map_or(own, |x| x * side);
    }
    if let Some(x) = loop_width(c, s, d, c.dir < 0.) {
        return x * side;
    }
    own
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;
    use std::collections::HashMap;
    use std::sync::Arc;

    /// 한대앞의 상록수 쪽과 오이도의 달월 쪽에서 옆 선로는 끝나는 자리까지 곧고, 그 너머에는 없다.
    #[test]
    fn the_inner_roads_of_oido_stay_straight_to_their_end() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let [down, up] = db.trunk("K4");
        for c in [down, up] {
            for (code, end, way) in [("449", HANYANG_END, -1.), ("456", OIDO_END, 1.)] {
                let s = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                let side = way * c.dir;
                let road = |t: f64| siding_at(&c, s.d + side * t);
                assert!(js::abs(road(end - 1.)) > 3., "{code} {:+}: {:.2}", c.dir, road(end - 1.));
                assert!(js::abs(road(end) - road(end - 1.)) < 1e-6, "{code} {:+}: {:.2}", c.dir, road(end));
                assert!(js::abs(fit_turnout(&c, s, side, 0.) - (s.d + side * end)) < 1e-6, "{code} {:+}", c.dir);
                assert!(js::abs(road(end + 1.)) < 1e-6, "{code} {:+}: {:.2}", c.dir, road(end + 1.));
                // 난간이 두 토막에서 재는 자리.
                assert!(js::abs(road(end - 1e-6) - road(end - 1.)) < 1e-6, "{code} {:+}: {:.2}", c.dir, road(end - 1e-6));
                assert!(js::abs(road(end + 1e-6)) < 1e-6, "{code} {:+}: 난간이 옆 선로를 가로지름 {:.2}", c.dir, road(end + 1e-6));
            }
        }
    }

    /// 급행이 달리는 선로는 각역 선로가 갈라지는 곳에서도 다듬은 본선 그대로다.
    #[test]
    fn the_express_road_of_line_9_runs_straight() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let [local, _] = db.trunk("K9");
        let mut track = (*local.track).clone();
        track.stops.iter_mut().for_each(|s| s.siding = None);
        let track = Arc::new(track);
        let main = Course::new(&local.line, 1., &HashMap::from([("K9".to_string(), [track.clone(), track])]));
        let mut seen = 0_usize;
        for s in local.stations.iter().filter(|s| nine_loop(&s.stop.code, s) != 0.) {
            seen += 1;
            let (mut most, mut wide) = (0f64, 0f64);
            for k in -300..=300 {
                let d = s.d + k as f64;
                let x = siding(&local, d)[0];
                let p = local.place(d, x * local.layout_sign(d), 0.);
                let mut at = d;
                let mut q = main.frame(at);
                for _ in 0..8 {
                    at += (p.x - q.x) * q.dx + (p.z - q.z) * q.dz;
                    q = main.frame(at);
                }
                most = most.max((p.x - q.x).hypot(p.z - q.z));
                wide = wide.max(x.abs());
            }
            println!("{}: 급행이 본선에서 {most:.3} m, 두 선로 사이 {wide:.2} m", s.stop.name);
            assert!(most < 0.3 && wide > 4., "{}: {most} {wide}", s.stop.name);
            assert!((nine_loop(&s.stop.code, s) - siding(&local, s.d)[0]).abs() < 1e-9);
        }
        assert!(seen > 0, "각역 선로가 갈라지는 역이 없다");
    }
    /// 대피선은 승강장 끝에서 멀어질수록 본선에 다가가고, 분기기 끝에서 닿는다.
    #[test]
    fn the_refuge_roads_reach_the_main_line() {
        for (code, loops) in LOOPS.iter() {
            assert!(loops.from < 0. && loops.to() > 0., "{code}: {}..{}", loops.from, loops.to());
            for side in [0, 1] {
                assert_eq!([loops.from, loops.to()].map(|t| loops.read(t, side)), [0.; 2], "{code}");
                assert!((8. ..15.5).contains(&loops.read(0., side)), "{code}");
                let most = (-200..200).map(|t| (loops.read(t as f64 + 1., side) - loops.read(t as f64, side)).abs()).fold(0., f64::max);
                assert!(most < 0.26, "{code}: {most}");
            }
        }
    }
    /// 적어 둔 끝이 두 호가 본선에 닿는 자리와 맞는다.
    #[test]
    fn the_bends_end_where_they_say() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for bend in &BENDS {
            let [c, _] = db.trunk(if bend.code.starts_with('4') { "K4" } else if bend.code.starts_with('K') { "Kd" } else { "Ke" });
            let s = c.stations.iter().find(|s| s.stop.code == bend.code).unwrap();
            let hall = siding_at(&c, s.d).abs();
            let toe = [false, true].map(|up| bend.joints(hall, up)[2]).into_iter().fold(0., f64::max);
            assert!((0. ..1.5).contains(&(bend.end - toe)), "{} {}: {} {toe}", bend.code, bend.side, bend.end);
        }
    }
    /// 승강장에 드는 선로가 급하게 꺾이지 않는다. 반지름은 앞뒤 10 m의 방향에서 잰다.
    #[test]
    fn the_roads_into_the_islands_bend_gently() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        type Road = fn(&Course, f64) -> f64;
        let all: &[(&str, Road)] = &[("하행 옆", siding_at), ("상행 옆", far_siding_at), ("상행", gap_at)];
        let own = [("443", 40, 330, &all[2..], 400.), ("443", 330, 1100, &all[2..], 210.), ("456", -330, -60, all, 400.)];
        let bends = BENDS.iter().map(|b| if b.side > 0. { (b.code, 0, 380, &all[..2], 210.) } else { (b.code, -380, 0, &all[..2], 210.) });
        for (code, from, to, roads, least) in own.into_iter().chain(bends) {
            let [c, _] = db.trunk(if code.starts_with('4') { "K4" } else if code.starts_with('K') { "Kd" } else { "Ke" });
            let s = c.stations.iter().find(|s| s.stop.code == code).unwrap();
            for (name, road) in roads {
                let at = |t: i32| {
                    let d = s.d + t as f64;
                    c.place(d, road(&c, d) * c.layout_sign(d), 0.)
                };
                let (most, spot) = (from..=to).step_by(5).fold((0f64, 0), |best, t| {
                    let [a, b, z] = [at(t - 10), at(t), at(t + 10)];
                    let turn = ((z.z - b.z).atan2(z.x - b.x) - (b.z - a.z).atan2(b.x - a.x)).sin().abs() / (b.x - a.x).hypot(b.z - a.z);
                    if turn > best.0 { (turn, t) } else { best }
                });
                println!("{} {name}: 가장 급한 곳 R {:.0} m, {spot:+} m", s.stop.name, 1. / most);
                assert!(most < 1. / least, "{} {name} {spot}: R {:.0}", s.stop.name, 1. / most);
            }
        }
    }
    /// 검암의 일반열차 두 선로는 저마다의 중심선에 있고, 상행 열차가 달리는 자리도 같다. 하행이 중심선에서 0.96 m 비켜
    /// 두 선로의 사이가 3.2 m까지 좁았다.
    #[test]
    fn the_local_roads_at_geomam_keep_to_their_own_lines() {
        use crate::seoul::map::centre::{across, centre};
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let [c, back] = db.trunk("Ke");
        let s = c.stations.iter().find(|s| s.stop.code == "A07").unwrap();
        let mut bad = vec![];
        for t in (-30..=30).map(|k| f64::from(k) * 10.) {
            let d = s.d + t;
            let down = c.frame(d);
            let up = c.place(d, gap_at(&c, d) * c.layout_sign(d), 0.);
            for (name, p) in [("down", &down), ("up", &up)] {
                let road = centre("Ke", name);
                let off = across(road, road.nearest([p.x, p.z]), [p.x, p.z], [down.dx, down.dz]).map_or(f64::INFINITY, |(_, x)| x.abs());
                if off > 0.1 {
                    bad.push(format!("{name} {t:+}: 중심선에서 {off:.2} m"));
                }
            }
            let own = back.frame(c.length - d);
            let (apart, off) = ((up.x - down.x).hypot(up.z - down.z), (own.x - up.x).hypot(own.z - up.z));
            // 두 차체가 스치지 않을 간격(lanes.rs의 `spreads`).
            if apart < c.line.train.width + 0.6 || off > 0.05 {
                bad.push(format!("{t:+}: 사이 {apart:.2} m, 상행 열차의 자리와 {off:.2} m"));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// 검암의 바깥 본선은 갈라지는 곳에서도 꺾이지 않는다. 지도의 본선도 2도 굽는 계양 쪽 370 m가 가장 급하다.
    #[test]
    fn the_main_line_at_geomam_runs_straight() {
        use crate::seoul::map::centre::{across, centre};
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let [c, _] = db.trunk("Ke");
        let s = c.stations.iter().find(|s| s.stop.code == "A07").unwrap();
        for up in [false, true] {
            let points: Vec<_> = (-30..34)
                .map(|k| {
                    let d = s.d + k as f64 * 15.;
                    let x = if up { far_siding_at(&c, d) } else { siding_at(&c, d) };
                    c.place(d, x * c.layout_sign(d), 0.)
                })
                .collect();
            let heads: Vec<f64> = points.windows(2).map(|w| (w[1].z - w[0].z).atan2(w[1].x - w[0].x)).collect();
            let most = heads.windows(2).map(|w| ((w[1] - w[0] + 9. * std::f64::consts::PI) % (2. * std::f64::consts::PI) - std::f64::consts::PI).abs() / 15.).fold(0., f64::max);
            println!("검암 {}: 가장 급한 곳 R {:.0} m", if up { "상행 본선" } else { "하행 본선" }, 1. / most);
            assert!(most < 1. / 1000., "{most}");
        }
        // 곧기만 하고 지도에서 벗어나지 않게, 하행 본선은 제 중심선과도 견준다.
        let road = centre("Ke", "검암-down");
        let mut bad = vec![];
        for t in (-35..=30).map(|k| f64::from(k) * 10.) {
            let d = s.d + t;
            let (p, way) = (c.place(d, siding_at(&c, d) * c.layout_sign(d), 0.), c.frame(d));
            let off = across(road, road.nearest([p.x, p.z]), [p.x, p.z], [way.dx, way.dz]).map_or(f64::INFINITY, |(_, x)| x.abs());
            if off > 0.4 {
                bad.push(format!("{t:+}: 중심선에서 {off:.2} m"));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
