//! 경의중앙선, 경춘선, 서해선(Kc KcS KcD KcN Kf KfG Ki).
//!
//! 땅 위의 선로 간격은 OSM에서 잰 표(data/gyeongui-spread.txt)를 따른다. 대곡~강매에는
//! 경의중앙선, 서해선, 서울역 계통의 여섯 선로가 나란하고, 세 계통이 모두 경의중앙선
//! 하행에서 잰 같은 값으로 자리를 찾는다.
use super::Shared;
use super::spread::Spread;
use crate::course::{Course, Platform, elevation};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::scene::way::{gap_at, siding_at};

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[];
/// 각역 열차의 선로가 본선에서 갈라지는 역의 점열(seoul/map/roads.rs).
pub const ROADS: &[super::roads::Road] = &[];
/// 용문에서 지평으로 가는 열차는 하행 본선을 달리다 지평 앞 건넘선에서 4번 선로로 들어간다(OSM).
const DOWN_MAIN: [[f64; 2]; 21] = [
    [55389.1, 8803.2], [55525.1, 8726.5], [55572.6, 8708.4], [55616.3, 8696.0], [55653.0, 8689.3],
    [55656.8, 8688.6], [55711.7, 8684.1], [55760.0, 8685.3], [55815.3, 8689.4], [55874.4, 8697.5],
    [55918.3, 8707.6], [55975.1, 8725.5], [56024.0, 8744.8], [56077.9, 8772.7], [56139.0, 8812.8],
    [56170.6, 8837.2], [56686.1, 9232.0], [56980.1, 9456.4], [57036.3, 9500.0], [57066.6, 9528.6],
    [57150.2, 9587.0],
];
pub fn to_jipyeong(leg: &mut Vec<[f64; 2]>) {
    let at = |p: [f64; 2]| leg.iter().position(|q| *q == p).expect("no such point before Jipyeong");
    let (from, to) = (at([54881.0, 9086.7]), at([57196.9, 9627.2]));
    leg.splice(from + 1..to, DOWN_MAIN);
}
/// 줄기 위를 달리는 구간. 한 줄에 하나. 바깥으로 더 가는 길이는 OSM의 분기 자리다.
pub const SHARED: &[Shared] = &[
    Shared::new("KcS", "Kc", "문산", "강매").beside(seoul_roads).reach(160., 187.),
    Shared::new("KcD", "KcN", "임진강", "임진강"),
    Shared::new("Ki", "Kc", "일산", "능곡").beside(seohae_roads).reach(160., 300.),
    Shared::new("Kf", "Kc", "회기", "중랑").reach(743., 371.),
    Shared::new("KfG", "Kf", "상봉", "춘천").reach(110., 160.),
    // 중랑을 지나는 급행만 본선을 달리고, 나머지는 승강장이 있는 옆 선로에 선다.
    Shared::new("Kc", "Kc", "문산", "지평").beside(jungnang_mains).only(PASSING),
    Shared::new("Kf", "Kf", "청량리", "춘천").beside(jungnang_mains).only(PASSING),
];
const PASSING: &[&str] = &["중랑 통과"];

/// 표의 열.
const BACK: usize = 0;
const SEOHAE: [usize; 2] = [1, 2];
const SEOUL: [usize; 2] = [3, 4];
/// 표의 끝과 굴 앞에서 식의 값으로 옮겨 가는 길이. 추정.
const EASE: f64 = 80.;

fn spread(c: &Course) -> &Spread {
    c.memo.peek(|| Spread::read(c, include_str!("../../data/gyeongui-spread.txt")))
}
fn seohae_roads(c: &Course, d: f64) -> [f64; 2] {
    inner(c, d, SEOHAE)
}
fn seoul_roads(c: &Course, d: f64) -> [f64; 2] {
    inner(c, d, SEOUL)
}
/// 경의중앙선에서 갈라져 그 안쪽을 달리는 두 선로. 갈라지기 전에는 줄기의 선로다.
fn inner(c: &Course, d: f64, columns: [usize; 2]) -> [f64; 2] {
    let [down, up] = columns.map(|k| column(c, d, k).map_or(0., |x| if x < 0.02 { 0. } else { x }));
    [down, gap_at(c, d) - up]
}
/// 역마다 승강장을 따라 고른 표의 값. 승강장 끝선은 역에 하나라서 간격도 하나여야 한다.
struct Platforms(Vec<[Option<f64>; 5]>);
/// 승강장 끝에서 역 사이의 값으로 옮겨 가는 길이. 추정.
const THROAT: f64 = 100.;
fn column(c: &Course, d: f64, k: usize) -> Option<f64> {
    let along = spread(c).at(d, k).map(|(x, _)| x);
    let s = c.nearest(d);
    let out = js::abs(d - s.d) - s.half - 12.;
    if out >= THROAT {
        return along;
    }
    let mean = |s: &Platform, k: usize| {
        let at = |i: i32| spread(c).at(s.d + i as f64 / 4. * s.half, k).map(|(x, _)| x);
        (-4..=4).map(at).sum::<Option<f64>>().map(|sum| sum / 9.)
    };
    let held = c.memo.peek(|| Platforms(c.stations.iter().map(|s| std::array::from_fn(|k| mean(s, k))).collect())).0[s.index][k];
    match (held, along) {
        (Some(held), Some(along)) => Some(mix(held, along, smoothstep(0., THROAT, out))),
        _ => along,
    }
}
fn jungnang_mains(c: &Course, d: f64) -> [f64; 2] {
    let x = if c.nearest(d).stop.code == "K119" { siding_at(c, d) } else { 0. };
    [x, gap_at(c, d) - x]
}

