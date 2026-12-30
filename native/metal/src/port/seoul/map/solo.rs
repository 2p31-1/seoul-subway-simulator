//! 나머지 계통.
use super::Shared;
use crate::seoul::trunk::TAPER;
use super::roads::{self, Road};
use crate::course::{Course, Platform, Track, TrackStop, elevation};
use crate::js;
use crate::lines::{Line, clamp, mix, smoothstep};
use crate::scene::bridges::{Span, spans};
use crate::scene::turnout::platform_reach;
use crate::scene::way::{gap_at, siding_at};
use crate::seoul::lanes::{mapped_spread, spread_at};
use crate::seoul::network::{Legs, SINJEONG_DIVE, XY};
use crate::seoul::seongsu::{ISLAND_PITCH, MARKER};
use std::sync::Arc;

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[
    "K2", //
    "K2S", //
    "K2D", //
    "K3", //
    "Kb", //
    "Kk", //
    "Kl", //
    "Km", //
    "Kn", //
    "Ko", //
    "KoS", //
    "Kp", //
    "K5", //
    "K5M", //
    "K6", //
    "K7", //
    "Kg", //
    "Kh", //
    "Kj", //
    "KjD", //
    "Ka", //
];
/// 신도림에서 2호선과 신정지선은 저마다의 승강장을 한 장면에 짓는다(scene/other_lines.rs의 `PARTNERS`).
pub const BESIDE: &[(&str, &[&str])] = &[("K2", &["K2D"]), ("K2D", &["K2"])];
/// 각역 열차의 선로가 본선에서 갈라지는 역의 점열(seoul/map/roads.rs). 수서~동탄에서는 고속열차의
/// 본선 두 가닥이 곧고 GTX가 바깥 승강장으로 비켜 간다. 노선 자료는 GTX의 선로를 따르므로 기준
/// 선형을 하행 본선으로 바꾸고, GTX는 거기서 `aside`만큼 비킨다.
pub const ROADS: &[Road] = &[
    // OSM 1268124407.
    Road {
        key: "KoS",
        at: "성남",
        down: &[
            [12571.97, 18678.06],
            [12601.76, 18953.47],
            [12606.32, 19002.30],
            [12608.47, 19052.51],
            [12608.77, 19109.05],
            [12607.91, 19152.16],
            [12604.15, 19194.08],
            [12598.02, 19239.61],
            [12589.17, 19287.25],
            [12576.69, 19342.38],
            [12562.67, 19395.16],
            [12539.75, 19464.03],
            [12521.70, 19513.07],
            [12495.32, 19572.38],
            [12462.59, 19636.41],
            [12434.01, 19685.15],
            [12402.80, 19729.62],
            [12355.29, 19795.17],
            [12293.09, 19869.23],
            [12234.60, 19936.11],
            [12116.38, 20069.33],
        ],
        up: &[],
    },
    // OSM 1268124414.
    Road {
        key: "KoS",
        at: "구성",
        down: &[
            [11134.89, 29228.61],
            [11135.11, 29352.86],
            [11135.62, 29435.68],
            [11136.30, 29843.83],
        ],
        up: &[],
    },
];
/// 동탄의 하행 본선(OSM 817199330). 끝 역이라 `ROADS`에는 적을 수 없다.
const DONGTAN: [XY; 4] = [
    [10401.70, 39815.11],
    [10401.74, 39836.10],
    [10403.13, 40761.69],
    [10409.22, 41091.76],
];
/// 동탄에 드는 점열을 본선으로 바꾼다. 정차 위치는 본선에서 가장 가까운 점이다.
pub fn to_dongtan(leg: &mut Vec<XY>) {
    roads::end_on(leg, &DONGTAN);
}
/// GTX가 고속열차의 본선에서 비켜 가는 폭과, 정차점에서 분기기까지의 거리(수서 쪽, 동탄 쪽).
struct Passing {
    code: &'static str,
    width: f64,
    toes: [Option<f64>; 2],
}
/// 성남과 구성은 OSM의 자리다(본선 1268124407·1268124414, GTX 1262631297·1262631301). 하행의 폭은 성남 역 안에서
/// 12.4~14.0 m, 구성 18.5~19.6 m다. 상행은 지도에서 16~20 m로 조금 더 넓으나 앱은 좌우를 같게 둔다. 지도의 하행은
/// 성남에서 280 m 너머 17.7 m까지 더 벌어지는데, 저마다의 굴 안이라 한 폭으로 둔다.
/// 구성의 동탄 쪽 분기기는 지도에서 정차점에서 152 m다. 승강장 옆에서 이미 휘는 모양이라, 승강장 끝에서 24 m를
/// 곧게 나간 뒤 휘게 했다(추정).
///
/// 동탄은 두 선로 사이에 승강장이 있어(scene/stations/dongtan.rs) 13.7 m를 비킨다. OSM의 승강장 옆 거리와 맞춘
/// 추정이고, 분기기는 승강장 끝에서 246 m다.
static PASSINGS: [Passing; 3] = [
    Passing { code: "X109", width: 13.2, toes: [Some(376.), Some(1160.)] },
    Passing { code: "X110", width: 19.2, toes: [Some(463.), None] },
    Passing { code: "X111", width: 13.7, toes: [None, None] },
];
impl Passing {
    fn of(code: &str) -> Option<&'static Self> {
        PASSINGS.iter().find(|p| p.code == code)
    }
    /// 휘는 길이. 4.15 m를 옮기는 데 100 m인 굽이와 급한 정도가 같다. 가장 급한 곳이 반지름 약 400 m다.
    fn span(&self) -> f64 {
        100. * (self.width / 4.15).sqrt()
    }
    /// 정차점에서 [휘기 시작하는 자리, 분기기]까지. `half`는 승강장의 반길이다.
    fn ends(&self, half: f64, ahead: bool) -> [f64; 2] {
        let straight = if self.code == "X111" { 64. } else { 24. };
        let toe = self.toes[usize::from(ahead)].unwrap_or(half + straight + self.span());
        [toe - self.span(), toe]
    }
    fn at(&self, half: f64, run: f64) -> f64 {
        let [from, to] = self.ends(half, run > 0.);
        self.width * (1. - smoothstep(from, to, js::abs(run)))
    }
    /// 정차점에서 막음벽까지. 두 선로가 `BORED`만큼 벌어지는 자리다. 동탄에는 막음벽이 없다.
    fn wall(&self, half: f64, ahead: bool) -> Option<f64> {
        if self.code == "X111" {
            return None;
        }
        let [mut near, mut far] = self.ends(half, ahead);
        let side = if ahead { 1. } else { -1. };
        for _ in 0..40 {
            let mid = (near + far) / 2.;
            if self.at(half, side * mid) > BORED { near = mid } else { far = mid }
        }
        Some(near)
    }
}
/// GTX의 굴이 막음벽에서 시작할 때 본선과의 거리. 본선 쪽 굴의 옆벽(2.94 m)과 GTX의 둥근 굴(3.06 m)이 겹치지 않는다.
const BORED: f64 = 6.5;
/// GTX가 곧은 본선에서 승강장 쪽으로 비켜 가는 거리.
pub fn aside(line: &Line, track: &Track, half: &dyn Fn(&TrackStop) -> f64, d: f64) -> f64 {
    let near = track.stops.iter().min_by(|a, b| js::abs(a.d - d).total_cmp(&js::abs(b.d - d)));
    let Some(s) = near.filter(|s| s.siding.as_deref() == Some("through")) else { return 0. };
    // 기준 선형은 하행이다.
    Passing::of(&line.stops[s.i].code).map_or(0., |p| -p.at(half(s), d - s.d) * track.opposite.unwrap_or(1.))
}
/// GTX가 성남과 구성에서 본선을 떠나 제 굴로 달리는 구간의 두 막음벽. `c`의 거리이고 작은 것이 먼저다.
///
/// 동탄→성남 운전실 영상 SkpbnbSmwIE의 561~576초에서, 여러 선로가 놓인 넓은 굴의 끝에 둥근 굴이 하나씩 나 있고 열차가
/// 왼쪽 굴로 든다. 본선을 지난 구성에서는 303초와 312초에 GTX의 굴이 왼쪽에서 갈라졌다가 다시 만난다.
pub fn walls_of_gtx(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    if c.line.code != "KoS" || !c.line.shared || st.siding.as_deref() != Some("through") {
        return None;
    }
    let p = Passing::of(&st.stop.code)?;
    let at = |side: f64| Some(st.d + side * p.wall(st.half, side * c.dir > 0.)?);
    Some([at(-1.)?, at(1.)?])
}
/// GTX가 본선과 벽으로 나뉜 곳인가. 승강장도 든다. 여기서는 본선과 그 위의 고속열차가 보이지 않는다.
pub fn walled_mains(c: &Course, d: f64) -> bool {
    c.line.code == "KoS" && walls_of_gtx(c, c.nearest(d)).is_some_and(|[a, z]| d > a && d < z)
}
/// 그 가운데 승강장 밖의 둥근 굴.
pub fn gtx_bore(c: &Course, d: f64) -> bool {
    walled_mains(c, d) && {
        let st = c.nearest(d);
        js::abs(d - st.d) > st.half - 0.05
    }
}
/// 줄기 위를 달리는 구간. 한 줄에 하나.
pub const SHARED: &[Shared] = &[
    // 하행은 강동을 지나 263 m에서 갈라진다(OSM 641231859, 641231870). 상행은 강동에서 셋째 선로에 선다.
    // 거기까지는 두 점열이 같으므로, 옆 선로가 두 자리 사이에 놓이지 않게 짧게 옮긴다.
    Shared::new("K5M", "K5", "방화", "강동").beside(macheon).levels(macheon_level).reach(160., PART).tapers([TAPER, 9.]),
    // 발곡~탑석이 모두 같은 선로다. 임시승강장까지 이어지는 쪽이 줄기라 탑석 너머의 선로도 맞는다.
    // 발곡에서는 두 방향이 동쪽 선로 하나에 선다.
    Shared::new("Kj", "KjD", "발곡", "탑석").beside(balgok),
    // 까치산행은 두 방향 모두 3번 승강장의 선로 하나에 선다. 2호선의 바깥 선로다.
    // 150 m를 지나면 두 점열이 같은 자리다.
    Shared::new("K2D", "K2", "신도림", "신도림").beside(sinjeong).levels(sinjeong_level).reach(700., SINDORIM_END).taper(35.),
    // 지선도 역 가운데에 선다(추정, seoul/seongsu.rs). 거기서 서쪽으로 150 m까지 본선과 나란하다.
    // 지선은 130 m쯤부터 내려가므로 본선의 높이에서 그 앞에서 거의 떠난다. 겹치면 비탈이 3.5 %를 넘는다.
    Shared::new("K2S", "K2", "성수", "성수").beside(seongsu).levels(seongsu_level).own_stops().reach(700., 48. + MARKER).taper(100.),
];
/// 성수의 지선은 본선을 사이에 둔 두 바깥 선로에 선다. 본선에서 갈라진 뒤에도 같은
/// 거리로 이어, 줄기를 떠나는 동안 본선으로 붙지 않게 한다.
fn seongsu(c: &Course, d: f64) -> [f64; 2] {
    [-ISLAND_PITCH, gap_at(c, d) + ISLAND_PITCH]
}
/// 본선은 승강장을 벗어나며 뚝섬 쪽으로 오르지만 지선은 그 아래로 내려간다. 지선이 줄기를 떠나기
/// 전에 본선을 따라 오르지 않게 승강장의 높이에서 멈춘다.
fn seongsu_level(c: &Course, d: f64) -> Option<[f64; 2]> {
    Some([c.place(d, 0., 0.).y.min(c.frame(c.nearest(d).d).y); 2])
}
/// 성수의 네 선로는 뚝섬 쪽으로 149 m까지 한 높이다. 지선이 거기서 내려가기 시작하므로 본선도
/// 거기서 오른다. 본선이 먼저 오르면 지선의 레일이 본선을 따라 떠오른다. 자리는 추정이다.
const SEONGSU_LEVEL: f64 = 149.;
pub fn fit_profile(key: &str, dir: f64, stops: &[(&str, f64)], profile: &mut Vec<[f64; 3]>) {
    if key == "K5M"
        && let Some((_, d)) = stops.iter().find(|s| s.0 == "강동")
    {
        // 한 상자에 있는 동안 길동으로 내려가는 5호선의 비탈을 그대로 따른다.
        let level = profile.iter().find(|p| p[0] == *d).expect("no level at Gangdong")[1];
        profile.push([d + dir * LOW, level - FALL, 0.]);
        profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
    }
    if key != "K2" {
        return;
    }
    for (i, &(name, d)) in stops.iter().enumerate() {
        // 순환선은 성수에서 시작하면 두 번 선다. 뚝섬이 이어지는 쪽에만 적는다.
        let west = i.checked_add_signed(-dir as isize).and_then(|k| stops.get(k));
        if name != "성수" || west.is_none_or(|s| s.0 != "뚝섬") {
            continue;
        }
        if let Some(level) = profile.iter().find(|p| p[0] == d).map(|p| p[1]) {
            profile.push([d - dir * SEONGSU_LEVEL, level, 0.]);
        }
    }
    profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
}
/// 신도림의 정차점에서 문래 쪽으로 간 거리.
fn past_sindorim(c: &Course, d: f64) -> f64 {
    let st = c.stations.iter().find(|s| s.stop.name == "신도림").expect("no Sindorim");
    (d - st.d) * c.dir
}
/// 신정지선이 신도림 3번 승강장에서 나와 2호선의 두 선로 아래를 지나는 자리. 정차점에서 240 m까지
/// 2호선의 바깥 선로 자리로 나란히 가고, 250~300 m에서 2호선이 그 위를 넘어 휘어 간다. 469 m에서
/// OSM의 선(1212976943)에 잇는다. OSM의 선은 정차점에서 67 m와 130 m에 두 본선을 건너는데, 승강장
/// 안이라 그만큼 내려갈 길이가 없다. 그래서 비탈 3.5 % 안에서 열차가 지날 깊이가 나오는 곳까지
/// 뒤로 옮긴 추정이고, OSM의 선에서 가장 먼 곳은 19 m다. 가장 작은 반지름은 264 m다.
const UNDER_THE_LOOP: [XY; 25] = [
    [-7666.49, 6327.84], [-7675.43, 6309.96], [-7684.38, 6292.07], [-7693.33, 6274.17], [-7702.39, 6256.31],
    [-7711.55, 6238.40], [-7721.78, 6221.04], [-7732.12, 6203.88], [-7742.44, 6186.75], [-7752.38, 6169.41],
    [-7761.99, 6151.88], [-7771.71, 6134.29], [-7781.86, 6117.87], [-7791.69, 6101.87], [-7802.31, 6086.15],
    [-7813.70, 6070.81], [-7825.83, 6055.96], [-7838.67, 6041.67], [-7852.20, 6028.05], [-7866.38, 6015.19],
    [-7881.20, 6003.19], [-7896.61, 5992.13], [-7912.60, 5982.10], [-7929.14, 5973.22], [-7946.20, 5965.56],
];
/// 그 점열로 두 방향의 신도림 쪽 구간을 바꾼다. 두 방향이 선로 하나를 쓴다.
pub fn from_sindorim(forward: &mut Legs, back: &mut Legs) {
    let end = UNDER_THE_LOOP[24];
    let laid = |leg: &[XY]| {
        let far = |p: &XY| (p[0] - end[0]).hypot(p[1] - end[1]);
        let near = (0..leg.len()).min_by(|i, j| far(&leg[*i]).total_cmp(&far(&leg[*j]))).expect("an empty leg");
        UNDER_THE_LOOP.into_iter().chain(leg[near + 1..].iter().copied()).collect::<Vec<_>>()
    };
    let first = forward.first_mut().expect("no leg after Sindorim");
    *first = laid(first);
    let last = back.last_mut().expect("no leg into Sindorim");
    last.reverse();
    *last = laid(last);
    last.reverse();
}
/// 강동에서 마천지선의 하행이 5호선에서 갈라지는 선로. 240 m까지 5호선의 선로이고 그 뒤로 OSM의 선(641231870)을 고르게 이으며,
/// 굽이가 끝나는 780 m에서 OSM의 점에 잇는다. OSM은 263 m의 점 하나에서 5.6도를 꺾어 놓아, 두 노선을 따로 고르면 그 앞에서 1.5 m가 벌어진다.
const FROM_GANGDONG: [XY; 30] = [
    [13851.16, 3430.46], [13869.77, 3438.20], [13888.48, 3445.80], [13907.15, 3453.32], [13925.65, 3461.05], [13943.93, 3469.13],
    [13961.92, 3477.72], [13979.59, 3486.94], [13996.87, 3496.95], [14013.71, 3507.89], [14029.89, 3519.66], [14045.39, 3532.30],
    [14060.12, 3545.87], [14073.97, 3560.38], [14086.86, 3575.81], [14098.69, 3592.12], [14109.34, 3609.22], [14118.70, 3627.02],
    [14126.65, 3645.41], [14133.03, 3664.26], [14137.71, 3683.43], [14140.57, 3702.82], [14141.55, 3722.29], [14140.65, 3741.75],
    [14137.99, 3761.13], [14133.75, 3780.38], [14128.19, 3799.47], [14121.61, 3818.41], [14114.32, 3837.23], [14106.64, 3855.97],
];
/// 그 점열을 놓은 구간. 정차점에서 잰 거리이고, 점 그대로 지난다.
pub const LAID_FROM_GANGDONG: [f64; 2] = [200., 760.];
pub fn from_gangdong(leg: &mut Vec<XY>) {
    let end = FROM_GANGDONG[29];
    // 그 너머는 OSM의 점이다.
    let rest = leg.iter().position(|p| p[1] > end[1]).expect("a leg to Dunchon-dong");
    leg.splice(1..rest, FROM_GANGDONG);
}
/// 승강장과 그 앞에서는 2호선의 바깥 선로다.
/// 발곡에 드는 열차는 동쪽 승강장(1번)에서 오른쪽 문을 열고, 그 자리에서 되돌아 왼쪽 문으로 손님을 태우고
/// 나간다. 안전문 띠(6143, 34110)는 회룡이 왼쪽이고, 안내판(35470)은 다음 열차가 1번에서 떠난다고 적는다.
/// OSM의 건넘선 554458442는 정차점에서 69~93 m에 있다. 거기를 가운데로 하여 50 m에 걸쳐 건넌다(추정).
/// 자료가 그은 24 m로는 반지름이 20 m쯤이 된다.
fn balgok(c: &Course, d: f64) -> [f64; 2] {
    let gap = gap_at(c, d);
    let past = c.stations.iter().find(|s| s.stop.code == "U110").map_or(f64::INFINITY, |s| (d - s.d) * c.dir);
    [gap * (1. - smoothstep(BALGOK_FORK, BALGOK_FORK + 50., past)), gap]
}
/// 하행이 상행의 선로를 떠나기 시작하는 자리. 정차점에서 잰다.
pub const BALGOK_FORK: f64 = 56.;
/// 그 건넘선의 좌우 거리. 곧은 두 선로는 건넘선 옆에서도 이어지므로(#26457), 줄기가 셋을 함께 그린다.
pub fn balgok_cross(c: &Course, d: f64) -> Option<f64> {
    fn axis(c: &Course, d: f64) -> Option<[f64; 1]> {
        super::l1::seen(c, d, &axis).or_else(|| {
            let st = c.stations.iter().find(|s| s.stop.code == "U110").filter(|_| c.line.code == "KjD" && c.track.lane.is_none())?;
            let past = (d - st.d) * c.dir;
            (past > BALGOK_FORK && past < BALGOK_FORK + 50.).then(|| [balgok(c, d)[0]])
        })
    }
    if !c.line.shared || !c.line.code.starts_with("Kj") {
        return None;
    }
    axis(c, d).map(|[x]| x)
}
fn sinjeong(_: &Course, _: f64) -> [f64; 2] {
    [-OUTER_ROAD; 2]
}
/// 신도림의 문래 쪽에서 두 바깥 선로는 본선에 붙지 않고 지선으로 간다(OSM 1212976942, 1212976943). 지선이
/// 승강장의 높이에서 5 cm 내려가는 자리라, 2호선이 평평하게 그리는 선로를 여기서 끝낸다(추정).
const SINDORIM_END: f64 = 78.;
fn sindorim_side(c: &Course, st: &Platform, side: f64) -> bool {
    c.line.code == "K2" && c.line.shared && st.stop.code == "234" && side * c.dir > 0.
}
/// 두 바깥 선로가 끝나는 거리. 2호선의 신도림에만 있다.
pub fn outer_end(c: &Course, st: &Platform) -> Option<f64> {
    sindorim_side(c, st, c.dir).then(|| st.d + c.dir * SINDORIM_END)
}
/// 지선의 굴은 2호선의 굴과 벽 하나를 사이에 두고 나란히 내려간다. 선로에서 그 벽까지의 거리와, 벽이
/// 있는 쪽의 부호와 몫을 낸다. 두 선로의 간격이 4.15 m라 저마다의 벽을 세울 자리가 없다. 너비는 추정이다.
pub const PARTY_WALL: f64 = 1.95;
/// 2호선이 이만큼 가면 지선은 5 m쯤 아래에 있다. 벽은 그 앞 25 m에서 제자리로 돌아간다.
const PARTY_END: f64 = 240.;
pub fn party(c: &Course, d: f64) -> Option<(f64, f64)> {
    if !c.line.shared || c.track.lane.is_some() || !matches!(&*c.line.code, "K2" | "K2D") {
        return None;
    }
    let branch = c.line.code == "K2D";
    let st = c.stations.iter().find(|s| s.stop.name == "신도림").filter(|s| js::abs(d - s.d) < PARTY_END)?;
    let run = (d - st.d) * c.dir;
    if run < SINDORIM_END - 0.01 {
        return None;
    }
    // 지선에서는 2호선의 하행이 옆 선로다.
    let side = if branch { js::sign(siding_at(c, st.d)) } else { -1. };
    Some((side, 1. - smoothstep(PARTY_END - 25., PARTY_END, run)))
}
/// 지선의 굴이 2호선의 역에서 시작하는 거리와, 좁은 상자가 둥근 굴로 바뀌는 거리.
pub fn party_ends(c: &Course) -> Option<[f64; 2]> {
    let st = c.stations.iter().find(|s| s.stop.name == "신도림").filter(|_| c.line.code == "K2D" && c.line.shared && c.track.lane.is_none())?;
    Some([SINDORIM_END, PARTY_END].map(|run| st.d + c.dir * run))
}
/// 바깥 선로의 중심까지. scene/way.rs의 측선과 같다.
const OUTER_ROAD: f64 = 4.15;
fn sinjeong_level(c: &Course, d: f64) -> Option<[f64; 2]> {
    let [run, fall] = SINJEONG_DIVE;
    let dive = elevation(&[[0., 0., 69.], [run, -fall, 0.]], past_sindorim(c, d));
    // 2호선도 문래 쪽으로 내려가므로, 지선 자신의 높이표처럼 역의 레일에서 잰다.
    let st = c.stations.iter().find(|s| s.stop.name == "신도림").expect("no Sindorim");
    Some([c.frame(st.d).y + dive; 2])
}
/// 마천에서 오는 열차는 강동에서 섬식 승강장 너머의 셋째 선로(OSM 641231853)로 들어온다.
fn macheon(c: &Course, d: f64) -> [f64; 2] {
    let gap = gap_at(c, d);
    let s = c.nearest(d);
    let run = (d - s.d) * c.dir;
    [0., if s.stop.name != "강동" { gap } else if run > DIVE { apart(run) } else { gap - siding_at(c, d) }]
}
/// 하행이 5호선의 0.33 % 비탈을 따라 내려가는 끝과 거기까지의 높이. 5호선의 높이표(길동까지)와 갈라진 상자
/// 안에서 2 cm 안으로 같다. 거기서 둔촌동으로 오르는 것은 추정이다.
const LOW: f64 = 600.;
const FALL: f64 = 1.45;
/// 그 선로는 천호 쪽에서만 5호선에 붙는다. 마천 쪽에서는 제 굴로 내려가 5호선의 두 선로 아래를 지난다(OSM
/// 641231853이 정차점에서 357 m와 376 m에 건넌다). 여기서 제 굴에 들며 내려가기 시작한다. 자리는 추정이다.
const DIVE: f64 = 104.;
/// 하행이 5호선에서 갈라지는 거리(OSM 263 m의 바로 앞).
const PART: f64 = 240.;
/// 하행이 5호선의 넓어진 상자를 떠나 제 굴에 드는 거리. 여기서 두 선로가 6.5 m쯤 떨어져, 상자의 옆벽과 둥근
/// 굴이 겹치지 않는다. 갈라지는 자리와 굽이는 OSM의 것이고, 상자와 끝벽의 모양은 추정이다.
const NOSE: f64 = 321.;
/// 굴의 끝은 끝벽보다 이만큼 상자 안에서 시작한다. 두 노선이 비스듬해 벽 뒤에 틈이 나지 않게 한다.
const LIP: f64 = 0.6;
/// 끝벽 너머로 상대 노선의 굴도 함께 짓는 길이.
const SEEN: f64 = 80.;
/// 두 굴이 둔촌동 앞에서 한 상자로 모이는 거리. 둔촌동은 두 선로가 3.86 m로 나란한 역이라, 두 둥근 굴이 서로
/// 닿기 전인 여기(간격 약 7 m)에서 모은다. 자리는 추정이다.
const MERGE: f64 = 890.;
/// 마천지선의 하행에서 상행까지. OSM에서 잰 값을 고르게 이었다. 처음 값은 앱의 승강장 옆 간격(5호선의 3.86 m와
/// 셋째 선로까지 12.23 m)이고, OSM의 11 m는 섬식 승강장이 들어가지 않아 쓰지 않는다.
const APART: [[f64; 2]; 8] = [[DIVE, 16.09], [200., 20.3], [325., 25.8], [450., 22.2], [550., 20.4], [650., 15.8], [830., 10.8], [950., 10.4]];
fn apart(run: f64) -> f64 {
    let n = APART.len();
    let i = APART.partition_point(|p| p[0] <= run).clamp(1, n - 1);
    let slope = |i: usize| if i == 0 || i == n - 1 { 0. } else { (APART[i + 1][1] - APART[i - 1][1]) / (APART[i + 1][0] - APART[i - 1][0]) };
    let ([a, x], [z, y]) = (APART[i - 1], APART[i]);
    let (len, t) = (z - a, clamp((run - a) / (z - a), 0., 1.));
    let ease = t * t * (3. - 2. * t);
    mix(x, y, ease) + len * t * (1. - t) * ((1. - t) * slope(i - 1) - t * slope(i))
}
/// 상행이 하행보다 얼마나 낮은가. 5호선을 건너는 동안 굴 하나만큼 아래에 있고, 둔촌동 앞에서 같은 높이로
/// 돌아온다. 비탈은 3.5 % 안이다. OSM은 아래에 있다는 것만 적고, 깊이는 추정이다.
fn under(run: f64) -> f64 {
    const LEVEL: f64 = MERGE - 10.;
    if run <= DIVE || run >= LEVEL { 0. } else { elevation(&[[0., 0., DIVE], [368., -6.25, 18.], [LEVEL, 0., 0.]], run) }
}
fn macheon_level(c: &Course, d: f64) -> Option<[f64; 2]> {
    let s = c.nearest(d);
    let run = (d - s.d) * c.dir;
    let y = c.place(d, 0., 0.).y;
    (s.stop.name == "강동" && run > DIVE).then(|| [y, y + under(run)])
}
/// 마천지선에서 강동을 지나 마천 쪽으로 간 거리.
fn past_gangdong(c: &Course, d: f64) -> Option<f64> {
    let st = c.stations.iter().find(|s| s.stop.code == "548").filter(|_| c.line.code == "K5M" && c.line.shared)?;
    Some((d - st.d) * c.dir)
}
/// 두 굴이 모이는 거리. 둔촌동까지 가지 않는 운행에는 없다.
fn merge(c: &Course) -> f64 {
    if c.stations.iter().any(|s| s.stop.name == "둔촌동") { MERGE } else { 0. }
}
/// 반대 선로의 높이에 더하는 값.
pub fn fit_rise(c: &Course, d: f64) -> f64 {
    past_gangdong(c, d).map_or(0., under)
}
/// 두 선로가 저마다의 굴로 가는 곳. 상행은 강동의 셋째 선로가 끝나는 자리부터, 하행은 5호선에서 갈라진 뒤부터다.
pub fn own_bores(c: &Course, d: f64) -> bool {
    if gtx_bore(c, d) {
        return true;
    }
    let from = if c.track.lane.is_some() { DIVE } else { PART };
    past_gangdong(c, d).is_some_and(|run| run >= from && run < merge(c))
}
/// 상행만 제 굴에 있고 하행은 아직 5호선의 상자에 있는 곳인가. 줄기의 모양을 따르지 않는다.
pub fn leaves_trunk(c: &Course, d: f64) -> bool {
    c.line.code == "K5M" && c.track.lane.is_some() && own_bores(c, d)
}
/// 한 상자가 두 굴로 갈라지는 거리와, 그 벽에 보이는 옆 굴까지의 거리. 강동 쪽의 끝벽은 5호선의 상자에 있다.
pub fn bores_part(c: &Course) -> Vec<(f64, f64)> {
    if c.line.code == "KoS" {
        let ends = c.stations.iter().filter_map(|st| walls_of_gtx(c, st)).flatten();
        return ends.map(|d| (d, gap_at(c, d))).collect();
    }
    let Some(from) = past_gangdong(c, 0.).filter(|_| merge(c) > PART) else { return vec![] };
    let d = (merge(c) - from) * c.dir;
    vec![(d, gap_at(c, d))]
}
/// 셋째 선로가 끝나는 자리, 하행이 갈라지는 자리와 제 굴에 드는 자리. 선로를 짓는 칸을 여기서 나눈다.
pub fn part_ends(c: &Course) -> Vec<f64> {
    let Some(from) = past_gangdong(c, 0.) else { return vec![] };
    [DIVE, PART, NOSE].map(|run| (run - from) * c.dir).to_vec()
}
/// 갈라지는 하행의 점마다 [5호선에서의 거리, 5호선 하행에서 바깥으로 떨어진 거리, 마천지선에서의 거리, 마천지선에서
/// 5호선까지의 거리]. 두 선로가 비스듬해, 저마다 제 선로에 수직으로 잰 두 거리는 끝벽 앞에서 0.1 m 다르다.
type Parting = [f64; 4];
struct Leaving(Vec<Parting>);
/// `five`는 5호선의 기준 선형이다. 다른 노선이면 빈 표다.
fn leaving(five: &Course) -> &[Parting] {
    if five.line.code != "K5" || !five.line.shared || five.track.lane.is_some() {
        return &[];
    }
    let find = || {
        let hall = |c: &Course| c.stations.iter().find(|s| s.stop.code == "548").map(|s| s.d);
        let branch = five.track.fork.as_ref().and_then(|f| f.courses().iter().find(|o| o.line.code == "K5M" && o.line.shared));
        let Some((o, from, at)) = branch.and_then(|o| Some((o, hall(o)?, hall(five)?))) else { return Leaving(vec![]) };
        let mut d = at + PART;
        let row = |i: usize| {
            let run = from + PART + i as f64;
            let p = o.frame(run);
            for _ in 0..8 {
                let q = five.frame(d);
                d += (p.x - q.x) * q.dx + (p.z - q.z) * q.dz;
            }
            let q = five.frame(d);
            let x = ((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * five.layout_sign(d);
            // 마천지선에 수직인 선이 5호선을 만나는 자리.
            let mut e = d;
            for _ in 0..8 {
                let q = five.frame(e);
                e -= ((q.x - p.x) * p.dx + (q.z - p.z) * p.dz) / (q.dx * p.dx + q.dz * p.dz);
            }
            let q = five.frame(e);
            let back = ((q.z - p.z) * p.dx - (q.x - p.x) * p.dz) * o.layout_sign(run);
            [d, js::max(0., -x), run, js::max(0., back)]
        };
        Leaving((0..=(NOSE + SEEN - PART) as usize).map(row).collect())
    };
    &five.memo.peek(find).0
}
/// 표에서 `from`째 값이 `v`인 자리의 `to`째 값. 표의 밖에서는 끝의 값이다.
fn read(rows: &[Parting], from: usize, to: usize, v: f64) -> f64 {
    let i = rows.partition_point(|r| r[from] <= v).clamp(1, rows.len() - 1);
    let (a, b) = (rows[i - 1], rows[i]);
    mix(a[to], b[to], clamp((v - a[from]) / (b[from] - a[from]), 0., 1.))
}
/// 5호선의 기준 선형에서 갈라지기 시작하는 거리와 끝벽의 거리.
pub fn nose(five: &Course) -> Option<[f64; 2]> {
    let rows = leaving(five);
    let first = rows.first()?;
    Some([first[0], read(rows, 2, 0, first[2] - PART + NOSE + LIP)])
}
/// 5호선의 기준 선형에서 하행 바깥으로 갈라진 선로까지의 거리. 끝벽을 지나도 이어진다.
pub fn leaving_by(five: &Course, d: f64) -> f64 {
    let rows = leaving(five);
    if rows.is_empty() { 0. } else { read(rows, 0, 1, d) }
}
/// 상자가 바깥으로 넓어진 거리. `at`은 짓는 토막의 가운데이고, 상자가 넓어진 토막이 아니면 0이다.
pub fn widened(five: &Course, at: f64, d: f64) -> f64 {
    if nose(five).is_some_and(|[from, end]| at > from && at < end) { leaving_by(five, d) } else { 0. }
}
/// 넓어진 상자 안에서 상대 노선의 하행까지, 배치 좌표의 거리. 5호선에서는 갈라지는 선로, 마천지선에서는
/// 5호선이다.
pub fn beside_nose(c: &Course, d: f64) -> Option<f64> {
    if !c.line.shared || !matches!(&*c.line.code, "K5" | "K5M") {
        return None;
    }
    if let Some(lane) = &c.track.lane {
        return (c.line.code == "K5").then(|| beside_nose(&lane.course, lane.reference(d)))?.map(|x| gap_at(c, d) - x);
    }
    if c.line.code == "K5" {
        return nose(c).filter(|[from, end]| d > *from && d < *end).map(|_| -leaving_by(c, d));
    }
    let run = past_gangdong(c, d).filter(|run| *run > PART && *run < NOSE)?;
    let rows = leaving(five_of(c, d - run * c.dir)?);
    (!rows.is_empty()).then(|| read(rows, 2, 3, d))
}
/// 마천지선의 기준 선형이 달리는 5호선. `d`는 강동의 거리다.
fn five_of(c: &Course, d: f64) -> Option<&Arc<Course>> {
    crate::seoul::trunk::beside_view(c, d).map(|(five, ..)| five)
}
/// 마천지선의 하행이 5호선의 상자 안에 있는 토막을 5호선의 거리로. 거기서는 5호선이 모두 짓는다.
pub fn in_nose(c: &Course, a: f64, z: f64) -> Option<(Arc<Course>, [f64; 2])> {
    let run = past_gangdong(c, (a + z) / 2.).filter(|_| c.track.lane.is_none())?;
    if run <= PART || run >= NOSE {
        return None;
    }
    let five = five_of(c, (a + z) / 2. - run * c.dir)?;
    let rows = leaving(five);
    (!rows.is_empty()).then(|| (five.clone(), [a, z].map(|d| read(rows, 2, 0, d))))
}
/// `a..z`에 걸친 마천지선의 분기기를 짓는 5호선과 그 구간, 마천지선에서 잰 텅레일의 자리.
pub fn nose_turnout(c: &Course, a: f64, z: f64) -> Option<(Arc<Course>, [f64; 2], f64)> {
    let run = past_gangdong(c, a).filter(|_| c.track.lane.is_none())?;
    let [from, to] = [PART, NOSE].map(|r| a + (r - run) * c.dir);
    let (p, q) = (js::max(a, js::min(from, to)), js::min(z, js::max(from, to)));
    if q - p < 0.01 {
        return None;
    }
    in_nose(c, p, q).map(|(five, span)| (five, span, from))
}
/// 끝벽 너머에서 함께 지을 상대 노선과 그 구간, 그 구간이 짓기를 그치는 끝이면 그 거리.
pub fn past_nose(c: &Course, a: f64, z: f64) -> Option<(Arc<Course>, [f64; 2], Option<f64>)> {
    if !c.line.shared || c.track.lane.is_some() || !matches!(&*c.line.code, "K5" | "K5M") {
        return None;
    }
    let st = c.stations.iter().find(|s| s.stop.code == "548").filter(|s| z > s.d && a < s.d + NOSE + SEEN)?;
    let branch = c.line.code == "K5M";
    let five = if branch { &**five_of(c, st.d)? } else { c };
    let rows = leaving(five);
    let (own, theirs) = if branch { (2, 0) } else { (0, 2) };
    let last = rows.last()?;
    let from = read(rows, 2, own, rows[0][2] - PART + NOSE);
    let (p, q) = (js::max(a, from), js::min(z, last[own]));
    if q - p < 0.01 {
        return None;
    }
    let to = [p, q].map(|d| read(rows, own, theirs, d));
    let other = if branch { five_of(c, st.d)?.clone() } else { c.track.fork.as_ref()?.courses().iter().find(|o| o.line.code == "K5M")?.clone() };
    Some((other, to, (q == last[own]).then_some(to[1])))
}
/// 강동의 셋째 선로가 마천 쪽에서 제 굴로 드는 거리.
pub fn third_end(c: &Course, st: &Platform) -> Option<f64> {
    (c.line.shared && matches!(&*c.line.code, "K5" | "K5M") && st.stop.code == "548").then(|| st.d + c.dir * DIVE)
}

/// 지상과 고가에서 두 선로의 간격이 고른 노선의 그 간격과, 상대식 승강장 사이도 그 값인지.
/// OSM의 두 선은 흔들리나 앞창 영상에서는 두 선로 사이의 통로와 함께 끝까지 고르다. 설계 간격의 자료는 찾지 못했다.
/// - 인천 2호선: OSM은 2.7~7.1 m이고 가운데 값이 4.3 m다. D0nF5q4J4-s 102~159초, 2928~2967초, 3027~3045초에 고르고,
///   궤간으로 재면 120초가 4.45 m, 153초가 4.31 m다. 검암의 승강장 사이는 3.3 m쯤으로 더 좁아 역마다 잰 값을 둔다.
/// - 용인선: OSM은 1.7~8.6 m이고 가운데 값이 4.4 m다. Jt-wJk5vgaQ 186~1770초에 역 안까지 고르고, 궤간으로 재면
///   1167초가 4.27 m, 1770초가 4.31 m다.
/// - 의정부선: OSM은 2.2~7.3 m이고 가운데 값이 4.0 m다. BxtZRlTuhHQ 339~1239초에 역 안까지 고르다. 레일이 없는
///   고무차륜이라 영상에서 재지 못해 OSM의 가운데 값을 쓴다(추정).
/// - 경강선: 지상에서 OSM은 1.4~9 m로 흔들린다. y1SC3C0GhiI 828~2300초의 지상 구간에서 역 안까지 고르고, 궤간으로 재면
///   1434초가 3.97 m, 1797초가 4.11 m, 신둔도예촌의 승강장 사이인 1698초가 3.97 m다.
pub fn steady_gap(c: &Course) -> Option<(f64, bool)> {
    match c.line.code.as_str() {
        "Kb" => Some((4.3, false)),
        "Kk" => Some((4.3, true)),
        "Kj" | "KjD" | "Kh" => Some((4., true)),
        _ => None,
    }
}
/// 반대 선로까지의 거리. 지상과 고가의 역 사이는 OSM에서 잰 값이다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    // 지선의 두 선로는 성수의 서쪽 끝을 벗어나 본선 아래에서 만날 때까지 떨어져 있다.
    let leaving = |c: &Course| c.stations.first().is_some_and(|s| s.stop.name == "성수" && (MARKER..MARKER + 700.).contains(&(d - s.d)));
    if c.line.code == "K2S" && leaving(c) {
        return spread_at(c, d).map(|s| s[0]).filter(|gap| *gap > 0.).unwrap_or(own);
    }
    let mapped = mapped_spread(c, d, own);
    match c.line.code.as_str() {
        // OSM의 두 선은 다리 위에서 3.84~4.53 m로 흔들린다. 그 가운데 값이다.
        "K3" => mix(4.19, mapped, off_bridge(c, d)),
        // 3.72~4.32 m로 흔들린다. 다리의 벽과 보는 3.86 m에 맞추어 지었다.
        "K7" => mix(own, mapped, off_bridge(c, d)),
        // 당산철교는 상판 하나에 두 선로가 나란하다. OSM에서는 곧은 데가 3.70~3.78 m, 굽은 데를
        // 지나 4.04~4.15 m이고, 굽기 시작하는 100 m에서만 두 선의 점이 어긋나 6.4 m까지 벌어진다.
        "K2" if c.frame(d).x < 0. => mix(own, mapped, off_bridge(c, d)),
        // 잠실철교는 4.2 m에서 4.6 m까지 고르게 벌어지다가 잠실나루 쪽 끝 90 m에서만 3.3 m로 준다.
        // 거더를 한 간격으로 지으므로 가운데 값으로 고르게 둔다. 끝에서 좁아지는 것은 그린 이의 오차로 본다(추정).
        "K2" => mix(4.4, mapped, off_bridge(c, d)),
        // 역 사이는 `steady_gap`이고, 여기서는 승강장 사이가 너무 좁게 잰 역만 받친다.
        "Kb" if !c.tunnel(d) => at_least(3.5, mapped),
        // 둔촌동의 승강장 옆 간격에 이른다.
        "K5M" => match past_gangdong(c, d).filter(|run| *run > DIVE) {
            Some(run) => match c.stations.iter().find(|s| s.stop.name == "둔촌동") {
                Some(hall) if (d - hall.d) * c.dir < -hall.half => mix(apart(run), gap_at(c, hall.d), smoothstep(830., 950., run)),
                _ => mapped,
            },
            None => mapped,
        },
        "Kg" | "Km" => super::terminal_yards::fit_gap(c, d, mapped),
        _ => mapped,
    }
}
/// `x`를 `least`보다 작지 않게 한다. 닿는 자리에서 꺾이지 않게 0.4 m에 걸쳐 옮긴다.
fn at_least(least: f64, x: f64) -> f64 {
    const EASE: f64 = 0.4;
    x.max(least) + js::max(0., EASE - (x - least).abs()).powi(2) / (4. * EASE)
}
/// 한강 다리 위에서 0, 벗어나면 1. 상판과 트러스는 두 선로가 나란한 것으로 지었고, OSM의 두
/// 선이 다리 위에서 흔들리는 것은 그린 이의 오차로 본다. 승강장의 간격은 끝까지 같아야 하므로,
/// 승강장이 다리에 가까우면 그 사이에서만 옮기고, 붙어 있으면(자양) 승강장 끝부터 다리 위에서 옮긴다.
pub(super) fn off_bridge(c: &Course, d: f64) -> f64 {
    const EASE: f64 = 60.;
    let side = |edge: f64, out: f64| {
        let s = c.nearest(edge);
        let room = (edge - s.d).abs() - platform_reach(c, s, edge - s.d) - 1.;
        let (from, ease) = if room < 30. { (room - EASE, EASE) } else { (0., room.min(EASE)) };
        smoothstep(from, from + ease, out)
    };
    // 다리의 끝에서 `EASE`보다 멀면 1이라 셈하지 않는다. 1 m는 반올림의 여유다.
    let near = |s: &&Span| s.a - d < EASE + 1. && d - s.b < EASE + 1.;
    spans(c).iter().filter(near).map(|s| side(s.a, s.a - d).max(side(s.b, d - s.b))).fold(1., f64::min)
}
/// 지상에서 가운데 두 본선이 곧고 바깥의 대피선이 갈라지는 역. OSM에서 쟀다.
struct Refuge {
    line: &'static str,
    code: &'static str,
    /// 본선에서 대피선까지. 왼쪽과 오른쪽을 평균한 값이다. 곤지암은 10.3~11.5 m, 부발은
    /// 왼쪽 10.2 m와 오른쪽 11.4 m, 지축은 5.5 m와 4.5 m라 한쪽에서 0.6 m까지 다르다.
    width: f64,
    /// 정차점에서 [대피선이 휘기 시작하는 자리, 분기기]까지. 하행이 떠나온 쪽과 가는 쪽.
    ends: [[f64; 2]; 2],
}
const REFUGES: [Refuge; 3] = [
    // OSM 635106247, 635106243. 구파발 쪽 171 m에서 갈라져 승강장 끝까지만 본선과 한 높이다. 그
    // 너머는 `leads`가 잇는다.
    Refuge { line: "K3", code: "319", width: 5., ends: [[0., 1.], [113., 171.]] },
    // OSM 584256531, 584256538, 1434651156, 1434651159.
    Refuge { line: "Kh", code: "K415", width: 10.9, ends: [[100., 255.], [100., 250.]] },
    // OSM 584251558, 584251559, 892900375, 892900377.
    Refuge { line: "Kh", code: "K418", width: 10.8, ends: [[115., 274.], [85., 263.]] },
];
fn refuge(c: &Course, st: &Platform, side: f64) -> Option<(&'static Refuge, bool)> {
    let row = REFUGES.iter().find(|r| r.line == c.line.code && r.code == st.stop.code)?;
    Some((row, side * c.dir > 0.))
}
fn macheon_side(c: &Course, st: &Platform, side: f64) -> bool {
    third_end(c, st).is_some() && side * c.dir > 0.
}
/// 대피선까지의 거리.
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    let s = c.nearest(d);
    if c.line.code == "KoS" {
        let plan = Passing::of(&s.stop.code).filter(|_| s.siding.as_deref() == Some("through"));
        return plan.map_or(0., |p| p.at(s.half, (d - s.d) * c.dir));
    }
    if macheon_side(c, s, d - s.d) {
        let far = js::abs(d - s.d);
        return if far <= s.half { own } else if far <= DIVE + 1e-6 { siding_at(c, s.d) } else { 0. };
    }
    if sindorim_side(c, s, d - s.d) {
        return if js::abs(d - s.d) <= SINDORIM_END + 1e-6 { -OUTER_ROAD } else { 0. };
    }
    let Some((row, ahead)) = refuge(c, s, d - s.d) else { return own };
    if level_lead(c, s, d) == Some(false) {
        return 0.;
    }
    let ([from, to], far) = (row.ends[usize::from(ahead)], js::abs(d - s.d));
    -row.width * (1. - smoothstep(from, to, far))
}
/// 지축에서 기지로 가는 두 선로가 본선과 한 높이에 나란한 곳인가. 다른 역에서는 `None`이다.
pub fn level_lead(c: &Course, st: &Platform, d: f64) -> Option<bool> {
    let run = (d - st.d) * c.dir;
    (c.line.shared && c.line.code == "K3" && st.stop.code == "319").then(|| run >= st.half - 1e-6 && run <= 171. + 1e-6)
}
/// 지축의 기지선. 하행 바깥의 선로는 두 본선의 밑을 지나고, 상행 바깥의 선로는 그대로 멀어진다. OSM의
/// 점들(635106247과 635106264, 635106243)이고, 끝점에서 배경의 구내 선로에 잇는다. 승강장 끝부터
/// 벽 너머로 내려가는 것은 2017년 운전실 영상(-9OR7YaHIpM 90~123초)에서 보았다. 비탈의 값은 추정이다.
const LEADS: [&[XY]; 2] = [
    &[[-5665.2, -9102.9], [-5836.5, -9130.4], [-5864.0, -9135.6], [-5881.8, -9141.7], [-5967.9, -9177.5]],
    &[[-5608.2, -9116.2], [-5899.6, -9167.2], [-5921.2, -9170.6]],
];
/// 삼송 쪽으로 여기까지 두 본선이 저마다의 고가에 있다. 같은 영상의 90초이고 자리는 어림이다.
const DECKS_MEET: f64 = 180.;
/// 기지선 하나. 거리와 배치 좌표의 점들이고, 앞의 값이 기지 쪽이다.
pub struct Lead {
    rows: Vec<[f64; 2]>,
    /// 땅에 다 내려온 자리.
    pub low: f64,
}
impl Lead {
    pub fn span(&self) -> [f64; 2] {
        [self.rows[0][0], self.rows[self.rows.len() - 1][0]]
    }
    /// 점들을 매끄럽게 지나는 선. 승강장 쪽 끝에서는 본선과 나란하다.
    pub fn at(&self, d: f64) -> f64 {
        let r = &self.rows;
        let last = r.len() - 1;
        let i = r.partition_point(|p| p[0] <= d).clamp(1, last);
        let slope = |i: usize| (r[i][1] - r[i - 1][1]) / (r[i][0] - r[i - 1][0]);
        let tangent = |i: usize| match i {
            0 => slope(1),
            _ if i == last => 0.,
            _ => (slope(i) + slope(i + 1)) / 2.,
        };
        let ([a, x], [z, y]) = (r[i - 1], r[i]);
        let u = clamp((d - a) / (z - a), 0., 1.);
        let v = 1. - u;
        x + (y - x) * u * u * (3. - 2. * u) + (z - a) * u * v * (v * tangent(i - 1) - u * tangent(i))
    }
    /// 본선의 높이에서 땅까지 내려온 몫. 두 끝은 30 m씩 둥글게 잇는다.
    pub fn sunk(&self, d: f64) -> f64 {
        const EASE: f64 = 30.;
        let long = self.span()[1] - self.low;
        let x = clamp(self.span()[1] - d, 0., long);
        let run = if x < EASE {
            x * x / (2. * EASE)
        } else if x > long - EASE {
            long - EASE - (long - x).powi(2) / (2. * EASE)
        } else {
            x - EASE / 2.
        };
        run / (long - EASE)
    }
}
struct Leads(Vec<Lead>);
/// 지축의 두 기지선. 3호선의 기준 선형에만 있다.
pub fn leads(c: &Course) -> &[Lead] {
    if !c.line.shared || c.line.code != "K3" || c.track.lane.is_some() {
        return &[];
    }
    let find = || {
        let Some(st) = c.stations.iter().find(|s| s.stop.code == "319") else { return Leads(vec![]) };
        let start = st.d + st.half;
        let place = |p: &XY| {
            let mut d = st.d;
            for _ in 0..8 {
                let q = c.frame(d);
                d += (p[0] - q.x) * q.dx + (p[1] - q.z) * q.dz;
            }
            let q = c.frame(d);
            [d, ((p[1] - q.z) * q.dx - (p[0] - q.x) * q.dz) * c.layout_sign(d)]
        };
        let lead = |i: usize| {
            let mut rows: Vec<[f64; 2]> = LEADS[i].iter().rev().map(place).collect();
            let own = siding_at(c, start);
            rows.push([start, if i == 0 { own } else { gap_at(c, start) - own }]);
            // 하행 바깥의 선로는 본선 밑에 들기 전에 다 내려와 있다.
            let low = if i == 0 { st.d - 170. } else { rows[0][0] + 8. };
            Lead { rows, low }
        };
        Leads(vec![lead(0), lead(1)])
    };
    &c.memo.peek(find).0
}
/// 두 본선이 저마다의 고가에 있는 지축의 삼송 쪽인가.
pub fn own_decks(c: &Course, d: f64) -> bool {
    let c = c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d)));
    decks_meet(c.0).is_some_and(|[from, to]| (from..to).contains(&c.1))
}
/// 그 구간의 두 끝. 삼송 쪽 끝에서 상판이 하나로 모인다.
pub fn decks_meet(c: &Course) -> Option<[f64; 2]> {
    let st = c.stations.iter().find(|s| s.stop.code == "319").filter(|_| c.line.shared && c.line.code == "K3" && c.track.lane.is_none())?;
    Some([st.d - DECKS_MEET, st.d - st.half])
}
/// 기지선이 상판 밑을 지나 기둥을 세울 수 없는 곳인가. 거기서는 기지선 양옆의 벽이 상판을 받친다(추정).
pub fn lead_below(c: &Course, d: f64) -> bool {
    leads(c).first().is_some_and(|lead| {
        let [from, _] = lead.span();
        d > from - 12. && d < lead.low && (-5.6..gap_at(c, d) + 5.6).contains(&lead.at(js::max(d, from)))
    })
}
/// 대피선 분기기의 끝.
pub fn fit_turnout(c: &Course, st: &Platform, side: f64, own: f64) -> f64 {
    if sindorim_side(c, st, side) {
        return st.d + side * SINDORIM_END;
    }
    if c.line.code == "KoS" {
        return Passing::of(&st.stop.code).map_or(own, |p| st.d + side * p.ends(st.half, side * c.dir > 0.)[1]);
    }
    if macheon_side(c, st, side) {
        return st.d + side * DIVE;
    }
    refuge(c, st, side).map_or(own, |(row, ahead)| st.d + side * row.ends[usize::from(ahead)][1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::way::far_siding_at;
    use crate::seoul::network::Database;

    /// 먼 다리를 거르지 않고 모두 셈한 것과 비트까지 같다.
    #[test]
    fn far_bridges_do_not_change_the_share() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for key in ["K2", "K3", "K4", "K7"] {
            for c in db.trunk(key) {
                let all = |d: f64| {
                    let side = |edge: f64, out: f64| {
                        let s = c.nearest(edge);
                        let room = (edge - s.d).abs() - platform_reach(&c, s, edge - s.d) - 1.;
                        let (from, ease) = if room < 30. { (room - 60., 60.) } else { (0., room.min(60.)) };
                        smoothstep(from, from + ease, out)
                    };
                    spans(&c).iter().map(|s| side(s.a, s.a - d).max(side(s.b, d - s.b))).fold(1., f64::min)
                };
                let mut on = 0;
                for d in js::through(-300., c.length + 300., 1.3) {
                    let share = off_bridge(&c, d);
                    assert_eq!(share.to_bits(), all(d).to_bits(), "{key} {d}");
                    on += usize::from(share < 1.);
                }
                assert!(on > 0, "{key}: no bridge");
            }
        }
    }
    /// 인천 2호선의 두 선로는 지상과 고가에서 3.5 m보다 가까워지지 않고, 간격이 갑자기 바뀌지 않는다.
    #[test]
    fn the_roads_of_incheon_2_keep_apart() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for c in db.trunk("Kb") {
            let (mut open, mut steady) = (0, 0);
            for d in (1..c.length as usize).map(|d| d as f64) {
                let (was, gap) = (gap_at(&c, d - 1.), gap_at(&c, d));
                if !c.tunnel(d) {
                    open += 1;
                    assert!((gap - was).abs() < 0.2, "{} {d}: {was} {gap}", c.nearest(d).stop.name);
                    assert!(gap >= 3.5, "{} {d}: {gap}", c.nearest(d).stop.name);
                }
                // 승강장과 굴에서 벗어나면 통로가 들어가는 한 간격이다.
                let st = c.nearest(d);
                let clear = (d - st.d).abs() > st.half + 140. && js::through(-140., 140., 10.).all(|o| !c.tunnel(d + o));
                if clear && d > 200. && d < c.length - 200. {
                    steady += 1;
                    assert!((gap - 4.3).abs() < 0.02, "{} {d}: {gap}", st.stop.name);
                }
            }
            assert!(steady > 2000, "{steady}");
            assert!(open > 4000, "{open}");
        }
    }
    /// 여주의 섬 옆에서 두 선로의 간격은 승강장의 두 끝까지 같고, 그 앞에서는 지도(80 m 13.2, 200 m 11.3, 320 m 9.3 m)처럼
    /// 천천히 모인다.
    #[test]
    fn the_roads_of_yeoju_close_up_slowly() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let [c, _] = db.trunk("Kh");
        let s = c.stations.iter().find(|s| s.stop.name == "여주").unwrap();
        let gap = |t: f64| gap_at(&c, s.d - t);
        let reach = platform_reach(&c, s, -1.);
        for t in js::through(0., reach, 5.) {
            assert!((gap(t) - gap(0.)).abs() < 0.02, "{t}: {} {}", gap(t), gap(0.));
        }
        for (t, want) in [(200., 11.3), (320., 9.3), (520., 4.)] {
            // 앱의 정차점은 지도의 끝점과 몇십 m 다를 수 있다.
            assert!((gap(t) - want).abs() < 1.5, "{t}: {} {want}", gap(t));
        }
    }
    /// 용인선, 의정부선, 경강선의 두 선로는 상대식 승강장 사이에서도 한 간격이다. 섬식 승강장과 단선, 굴의 둘레는 뺀다.
    #[test]
    fn the_even_lines_keep_one_spacing() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for (key, want) in [("Kk", 4.3), ("Kj", 4.), ("Kh", 4.)] {
            for c in db.trunk(key) {
                let mut seen = 0;
                let island = |d: f64| {
                    let s = c.nearest(d);
                    // 여주의 두 선로는 480 m에 걸쳐 모인다.
                    s.layout.as_deref() != Some("side") && (d - s.d).abs() < if key == "Kh" { 490. } else { s.half + 140. }
                };
                let single = |d: f64| c.track.sections.iter().flatten().filter_map(|s| s.single).any(|[a, z]| d > a - 300. && d < z + 300.);
                for d in (200..c.length as usize - 200).map(|d| d as f64) {
                    if island(d) || single(d) || js::through(-140., 140., 10.).any(|o| c.tunnel(d + o)) {
                        continue;
                    }
                    seen += 1;
                    let gap = gap_at(&c, d);
                    assert!((gap - want).abs() < 0.02, "{key} {} {d}: {gap}", c.nearest(d).stop.name);
                }
                assert!(seen as f64 > c.length * if key == "Kh" { 0.2 } else { 0.5 }, "{key}: {seen}");
            }
        }
    }
    /// 마천에서 오는 선로는 5호선의 두 선로를 굴 하나 넘게 아래에서 건너고, 갈라지는 자리에서 두 노선의
    /// 선로가 옆으로도 위아래로도 꺾이지 않는다.
    #[test]
    fn the_road_from_macheon_dives_under_line_5() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let ([five, _], [down, up]) = (db.trunk("K5"), db.trunk("K5M"));
        let at = |c: &Course| c.stations.iter().find(|s| s.stop.name == "강동").unwrap().d;
        let (d5, d) = (at(&five), at(&down));
        let road = |run: f64| down.place(d + run, gap_at(&down, d + run) * down.layout_sign(d + run), down.beside(d + run));
        // 승강장 옆의 셋째 선로에서 제 굴로 옆으로 건너뛰지 않는다.
        let jump = gap_at(&down, d + DIVE + 0.01) - gap_at(&down, d + DIVE - 0.01);
        assert!(jump.abs() < 0.02, "{jump}");
        // 둥근 굴(반지름 약 3 m) 둘은 한 상자로 모일 때까지 겹치지 않고, 모일 때는 한 높이다.
        for run in (PART as i32..MERGE as i32).map(f64::from) {
            assert!(gap_at(&down, d + run) > 6.4, "{run}: {}", gap_at(&down, d + run));
        }
        assert_eq!(under(MERGE), 0.);
        // 갈라진 뒤 끝벽까지는 5호선의 상자에 있다. 두 선로가 고르게 벌어지고 높이가 같다.
        let [from, end] = nose(&five).expect("the box parts beyond Gangdong");
        assert!((from - d5 - PART).abs() < 0.01 && leaving_by(&five, from) < 0.02, "{from} {}", leaving_by(&five, from));
        assert!((6.3..7.5).contains(&leaving_by(&five, end)), "{}", leaving_by(&five, end));
        for run in (PART as i32..=NOSE as i32).map(f64::from) {
            let at = read(leaving(&five), 2, 0, d + run);
            let (p, w) = (down.frame(d + run), leaving_by(&five, at));
            let q = five.place(at, -w * five.layout_sign(at), 0.);
            assert!((p.x - q.x).hypot(p.z - q.z) < 0.03 && (p.y - q.y).abs() < 0.03, "{run}: {p:?} {q:?}");
            // 마천지선의 장면에서 본 5호선도 제자리다.
            if let Some(x) = beside_nose(&down, d + run) {
                let r = down.place(d + run, x * down.layout_sign(d + run), 0.);
                let off = |q: crate::course::Frame| (q.x - r.x).hypot(q.z - r.z);
                let near = (-200..=200).map(|i| off(five.place(at + f64::from(i) * 0.02, 0., 0.))).fold(f64::INFINITY, f64::min);
                assert!(near < 0.03, "{run}: line 5 is {near} m away from its place beside the branch");
            }
            let grown = leaving_by(&five, at + 1.) - w;
            // 두 점열을 따로 다듬어 처음 몇 m에서는 몇 mm 오갈 수 있다.
            assert!((-0.01..0.25).contains(&grown), "{run}: {grown}");
        }
        let (mut crossed, mut before) = (0, [f64::NAN; 2]);
        for run in (0..1100).map(f64::from) {
            let (p, q, next) = (road(run), down.frame(d + run), road(run + 1.));
            let grade = (next.y - p.y) / (next.x - p.x).hypot(next.z - p.z);
            assert!(grade.abs() < 0.035, "상행 {run}: {grade}");
            // 상행 열차가 달리는 차선도 같은 자리다.
            let lane = up.frame(up.track.lane.as_ref().unwrap().reference(d + run));
            assert!((lane.x - p.x).hypot(lane.z - p.z) < 0.05 && (lane.y - p.y).abs() < 0.02, "{run}");
            if run <= PART {
                let s = five.frame(d5 + run);
                assert!((s.x - q.x).hypot(s.z - q.z) < 0.02 && (s.y - q.y).abs() < 0.02, "{run}: {s:?} {q:?}");
            }
            let step = [q.y, q.yaw];
            if run > 0. {
                assert!((step[0] - before[0]).abs() < 0.035, "하행 {run}: {step:?} {before:?}");
                assert!((step[1] - before[1]).abs() < 0.0075, "하행 {run}: {step:?} {before:?}");
            }
            before = step;
            for e in (0..600).map(|u| d5 + f64::from(u)) {
                let s = five.frame(e);
                for x in [0., gap_at(&five, e)] {
                    let r = five.place(e, x * five.layout_sign(e), 0.);
                    if (r.x - p.x).hypot(r.z - p.z) < 6.2 && run > DIVE {
                        assert!(s.y - p.y > 5.5, "{run}: {} 아래", s.y - p.y);
                        crossed += 1;
                    }
                }
            }
        }
        assert!(crossed > 20, "{crossed}");
    }
    /// 안전문 띠가 말하는 쪽의 문이 열린다. 국제업무지구의 상행과 발곡에 드는 열차는 오른쪽이다.
    #[test]
    fn trains_open_their_doors_where_the_gates_say() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for (key, code) in [("Ka", "I138"), ("Kj", "U110")] {
            let pair = db.trunk(key);
            let mut edges = vec![];
            for c in &pair {
                let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                assert_eq!(c.door_side(st), -c.dir, "{key} {}", c.dir);
                let p = c.place(st.d, st.side * c.layout_sign(st.d) * st.edge, 0.);
                let road = c.place(st.d, 0., 0.);
                println!("{key} {} {code}: 선로 ({:.1}, {:.1}), 승강장 ({:.1}, {:.1})", c.dir, road.x, road.z, p.x, p.z);
                edges.push([road.x, road.z, p.x, p.z]);
            }
            let apart = |i: usize| (edges[0][i] - edges[1][i]).hypot(edges[0][i + 1] - edges[1][i + 1]);
            if key == "Kj" {
                // 두 방향이 한 선로, 한 승강장에 선다.
                assert!(apart(0) < 0.05 && apart(2) < 0.05, "{edges:?}");
            } else {
                assert!((13. ..15.).contains(&apart(0)), "{edges:?}");
            }
        }
        // 건넘선을 지나면 저마다의 선로다.
        let down = &db.trunk("Kj")[0];
        assert!(gap_at(down, 40.).abs() < 0.05 && gap_at(down, 130.) > 3.);
    }

    /// 발곡의 건넘선 옆에서도 곧은 두 선로가 이어지고, 어느 열차에서나 같은 줄기가 셋을 그린다.
    #[test]
    fn the_two_roads_run_on_beside_the_crossover_at_balgok() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let [branch, back] = db.trunk("Kj");
        for past in [60., 70., 80., 90., 100.] {
            for c in [&branch, &back] {
                let d = c.stations.iter().find(|s| s.stop.code == "U110").unwrap().d + past * c.dir;
                assert!(crate::scene::way::laid(c, d), "{} {past} m: 줄기가 이 선로를 그리지 않는다", c.dir);
            }
            let d = branch.stations.iter().find(|s| s.stop.code == "U110").unwrap().d + past;
            let (trunk, at, own) = crate::seoul::trunk::beside_view(&branch, d).unwrap();
            let (gap, cross) = (gap_at(trunk, at), balgok_cross(trunk, at).unwrap());
            println!("발곡 {past} m: 두 선로 {gap:.2} m, 건넘선 {cross:.2} m");
            assert!(gap > 3. && (cross - own).abs() < 0.001 && cross > -0.001 && cross < gap + 0.001);
            assert!(balgok_cross(&branch, d).unwrap().abs() < 0.001);
        }
    }

    /// 수서~동탄의 역에서 고속열차의 두 본선은 분기기에서 꺾이지 않고 GTX만 갈라진다.
    /// 지도에서 한 점으로 꺾인 네 곳(연신내에서 951, 1415, 3421, 4011 m)을 GTX가 완만하게 돈다.
    #[test]
    fn the_gtx_turns_gently_where_the_map_has_a_corner() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for c in db.trunk("Ko") {
            for w in c.stations.windows(2) {
                let (a, b) = (w[0].d + 120., w[1].d - 120.);
                let radius = |d: f64| 1. / js::max(1e-6, js::abs(c.curvature(d)));
                let sharp = (0..((b - a) / 2.) as usize).map(|i| a + 2. * i as f64).min_by(|p, q| radius(*p).total_cmp(&radius(*q))).unwrap();
                println!("{} {} - {}: R{:.0} at {:.0} m", c.dir, w[0].stop.name, w[1].stop.name, radius(sharp), sharp - w[0].d);
                assert!(radius(sharp) > 450., "{} {}: R{:.0} at {:.0} m", c.dir, w[0].stop.name, radius(sharp), sharp - w[0].d);
            }
            if c.dir == 1. {
                let from = c.stations.iter().find(|s| s.stop.name == "연신내").unwrap().d;
                for at in [951., 1415., 3421., 4011.] {
                    let least = (-60..=60).map(|i| js::abs(c.curvature(from + at + 2. * f64::from(i)))).fold(0., js::max);
                    assert!(1. / least > 750., "R{:.0} at {at}", 1. / least);
                }
            }
        }
    }
    #[test]
    fn the_high_speed_roads_run_straight_past_the_gtx() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for c in db.trunk("KoS") {
            let turn = |x: &dyn Fn(f64) -> f64, d: f64| {
                let at = |d: f64| c.place(d, x(d) * c.layout_sign(d), 0.);
                let head = |d: f64| {
                    let (p, q) = (at(d - 2.), at(d + 2.));
                    (q.x - p.x).atan2(q.z - p.z)
                };
                let by = head(d + 30.) - head(d - 30.);
                by.sin().atan2(by.cos()).to_degrees()
            };
            for s in c.stations.iter().filter(|s| s.siding.is_some()) {
                for side in [-1., 1.] {
                    let toe = s.d + side * (Passing::of(&s.stop.code).unwrap().ends(s.half, side * c.dir > 0.)[1] - 30.);
                    if !(100. ..c.length + 300.).contains(&toe) {
                        continue;
                    }
                    let own = turn(&|_| 0., toe);
                    let mains = [turn(&|d| siding_at(&c, d), toe), turn(&|d| far_siding_at(&c, d), toe)];
                    println!("{} {side}: GTX {own:.2} 본선 {mains:.2?}", s.stop.name);
                    // 성남의 두 끝에서는 지도의 본선도 1.3~2도 꺾인다. 두 본선이 함께 돌고 GTX는 거기서 따로 돈다.
                    assert!((mains[0] - mains[1]).abs() < 0.2, "{} {side}: {mains:?}", s.stop.name);
                    assert!((own - mains[0]).abs() > 2., "{} {side}: {own} {mains:?}", s.stop.name);
                    let most = if s.stop.name == "성남" { 2.5 } else { 0.5 };
                    assert!(mains[0].abs() < most, "{} {side}: {mains:?}", s.stop.name);
                }
            }
        }
    }
}
