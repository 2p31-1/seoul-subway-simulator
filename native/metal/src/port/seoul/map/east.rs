//! 경의중앙선, 경춘선, 서해선(Kc KcS KcD KcN Kf KfG Ki).
//!
//! 땅 위의 선로 간격은 OSM에서 잰 표(data/gyeongui-spread.txt)를 따른다. 대곡~강매에는
//! 경의중앙선, 서해선, 서울역 계통의 여섯 선로가 나란하고, 세 계통이 모두 경의중앙선
//! 하행에서 잰 같은 값으로 자리를 찾는다.
use super::{Shared, jungnang, through};
use super::centre::{Beside, centre};
use super::l1::reference;
use super::loops::Loops;
use super::roads::Road;
use super::spread::Spread;
use crate::course::{Course, Platform, elevation};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::scene::way::{far_siding_at, gap_at, island_width, siding_at};
use crate::scene::turnout::platform_reach;
use crate::seoul::network::Legs;
use crate::seoul::trunk::{REFUGE, trunk_up};

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[
    "Kc", //
    "KcS",
    "KcD",
    "KcN",
    "Kf",
    "KfG",
    "Ki",
];
/// 각역 열차의 선로가 본선에서 갈라지는 역의 점열(seoul/map/roads.rs).
///
/// 서울역 계통은 이 세 역에서 경의중앙선과 나란하다(OSM). 두 선을 따로 다듬으면 사이가 0.6 m까지
/// 달라져, 함께 쓰는 섬식 승강장과 역사가 두 노선에서 어긋난다. 승강장 앞뒤 125 m까지 경의중앙선
/// 하행에서 OSM의 평균 거리(한국항공대 16.1 m, 수색 27.35 m, 디지털미디어시티 16 m)만큼 떨어뜨리고,
/// 235 m까지 제 선형으로 돌아온다.
#[rustfmt::skip]
pub const ROADS: &[Road] = &[
    jungnang::road("Kc"),
    jungnang::road("Kf"),
    Road {
        key: "KcS",
        at: "한국항공대",
        down: &[
            [-9834.51, -4255.97], [-9820.79, -4241.42], [-9807.00, -4226.93], [-9793.18, -4212.46], [-9779.38, -4197.97],
            [-9765.60, -4183.45], [-9751.84, -4168.90], [-9738.11, -4154.31], [-9724.40, -4139.70], [-9710.73, -4125.05],
            [-9697.09, -4110.38], [-9683.48, -4095.68], [-9669.90, -4080.95], [-9656.35, -4066.19], [-9642.83, -4051.41],
            [-9629.34, -4036.60], [-9615.89, -4021.75], [-9602.47, -4006.88], [-9589.08, -3991.99], [-9575.68, -3977.11],
            [-9562.24, -3962.30], [-9548.74, -3947.56], [-9535.19, -3932.87], [-9521.69, -3918.16],
        ],
        up: &[],
    },
    Road {
        key: "KcS",
        at: "수색",
        down: &[
            [-7443.14, -1791.71], [-7427.66, -1779.04], [-7412.20, -1766.34], [-7396.79, -1753.58], [-7381.41, -1740.77],
            [-7366.08, -1727.92], [-7350.77, -1715.02], [-7335.49, -1702.10], [-7320.21, -1689.17], [-7304.94, -1676.24],
            [-7289.67, -1663.30], [-7274.41, -1650.36], [-7259.16, -1637.42], [-7243.91, -1624.47], [-7228.66, -1611.53],
            [-7213.42, -1598.59], [-7198.17, -1585.65], [-7182.93, -1572.72], [-7167.68, -1559.79], [-7152.45, -1546.84],
            [-7137.38, -1533.69], [-7122.60, -1520.21], [-7108.13, -1506.36], [-7093.80, -1492.33], [-7079.30, -1478.52],
        ],
        up: &[],
    },
    Road {
        key: "KcS",
        at: "디지털미디어시티",
        down: &[
            [-7035.36, -1437.55], [-7020.82, -1423.76], [-7006.25, -1410.03], [-6991.45, -1396.55], [-6976.41, -1383.35],
            [-6961.20, -1370.36], [-6945.94, -1357.44], [-6930.67, -1344.52], [-6915.41, -1331.60], [-6900.14, -1318.69],
            [-6884.87, -1305.78], [-6869.60, -1292.89], [-6854.32, -1280.01], [-6839.02, -1267.16], [-6823.71, -1254.33],
            [-6808.38, -1241.53], [-6793.02, -1228.76], [-6777.64, -1215.99], [-6762.24, -1203.22], [-6746.93, -1190.30],
            [-6731.78, -1177.13], [-6716.80, -1163.72], [-6701.93, -1150.15], [-6687.06, -1136.58],
        ],
        up: &[],
    },
];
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
/// 경춘선이 청량리 1·2번 섬을 떠나는 선로. OSM 903353258의 점이다. 예전 점열은 정차 위치에서
/// 30~120 m 앞에서 이 선로보다 0.6~1.0 m 바깥에 있어, 섬이 수인분당선 쪽으로 밀렸다.
/// 첫 역이라 `ROADS`에는 적을 수 없다.
const LEAVING: [[f64; 2]; 4] =
    [[6188.06, -1636.97], [6253.65, -1747.35], [6271.03, -1772.88], [6275.67, -1779.76]];
