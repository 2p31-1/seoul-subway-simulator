//! 경의중앙선, 경춘선, 서해선(Kc KcS KcD KcN Kf KfG Ki).
//!
//! 땅 위의 선로 간격은 OSM에서 잰 표(data/gyeongui-spread.txt)를 따른다. 대곡~강매에는
//! 경의중앙선, 서해선, 서울역 계통의 여섯 선로가 나란하고, 세 계통이 모두 경의중앙선
//! 하행에서 잰 같은 값으로 자리를 찾는다.
use super::Shared;
use super::spread::Spread;
use crate::course::{Course, elevation};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::scene::way::{gap_at, siding_at};

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[];
/// 각역 열차의 선로가 본선에서 갈라지는 역의 점열(seoul/map/roads.rs).
pub const ROADS: &[super::roads::Road] = &[];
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
    let gap = gap_at(c, d);
    let [down, up] = columns.map(|k| spread(c).at(d, k).map_or(0., |(x, _)| if x < 0.02 { 0. } else { x }));
    [down, gap - up]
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
/// 반대 선로까지의 거리.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    let Some((gap, left)) = spread(c).at(d, BACK) else { return own };
    mix(own, gap, smoothstep(0., EASE, js::min(left, open(c, d))))
}
/// 경의중앙선 안쪽에 나란한 두 선로. 대곡에서는 서해선, 행신과 강매에서는 서울역 계통이다.
/// 능곡의 대피선은 식에 맡긴다.
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    if c.line.code != "Kc" {
        return own;
    }
    let s = c.nearest(d);
    let columns = match &*s.stop.name {
        "대곡" => SEOHAE,
        // 강매를 지나면 서울역 계통은 다른 구조물을 달린다.
        "행신" | "강매" if d < s.d + 187. || s.stop.name == "행신" => SEOUL,
        "강매" => return 0.,
        _ => return own,
    };
    // 두 선로는 가운데에서 같은 거리에 놓는다. 표의 값과 최대 0.5 m 다르다.
    let [down, up] = columns.map(|k| spread(c).at(d, k).map_or(0., |(x, _)| x));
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