/// 굴에서 얼마나 떨어졌는가. 굴 안은 0이다.
fn open(c: &Course, d: f64) -> f64 {
    let zones = &c.track.zones;
    let i = zones.partition_point(|z| z[0] <= d).max(1) - 1;
    if zones[i][1] == 1. {
        return 0.;
    }
    let before = zones[..i].iter().rposition(|z| z[1] == 1.).map_or(f64::INFINITY, |k| d - zones[k + 1][0]);
    let after = zones[i..].iter().find(|z| z[1] == 1.).map_or(f64::INFINITY, |z| z[0] - d);
    js::min(before, after)
}
/// 나란한 두 선로의 가장 좁은 간격.
const NARROWEST: f64 = 4.;
/// 반대 선로까지의 거리. OSM에서 4 m보다 좁은 곳은 그린 선의 오차로 본다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    let (Some((_, left)), Some(gap)) = (spread(c).at(d, BACK), column(c, d, BACK)) else { return own };
    let s = c.nearest(d);
    // 승강장 배치가 OSM과 달라 간격만 옮길 수 없는 역은 식의 값을 둔다.
    let apart = if c.line.code.starts_with("Kf") && s.stop.code == "P140" { js::abs(d - s.d) - s.half - 12. } else { f64::INFINITY };
    let gap = js::max(gap, NARROWEST);
    mix(own, gap, smoothstep(0., EASE, js::min(js::min(left, apart), open(c, d))))
}
/// 이 자리에서 경의중앙선 안쪽에 나란한 계통의 열.
fn inner_pair(c: &Course, d: f64) -> Option<[usize; 2]> {
    let s = c.nearest(d);
    match &*s.stop.name {
        "대곡" => Some(SEOHAE),
        // 강매를 지나면 서울역 계통은 다른 구조물을 달린다.
        "행신" => Some(SEOUL),
        "강매" if d < s.d + 187. => Some(SEOUL),
        _ => None,
    }
}
/// 경의중앙선 안쪽에 나란한 두 선로. 대곡에서는 서해선, 행신과 강매에서는 서울역 계통이다.
/// 능곡의 대피선은 식에 맡긴다.
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    // 안쪽에 있는 두 선로도 서로 4 m는 떨어진다.
    let within = |x: f64| column(c, d, BACK).filter(|_| x > 0.).map_or(x, |gap| js::min(x, js::max(0., (gap - NARROWEST) / 2.)));
    if c.line.code != "Kc" {
        return within(own);
    }
    let Some(columns) = inner_pair(c, d) else { return if c.nearest(d).stop.name == "강매" { 0. } else { within(own) } };
    // 두 선로는 가운데에서 같은 거리에 놓는다. 표의 값과 최대 0.5 m 다르다.
    let [down, up] = columns.map(|k| column(c, d, k).unwrap_or(0.));
    (down + up) / 2.
}

/// 자기 선로로 옆을 달리는 계통. 줄기를 함께 쓰는 구간은 저절로 빠진다.
pub const BESIDE: &[(&str, &[&str])] = &[
    ("Kc", &["KcS", "Ki", "Kf"]),
    ("KcS", &["Kc", "Ki"]),
    ("Ki", &["Kc", "KcS"]),
    ("Kf", &["Kc"]),
    ("KfG", &["Kc"]),
];

/// 강매 남쪽에서 경의중앙선 하행만 서울역 계통의 두 선로 위를 넘는다. 상행은 땅 위에
/// 남는다. 넘는 자리는 OSM의 다리(layer 1)이고, 높이는 아래 선로의 전차선과 거더
/// 두께로 어림한 값이다. 추정.
pub fn fit_profile(dir: f64, stops: &[(&str, f64)], profile: &mut Vec<[f64; 3]>) {
    const OVER: f64 = 7.2;
    let Some(gangmae) = stops.iter().find(|s| s.0 == "강매").filter(|_| dir > 0.).map(|s| s.1) else { return };
    let points = [(560., 0.), (889., OVER), (1149., OVER), (1480., 0.)].map(|(u, up)| [gangmae + u, elevation(profile, gangmae + u) + up, 0.]);
    profile.extend(points);
    profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
}