pub fn from_cheongnyangni(forward: &mut Legs, back: &mut Legs) {
    let laid = |leg: &[[f64; 2]]| {
        let far = |p: [f64; 2]| (p[0] - LEAVING[0][0]).hypot(p[1] - LEAVING[0][1]);
        let end = far(LEAVING[3]) + 15.;
        LEAVING.into_iter().chain(leg.iter().copied().skip_while(|p| far(*p) < end)).collect::<Vec<_>>()
    };
    let first = forward.first_mut().expect("no leg after Cheongnyangni");
    *first = laid(first);
    let last = back.last_mut().expect("no leg into Cheongnyangni");
    last.reverse();
    *last = laid(last);
    last.reverse();
}
/// 수인분당선이 청량리 1번에 서는 자리와 승강장의 서쪽 끝. 섬이 경춘선 쪽에서 곧게 지어지므로 선로도
/// 경춘선(`LEAVING`)과 나란히 12.5 m 떨어져 있다. OSM의 선로(405404110, 778783894)는 승강장 서쪽
/// 끝에서 13.2 m, 동쪽 끝에서 12.1 m인데, 지붕에 가린 자리라 그 가운데 값을 쓴다. 그대로 따르면 곧은
/// 섬의 가장자리와 열차가 양 끝에서 0.2 m 넘게 어긋난다.
const PLATFORM_ONE: [[f64; 2]; 2] = [[6180.86, -1649.33], [6128.78, -1561.69]];
pub fn suin_from_cheongnyangni(forward: &mut Legs, back: &mut Legs) {
    let laid = |leg: &[[f64; 2]]| {
        let [from, to] = PLATFORM_ONE;
        let far = |p: [f64; 2]| (p[0] - from[0]).hypot(p[1] - from[1]);
        let end = far(to) + 15.;
        PLATFORM_ONE.into_iter().chain(leg.iter().copied().skip_while(|p| far(*p) < end)).collect::<Vec<_>>()
    };
    let first = forward.first_mut().expect("no leg after Cheongnyangni");
    *first = laid(first);
    let last = back.last_mut().expect("no leg into Cheongnyangni");
    last.reverse();
    *last = laid(last);
    last.reverse();
}
/// 강매 정차점에서 서울역 계통이 경의중앙선과 같은 노반을 떠나는 곳까지.
const GANGMAE_END: f64 = 187.;
/// 줄기 위를 달리는 구간. 한 줄에 하나. 바깥으로 더 가는 길이는 OSM의 분기 자리다.
pub const SHARED: &[Shared] = &[
    Shared::new("KcS", "Kc", "문산", "강매").beside(seoul_roads).reach(160., GANGMAE_END),
    // 임진강을 지나 290 m부터는 단선이라, 그 앞에서 도라산 쪽 간격으로 옮겨 간다.
    Shared::new("KcD", "KcN", "임진강", "임진강").taper(125.),
    Shared::new("Ki", "Kc", "일산", "능곡").beside(seohae_roads).reach(160., 300.).loops(&["능곡"]),
    // 다듬은 두 하행이 저절로 만나는 자리(회기 앞 732 m, 중랑 뒤 456 m)에서 짧게 옮겨 간다. OSM에서 두 점열이
    // 갈리는 곳은 회기 앞 약 750 m와 중랑 뒤 약 465 m이고, 분기기의 곡선은 그보다 조금 앞에서 시작한다. 더 일찍
    // 옮기면 경춘선의 곡선이 0.1~0.4 m 부푼 채 겹치고, 더 늦으면 10도 가까이 꺾인다. 상행은 `KF_UP`이 잇는다.
    Shared::new("Kf", "Kc", "회기", "중랑").reach(732., 456.).taper(12.),
    // 망우선의 하행은 상봉 앞 305 m의 분기기에서 경춘선 하행에 붙는다(OSM). 거기부터 경춘선의 선로다.
    Shared::new("KfG", "Kf", "상봉", "춘천").beside(mangu_roads).reach(305., 160.).taper(60.),
    // 중랑을 지나는 급행만 본선을 달리고, 나머지는 승강장이 있는 옆 선로에 선다. 망우와 양정도 같다.
    Shared::new("Kc", "Kc", "문산", "지평").beside(passing_mains).only(PASSING),
    Shared::new("Kf", "Kf", "청량리", "춘천").beside(passing_mains).only(PASSING),
    Shared::new("Kc", "Kc", "문산", "지평").only(&[REFUGE]),
    Shared::new("Kf", "Kf", "청량리", "춘천").only(&[REFUGE]),
];
const PASSING: &[&str] = &["중랑 통과"];
/// 중랑을 지나는 경의중앙선 급행이 함께 지나는 망우와 양정. 각역 열차가 대피선에 서므로, 그 옆의 곧은
/// 본선을 달린다. 망우의 하행은 승강장이 본선에 있어 그대로다.
pub const PASSED: [&str; 2] = ["K121", "K125"];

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
/// 승강장의 곧은 간격에서 표의 기울기로 옮겨 가는 길이. 추정.
const MERGE: f64 = 30.;
fn held(c: &Course, s: &Platform, k: usize) -> Option<f64> {
    let mean = |s: &Platform, k: usize| {
        let at = |i: i32| spread(c).at(s.d + i as f64 / 4. * s.half, k).map(|(x, _)| x);
        (-4..=4).map(at).sum::<Option<f64>>().map(|sum| sum / 9.)
    };
    c.memo.peek(|| Platforms(c.stations.iter().map(|s| std::array::from_fn(|k| mean(s, k))).collect())).0[s.index][k]
}
/// 역 가운데에서 승강장 끝까지. 중랑의 승강장은 열차보다 20 m 길다.
fn hall(c: &Course, d: f64, s: &Platform) -> f64 {
    js::max(s.half, platform_reach(c, s, d - s.d))
}
/// 승강장 끝에서 역 사이로 나온 거리. 정차 위치의 여유를 뺀다.
fn past(c: &Course, d: f64, s: &Platform) -> f64 {
    js::abs(d - s.d) - hall(c, d, s) - 12.
}
fn column(c: &Course, d: f64, k: usize) -> Option<f64> {
    let along = spread(c).at(d, k).map(|(x, _)| x);
    let s = c.nearest(d);
    let out = past(c, d, s);
    if out >= THROAT {
        return along;
    }
    match (held(c, s, k), along) {
        (Some(held), Some(along)) => {
            let plain = mix(held, along, smoothstep(0., THROAT, out));
            // 승강장 끝에서 표와 조금만 다르면 그 차이만 줄여 가며 표의 모양을 따른다.
            let end = spread(c).at(s.d + js::sign(d - s.d) * (hall(c, d, s) + 12.), k).map(|(x, _)| held - x);
            Some(end.map_or(plain, |left| {
                let shaped = mix(held, along + left * (1. - smoothstep(0., THROAT, out)), smoothstep(0., MERGE, out));
                mix(shaped, plain, smoothstep(0.8, 2., js::abs(left)))
            }))
        }
        // 표가 끝난 뒤에도 승강장의 간격에서 식으로 옮겨 간다.
        (Some(held), None) if k == BACK => Some(held),
        _ => along,
    }
}
fn passing_mains(c: &Course, d: f64) -> [f64; 2] {
    let code = &*c.nearest(d).stop.code;
    let mains = code == "K119" || c.line.code == "Kc" && PASSED.contains(&code);
    if mains { [siding_at(c, d), far_siding_at(c, d)] } else { [0., gap_at(c, d)] }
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
/// 표의 값을 얼마나 쓰는지. 굴 안과 표의 바깥은 0이다.
fn trust(c: &Course, d: f64) -> f64 {
    spread(c).left(d, BACK).map_or(0., |left| smoothstep(0., EASE, js::min(left, open(c, d))))
}
/// 망우선은 광운대부터 상봉 앞 이만큼까지 단선이다(OSM 404546111 등). 거기 분기기(404546098,
/// 404546114)에서 두 선로로 갈라진다. 텅레일의 자리는 OSM의 갈라지는 점에서 곡선의 반만큼 앞이다.
pub const MANGU_FORK: f64 = 309.;
/// 분기기 곡선의 반지름. 12번 분기기의 값이고, 이 분기기의 번수는 OSM의 각에서 어림한 추정이다.
const CURVE: f64 = 350.;
/// 텅레일에서 `u`만큼 지난 곳에서 망우선 상행과 하행 사이. OSM에서 10 m마다 잰 곧은 선로의 기울기다.
fn mangu_fork(u: f64) -> f64 {
    const SLOPE: f64 = 0.078;
    const LEAD: f64 = SLOPE * CURVE;
    if u < LEAD { js::max(0., u).powi(2) / 2. / CURVE } else { SLOPE * (u - LEAD / 2.) }
}
/// 망우선 상행이 경춘선 상행에 붙으며 남은 거리. `MANGU_MERGE`에서 `from`만큼 떨어져 `SLOPE`로 곧게 다가가고,
/// 마지막은 호로 접한다. 경춘선 상행이 그 앞에서 굽어, 두 선로의 차이를 그대로 쓰면 30 cm쯤 떨어진 채
/// 40 m를 나란히 간다. 반지름은 추정이다.
fn mangu_merge(u: f64, from: f64) -> f64 {
    const SLOPE: f64 = 0.067;
    const ARC: f64 = 500.;
    const LONG: f64 = SLOPE * ARC;
    let v = js::max(0., MANGU_MERGE + from / SLOPE + LONG / 2. - u);
    if v < LONG { v * v / 2. / ARC } else { SLOPE * (v - LONG / 2.) }
}
/// 상행이 경춘선 상행에 다가가기 시작하는 자리. 텅레일에서 잰 거리.
const MANGU_MERGE: f64 = 88.;
/// 경춘선에서 본 망우선의 두 선로. 하행은 경춘선 하행이고, 상행은 하행에서 갈라져 나와 승강장 앞에서
/// 경춘선 상행에 붙는다.
fn mangu_roads(c: &Course, d: f64) -> [f64; 2] {
    let up = gap_at(c, d);
    let Some(s) = c.stations.iter().find(|s| s.stop.name == "상봉") else { return [0., up] };
    let u = (d - s.d) * c.dir + MANGU_FORK;
    if u < MANGU_MERGE {
        return [0., mangu_fork(u)];
    }
    if u > 200. {
        return [0., up];
    }
    let from = gap_at(c, s.d + (MANGU_MERGE - MANGU_FORK) * c.dir) - mangu_fork(MANGU_MERGE);
    [0., up - mangu_merge(u, from)]
}
/// 반대 선로까지의 거리. OSM에서 4 m보다 좁은 곳은 그린 선의 오차로 본다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    // 상봉 앞의 분기기까지는 한 선로이고, 그 뒤로는 `mangu_roads`를 따른다.
    if c.line.code == "KfG" && let Some(s) = c.stations.iter().find(|s| s.stop.name == "상봉") {
        let u = (d - s.d) * c.dir + MANGU_FORK;
        if u < 0. {
            return mangu_fork(u);
        }
    }
    let s = c.nearest(d);
    // 경춘선은 청량리에서 두 방향이 한 선로를 쓰고 첫 분기기에서 갈라진다(OSM 1010188326).
    let own = if c.line.code == "Kf" && s.stop.code == "K117" {
        4.4 * smoothstep(273., 343., (d - s.d) * c.dir)
    } else {
        own
    };
    let u = (d - s.d) * c.dir;
    if s.stop.code == "K119" && jungnang::trust(u) > 0. {
        let along = column(c, d, BACK).map_or(own, |gap| js::max(gap, NARROWEST));
        return mix(along, jungnang::gap(u), jungnang::trust(u));
    }
    let plain = measured(c, d, s, own);
    let plain = match c.line.code.as_str() {
        "Kf" => on_jungang_up(c, d, plain),
        "Kc" => out_of_hyochang(c, d, plain),
        _ => plain,
    };
    // 통과선 표의 끝에서는 표 밖의 값과 섞는다. 굴 안에서는 OSM의 간격이 아니라 식의 값이다.
    through::gap(c, s, d).map_or(plain, |near| through::blend(plain, near))
}
/// 효창공원앞의 남쪽 굴 어귀에서 두 선로는 6.6 m 떨어져 있다(OSM 308993311, 308993307). 식의 간격에서 어귀를 지난 뒤에 옮겨 가면
/// 상행이 제 선로에서 2.6 m까지 벗어나므로, 굴 안에서 미리 벌려 어귀부터 상행의 중심선을 따른다.
fn out_of_hyochang(c: &Course, d: f64, own: f64) -> f64 {
    /// 굴 안에서 옮겨 가는 길이. 추정.
    const BORE: f64 = 160.;
    /// 어귀에서 이만큼 지나 표의 값으로 돌아온다. 그 앞에서 `pairs`가 상행을 온전히 중심선에 놓기 시작한다.
    const AFTER: [f64; 2] = [220., 320.];
    struct Up(Option<f64>, Beside);
    if !reference(c) {
        return own;
    }
    let find = || {
        let mouth = c.stations.iter().find(|s| s.stop.code == "K311").and_then(|s| c.track.zones.iter().find(|z| z[0] > s.d && z[1] != 1.));
        Up(mouth.map(|z| z[0]), Beside::of(c, centre("Kc", "up")))
    };
    let Up(Some(mouth), up) = c.shape.peek(find) else { return own };
    let past = d - mouth;
    if past <= -BORE || past >= AFTER[1] {
        return own;
    }
    let share = smoothstep(-BORE, 0., past) * (1. - smoothstep(AFTER[0], AFTER[1], past));
    up.at(d).map_or(own, |x| mix(own, js::max(x, NARROWEST), share))
}
/// 경춘선의 상행이 경의중앙선의 상행을 떠나는 자리: 회기 앞과 중랑 뒤로 잰 거리. 하행의 갈림보다 바깥이라, 하행이
/// 떠난 뒤에도 여기까지는 경의중앙선의 상행 위다(OSM에서 두 상행의 점열이 같다). 다듬은 두 선이 저절로 만나는
/// 자리이고, 거기서 `KF_LEAVES` 동안 표의 간격으로 옮겨 간다.
/// 회기 앞은 두 상행의 중심선을 저마다 맞춘 뒤로 803 m에서 갈리면 상행이 갈림의 반대쪽으로 0.1 m 부풀었다가 돌아온다.
/// 중랑 뒤는 두 상행이 더 큰 각으로 만나, 짧게 옮기면 170 m의 곡선이 된다.
const KF_UP: [f64; 2] = [813., 466.];
const KF_LEAVES: [f64; 2] = [12., 32.];
/// 하행이 떠난 뒤의 경춘선에서 경의중앙선의 상행까지.
fn on_jungang_up(c: &Course, d: f64, own: f64) -> f64 {
    let stop = |name: &str| c.stations.iter().find(|s| s.stop.name == name).map(|s| (d - s.d) * c.dir);
    let (Some(hoegi), Some(jungnang)) = (stop("회기"), stop("중랑")) else { return own };
    let end = usize::from(hoegi >= 0.);
    let past = [-hoegi, jungnang][end] - KF_UP[end];
    if past >= KF_LEAVES[end] || hoegi > 0. && jungnang < 0. {
        return own;
    }
    let up = trunk_up(c, d, "Kc").unwrap_or(own);
    mix(up, own, smoothstep(0., KF_LEAVES[end], past))
}
/// 표에서 잰 간격. 굴 안과 표의 바깥에서는 식의 값 `own`이다.
fn measured(c: &Course, d: f64, s: &Platform, own: f64) -> f64 {
    let out = past(c, d, s);
    let mut w = trust(c, d);
    if out < THROAT {
        // 승강장 끝선은 역에 하나라서, 굴이나 표의 끝이 바로 앞이어도 간격은 승강장을 따라
        // 하나다. 표가 정차점에서 끝나는 춘천은 승강장 배치의 값(split_side.rs)을 쓴다.
        let own = held(c, s, BACK).is_none() || c.line.code.starts_with("Kf") && s.stop.code == "P140";
        w = mix(if own { 0. } else { trust(c, s.d) }, w, smoothstep(0., THROAT, out));
    }
    match column(c, d, BACK) {
        Some(gap) if w > 0. => mix(own, js::max(gap, NARROWEST), w),
        _ => own,
    }
}
/// 이 자리에서 경의중앙선 안쪽에 나란한 계통의 열.
fn inner_pair(c: &Course, d: f64) -> Option<[usize; 2]> {
    let s = c.nearest(d);
    match &*s.stop.name {
        "대곡" => Some(SEOHAE),
        // 강매를 지나면 서울역 계통은 다른 구조물을 달린다.
        "행신" => Some(SEOUL),
        "강매" if d < s.d + GANGMAE_END => Some(SEOUL),
        _ => None,
    }
}
/// 대곡, 행신, 강매 사이의 안쪽 두 선로는 분기기로 끝나지 않고 이웃 역까지 이어진다. 줄기의
/// 장면이 역에서 먼 곳까지 그려야 하는 자리인가. 상행은 기준 선형이 답한다.
pub fn inner_roads(c: &Course, d: f64) -> bool {
    c.line.code == "Kc" && c.track.lane.is_none() && inner_pair(c, d).is_some_and(|k| k.iter().any(|&k| column(c, d, k).is_some_and(|x| x > 0.02)))
}
/// 그 구간이 시작하고 끝날 수 있는 자리. 가까운 역이 바뀌는 곳과 강매의 남쪽이다.
pub fn inner_ends(c: &Course) -> Vec<f64> {
    if c.line.code != "Kc" || c.track.lane.is_some() {
        return vec![];
    }
    // 안쪽 선로가 끝나는 쪽에서는 1 cm 앞에서 자른다. 바로 그 자리의 값은 이미 다음 역의 것이다.
    const BEFORE: f64 = 0.01;
    let half = |p: &[Platform]| {
        let [near, next] = [&p[0], &p[1]].map(|s| inner_pair(c, s.d).is_some());
        (near || next).then(|| (p[0].d + p[1].d) / 2. - if near && !next { BEFORE } else { 0. })
    };
    let south = c.stations.iter().find(|s| s.stop.name == "강매").map(|s| s.d + GANGMAE_END - BEFORE);
    let mut ends: Vec<f64> = c.stations.windows(2).filter_map(half).chain(south).collect();
    ends.extend(inner_forks(c, &ends));
    ends
}
/// 안쪽의 두 선로가 본선에서 갈라지는 분기기의 후보. 줄기가 직접 그리므로 다른 노선의 분기기로는 나오지 않는다.
pub fn inner_toes(c: &Course) -> Vec<f64> {
    if c.line.code != "Kc" || c.track.lane.is_some() { vec![] } else { inner_ends(c) }
}
/// 안쪽의 두 선로가 저마다 본선에서 갈라지는 자리. 조각이 이 자리를 걸치면 레일이 빈다.
fn inner_forks(c: &Course, ends: &[f64]) -> Vec<f64> {
    struct Forks(Vec<f64>);
    const PITCH: f64 = 2.;
    let find = || {
        let apart = |d: f64, i: usize| inner_pair(c, d).is_some_and(|k| column(c, d, k[i]).is_some_and(|x| x > 0.02));
        let spans = ends.windows(2).flat_map(|w| [0, 1].map(|i| (w[0], w[1], i)));
        let forks = spans.flat_map(|(from, to, i)| {
            js::upto(from, to - PITCH, PITCH).filter_map(|d| match (apart(d, i), apart(d + PITCH, i)) {
                (false, true) => Some(d),
                (true, false) => Some(d + PITCH),
                _ => None,
            }).collect::<Vec<_>>()
        });
        Forks(forks.collect())
    };
    c.memo.peek(find).0.clone()
}
/// 경의중앙선 안쪽에 나란한 두 선로. 대곡에서는 서해선, 행신과 강매에서는 서울역 계통이다.
/// 능곡의 대피선은 식에 맡긴다.
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    if let Some(x) = through::apart(c, c.nearest(d), d, false) {
        return x;
    }
    let own = own * widened(c, c.nearest(d));
    if let Some((full, share)) = looped(c, d, false) {
        return full * share;
    }
    // 안쪽에 있는 두 선로도 서로 4 m는 떨어진다.
    // 굴 안의 간격은 표가 아니라 식의 값이라 재지 않는다.
    let mapped = trust(c, c.nearest(d).d) > 0.;
    let within = |x: f64| column(c, d, BACK).filter(|_| mapped && x > 0.).map_or(x, |gap| js::min(x, js::max(0., (gap - NARROWEST) / 2.)));
    if c.line.code != "Kc" {
        return within(own);
    }
    let Some(columns) = inner_pair(c, d) else { return if c.nearest(d).stop.name == "강매" { 0. } else { within(own) } };
    column(c, d, columns[0]).unwrap_or(0.)
}

fn loops(c: &Course) -> &Loops {
    c.memo.peek(|| Loops::read(c, include_str!("../../data/gyeongui-loops.txt")))
}
/// 식의 대피선 간격에 곱해 OSM에서 잰 간격으로 만든다. way.rs의 식은 안쪽 승강장이 없는
/// 역에서 늘 같고, 섬식에서는 승강장 폭을 따른다.
fn widened(c: &Course, s: &Platform) -> f64 {
    let formula = match s.siding.as_deref() {
        Some("inner") => 4.15 + 8.08,
        Some("outer") => 4.15 + island_width(c, s.d),
        _ => return 1.,
    };
    loops(c).apart(s).map_or(1., |x| x / formula)
}
/// 승강장 앞에서 대피선까지의 거리와, 이 자리에서 남은 비율.
fn looped(c: &Course, d: f64, far: bool) -> Option<(f64, f64)> {
    let s = c.nearest(d);
    let share = (d != s.d && s.siding.is_some()).then(|| loops(c).share(c, s, d, far))??;
    Some((siding_at(c, s.d), share))
}
/// 반대 선로의 대피선까지의 거리.
pub fn fit_far(c: &Course, d: f64, own: f64) -> f64 {
    if let Some(x) = through::apart(c, c.nearest(d), d, true) {
        return gap_at(c, d) - x;
    }
    if let Some((full, share)) = looped(c, d, true) {
        return gap_at(c, d) - full * share;
    }
    match inner_pair(c, d).filter(|_| c.line.code == "Kc") {
        Some([_, up]) => gap_at(c, d) - column(c, d, up).unwrap_or(0.),
        None => own,
    }
}
pub fn fit_turnout(c: &Course, s: &Platform, side: f64, own: f64, far: bool) -> f64 {
    // 서울역 계통의 역 모형에서 바깥 두 선로는 경의중앙선의 본선이라 분기기로 끝나지 않는다. 줄기를 떠나는
    // 자리부터는 옆 노선의 선로가 잇는다.
    if c.line.code == "KcS" && s.stop.name == "강매" && side * c.dir > 0. {
        return s.d + side * GANGMAE_END;
    }
    if let Some(u) = through::toe(c, s, side, far) {
        return s.d + side * u;
    }
    let toe = s.siding.as_ref().and_then(|_| loops(c).toe(c, s, side, far));
    toe.map_or(own, |u| s.d + side * u)
}

/// 자기 선로로 옆을 달리는 계통. 줄기를 함께 쓰는 구간은 저절로 빠진다. 경의중앙선의
/// K1은 용산 북쪽 구내의 모형에도 쓴다(scene/yongsan_north_yard.rs).
pub const BESIDE: &[(&str, &[&str])] = &[
    ("Kc", &["KcS", "Ki", "Kf", "KfG", "K1", "Kd"]),
    ("KcS", &["Kc", "Ki"]),
    ("Ki", &["Kc", "KcS"]),
    ("Kf", &["Kc", "KfG", "K1", "Kd"]),
    ("KfG", &["Kc", "Kf", "K1"]),
];

/// 강매 정차점에서 하행이 오르기 시작하는 곳과 다 내려온 곳.
const CLIMB: [f64; 2] = [560., 1480.];
/// 그 사이에서는 두 선로가 저마다의 노반을 갖는다. 양 끝 10 m는 높이차가 0.3 m보다 작다.
pub fn climb_ends(c: &Course) -> Option<[f64; 2]> {
    let s = c.stations.iter().find(|s| s.stop.name == "강매").filter(|_| c.line.code == "Kc")?;
    let [a, z] = [CLIMB[0] + 10., CLIMB[1] - 10.].map(|u| s.d + c.dir * u);
    Some([a.min(z), a.max(z)])
}
pub fn climbs(c: &Course, d: f64) -> bool {
    climb_ends(c).is_some_and(|[a, z]| (a..z).contains(&d))
}
/// 강매 남쪽에서 경의중앙선 하행만 서울역 계통의 두 선로 위를 넘는다. 상행은 땅 위에
/// 남는다. 넘는 자리는 OSM의 다리(layer 1)이고, 높이는 아래 선로의 전차선과 거더
/// 두께로 어림한 값이다. 추정.
fn over_seoul_roads(gangmae: f64, profile: &mut Vec<[f64; 3]>) {
    const OVER: f64 = 7.2;
    let points = [(CLIMB[0], 0.), (889., OVER), (1149., OVER), (CLIMB[1], 0.)].map(|(u, up)| [gangmae + u, elevation(profile, gangmae + u) + up, 0.]);
    profile.extend(points);
}
/// 경춘선 상봉 서쪽의 레일 높이. 중앙선과 망우선에서 온 선로들이 분기기로 만나므로
/// (OSM) 모두 중앙선의 높이다. 상봉 정차점에서 잰 거리.
const SANGBONG: &[(f64, f64)] =
    &[(-446., 30.23), (-406., 30.33), (-366., 30.66), (-326., 31.06), (-286., 31.45), (-246., 31.84), (-206., 32.23), (-166., 32.49)];
/// 경춘선 망우 동쪽의 레일 높이. 갈라지기 전 1.1 km를 경의중앙선과 한 자갈밭에서 나란히 달리므로(전면 주행 영상
/// xd6NO3G6Lh8의 2751초) 그 높이에 맞춘다. 앞서는 신내의 추정 높이로 곧게 이어져 능산에서 1.5 m 낮았다.
/// 망우 정차점에서 잰 거리. 높이는 경의중앙선의 높이표에서 셈한 추정이고 잰 값이 아니다.
const MANGU_EAST: &[(f64, f64)] = &[(1120., 41.2)];
/// 서해선은 능곡 남쪽 약 830 m에서 굴에 들어가 약 950 m에서 경의선 밑을 지난다(OSM
/// layer -4). 경의선 레일보다 약 10 m 낮게 두었다. 내려가기 전에는 나란한 경의선과 같은
/// 높이다. 기울기는 28‰ 아래. 추정.
const NEUNGGOK: &[(f64, f64)] = &[(300., 13.7), (560., 13.8), (1000., 3.4), (1229., 3.)];
/// 서해선 신현과 시흥시청 사이. 신현에서 527 m에 굴을 나와(OSM 605009663) 851, 1133, 2019 m의
/// 다리 셋을 건너고 2799 m에 다시 굴로 든다(605009665). 국토교통부 전면 주행 영상
/// Ym81vVETkzY에서 어귀 뒤는 옹벽 사이의 오르막(63초), 가운데는 들판과 높이가 비슷한 터에
/// 측선이 놓인 평지(66, 69초)다. 높이는 64 m 고도 격자에 맞춘 추정.
const SINHYEON: &[(f64, f64)] = &[(200., -8.), (900., 10.), (1300., 10.), (1500., 8.8), (2400., 8.8), (3300., -8.)];
/// 역에서 하행 쪽으로 잰 점들로 그 구간의 높이를 바꾼다.
fn level(stop: f64, dir: f64, points: &[(f64, f64)], profile: &mut Vec<[f64; 3]>) {
    let [a, z] = [points[0].0, points[points.len() - 1].0];
    profile.retain(|p| !(a..=z).contains(&((p[0] - stop) * dir)));
    profile.extend(points.iter().map(|(u, y)| [stop + dir * u, *y, 0.]));
}
pub fn fit_profile(key: &str, dir: f64, stops: &[(&str, f64)], profile: &mut Vec<[f64; 3]>) {
    let find = |name: &str| stops.iter().find(|s| s.0 == name).map(|s| s.1);
    match key {
        "Kc" if dir > 0. => find("강매").into_iter().for_each(|d| over_seoul_roads(d, profile)),
        "Kf" | "KfG" => {
            find("상봉").into_iter().for_each(|d| level(d, dir, SANGBONG, profile));
            find("망우").into_iter().for_each(|d| level(d, dir, MANGU_EAST, profile));
            if let Some(d) = find("광운대").filter(|_| key == "KfG") {
                let own = elevation(profile, d + dir * 2700.);
                let points: Vec<_> = super::l1::MANGU.iter().copied().chain([(2700., own)]).collect();
                level(d, dir, &points, profile);
            }
        }
        "Ki" => {
            find("능곡").into_iter().for_each(|d| level(d, dir, NEUNGGOK, profile));
            find("신현").into_iter().for_each(|d| level(d, dir, SINHYEON, profile));
        }
        _ => return,
    }
    profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::other_lines::nearest_on;
    use crate::seoul::network::Database;

    /// 효창공원앞의 남쪽 굴 어귀부터 상행이 제 중심선에 있고, 굴 안에서 두 선로의 간격이 갑자기 바뀌지 않는다.
    #[test]
    fn the_road_up_leaves_the_bore_at_hyochang_on_its_own_line() {
        use crate::seoul::map::centre::across;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("Kc");
        let from = c.stations.iter().find(|s| s.stop.code == "K311").unwrap().d;
        let mouth = js::through(from, from + 1000., 1.).find(|d| !c.tunnel(*d)).unwrap();
        let road = centre("Kc", "up");
        for d in js::through(mouth + 2., mouth + 600., 2.) {
            let p = c.place(d, gap_at(&c, d) * c.layout_sign(d), 0.);
            let (_, off) = across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]).unwrap();
            assert!(js::abs(off) < 0.1, "어귀에서 {:.0} m: {off:.2} m", d - mouth);
        }
        for d in js::through(from + 100., mouth, 2.) {
            let turn = (gap_at(&c, d + 2.) - gap_at(&c, d)) / 2.;
            assert!(js::abs(turn) < 0.06, "어귀에서 {:.0} m: {turn:.3}", d - mouth);
        }
    }
    /// 경춘선의 두 선로는 회기 앞과 중랑 뒤에서 경의중앙선의 선로를 그대로 달리다가 분기기답게 갈라진다. 레일이
    /// 겹친 채 어긋나 나란히 가거나 급히 꺾이지 않는다.
    #[test]
    fn the_gyeongchun_line_leaves_the_jungang_line_cleanly() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let ([kc, _], [kf, _]) = (db.trunk("Kc"), db.trunk("Kf"));
        let stop = |name: &str| kf.stations.iter().find(|s| s.stop.name == name).unwrap().d;
        for up in [false, true] {
            let road = |c: &Course, d: f64| c.place(d, if up { gap_at(c, d) * c.layout_sign(d) } else { 0. }, 0.);
            // 경의중앙선의 같은 쪽 선로에서 벌어진 거리.
            let off = |d: f64| {
                let p = road(&kf, d);
                let u = nearest_on(&kc, p.x, p.z).unwrap();
                let q = road(&kc, u);
                ((p.z - q.z) * q.dx - (p.x - q.x) * q.dz).abs()
            };
            let turn = |d: f64| {
                let [p, q, r] = [d - 8., d, d + 8.].map(|d| road(&kf, d));
                let (a, b) = ((q.z - p.z).atan2(q.x - p.x), (r.z - q.z).atan2(r.x - q.x));
                (b - a).abs() / 8.
            };
            for (from, way) in [(stop("회기") - 700., -1.), (stop("중랑") + 420., 1.)] {
                let at = |i: i32| from + way * f64::from(i);
                let part = (0..160).find(|&i| off(at(i)) > 0.05).expect("they part");
                let clear = (0..160).find(|&i| off(at(i)) > 0.25).unwrap();
                println!("{} {}: {part}~{clear} m", if up { "상행" } else { "하행" }, if way < 0. { "회기" } else { "중랑" });
                assert!(clear - part < 16, "{part}~{clear}");
                let most = (0..clear + 30).map(|i| turn(at(i))).fold(0., f64::max);
                println!("  반지름 {:.0} m", 1. / most);
                assert!(most < 1. / 180., "반지름 {:.0} m", 1. / most);
            }
        }
    }

    /// 경춘선은 망우 동쪽에서 갈라질 때까지 경의중앙선과 한 노반을 달린다. 높이가 다르면 한 노선의 장면에 맞춘
    /// 능산지하차도에 다른 노선의 레일이 걸린다.
    #[test]
    fn the_gyeongchun_line_keeps_level_with_the_jungang_line_past_mangu() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [kc, _] = db.trunk("Kc");
        for key in ["Kf", "KfG"] {
            let [kf, _] = db.trunk(key);
            let mangu = kf.stations.iter().find(|s| s.stop.name == "망우").unwrap().d;
            let mut most: f64 = 0.;
            for u in (100..=1050).step_by(10) {
                let d = mangu + f64::from(u);
                let p = kf.frame(d);
                let apart = p.y - kc.frame(nearest_on(&kc, p.x, p.z).unwrap()).y;
                assert!(apart.abs() < 0.3, "{key}: 망우 +{u} m에서 {apart:.2} m");
                most = most.max(apart.abs());
            }
            println!("{key}: 가장 큰 차 {most:.2} m");
        }
    }
}
