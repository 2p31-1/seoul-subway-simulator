//! 나머지 계통.
use super::Shared;
use super::roads::{self, Road};
use crate::course::{Course, Platform, Track, TrackStop, elevation};
use crate::js;
use crate::lines::{Line, mix, smoothstep};
use crate::scene::bridges::spans;
use crate::scene::turnout::platform_reach;
use crate::scene::way::{gap_at, siding_at};
use crate::seoul::lanes::{mapped_spread, spread_at};
use crate::seoul::network::{Legs, SINJEONG_DIVE, XY};
use crate::seoul::seongsu::ISLAND_PITCH;

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[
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
/// 서는 열차의 선로에서 본선까지의 거리와, 승강장 끝에서 [휘기 시작하는 자리, 분기기].
/// 100 m에 걸쳐 4.15 m를 옮기면 가장 급한 곳이 1:16, 반지름 약 400 m로 15번 분기기에 가깝다.
/// 분기기의 번호와 자리는 추정이다. OSM의 분기기는 역마다 달라 성남에서 앞뒤 376 m와 1160 m,
/// 구성에서 463 m와 152 m이고, 두 선로는 13~20 m 떨어져 있다. 모형의 역 상자는 그보다 좁고 짧다.
///
/// 동탄은 두 선로 사이에 승강장이 있어(scene/stations/dongtan.rs) 13.7 m를 비킨다. OSM의 승강장 옆
/// 거리와 맞춘 추정이다. 100·√(13.7/4.15) = 182 m에 걸쳐 옮겨 가장 급한 곳의 반지름이 다른 역과 같다.
fn passing_plan(code: &str) -> (f64, [f64; 2]) {
    if code == "X111" { (13.7, [64., 246.]) } else { (4.15, [64., 164.]) }
}
fn passing(code: &str, siding: Option<&str>, away: f64) -> f64 {
    let (width, [from, to]) = passing_plan(code);
    if siding == Some("through") { width * (1. - smoothstep(from, to, away)) } else { 0. }
}
/// GTX가 곧은 본선에서 승강장 쪽으로 비켜 가는 거리.
pub fn aside(line: &Line, track: &Track, half: &dyn Fn(&TrackStop) -> f64, d: f64) -> f64 {
    let near = track.stops.iter().min_by(|a, b| js::abs(a.d - d).total_cmp(&js::abs(b.d - d)));
    near.map_or(0., |s| -passing(&line.stops[s.i].code, s.siding.as_deref(), js::abs(d - s.d) - half(s)) * track.opposite.unwrap_or(1.))
}
/// 줄기 위를 달리는 구간. 한 줄에 하나.
pub const SHARED: &[Shared] = &[
    // 하행은 강동을 지나 270 m에서 갈라진다(OSM 641231859, 641231870). 상행은 강동에서 셋째 선로에 선다.
    Shared::new("K5M", "K5", "방화", "강동").beside(macheon).reach(160., 250.),
    // 발곡~탑석이 모두 같은 선로다. 임시승강장까지 이어지는 쪽이 줄기라 탑석 너머의 선로도 맞는다.
    // 발곡에서는 두 방향이 동쪽 선로 하나에 선다.
    Shared::new("Kj", "KjD", "발곡", "탑석").beside(balgok),
    // 까치산행은 두 방향 모두 3번 승강장의 선로 하나에 선다. 2호선의 바깥 선로다.
    // 150 m를 지나면 두 점열이 같은 자리다.
    Shared::new("K2D", "K2", "신도림", "신도림").beside(sinjeong).levels(sinjeong_level).reach(700., SINDORIM_END).taper(35.),
    // 지선의 정차점은 역의 서쪽 끝이다(OSM). 역 가운데에서 서쪽으로 150 m까지 본선과 나란하다.
    // 지선은 130 m쯤부터 내려가므로 본선의 높이에서 그 앞에서 거의 떠난다. 겹치면 비탈이 3.5 %를 넘는다.
    Shared::new("K2S", "K2", "성수", "성수").beside(seongsu).levels(seongsu_level).own_stops().reach(700., 48.).taper(100.),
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
/// 승강장과 그 앞에서는 2호선의 바깥 선로다.
/// 발곡에 드는 열차는 동쪽 승강장(1번)에서 오른쪽 문을 열고, 그 자리에서 되돌아 왼쪽 문으로 손님을 태우고
/// 나간다. 안전문 띠(6143, 34110)는 회룡이 왼쪽이고, 안내판(35470)은 다음 열차가 1번에서 떠난다고 적는다.
/// OSM의 건넘선 554458442는 정차점에서 69~93 m에 있다. 거기를 가운데로 하여 46 m에 걸쳐 건넌다(추정).
/// 자료가 그은 24 m로는 반지름이 20 m쯤이 된다.
fn balgok(c: &Course, d: f64) -> [f64; 2] {
    let gap = gap_at(c, d);
    let past = c.stations.iter().find(|s| s.stop.code == "U110").map_or(f64::INFINITY, |s| (d - s.d) * c.dir);
    [gap * (1. - smoothstep(BALGOK_FORK, BALGOK_FORK + 46., past)), gap]
}
/// 하행이 상행의 선로를 떠나기 시작하는 자리. 정차점에서 잰다.
pub const BALGOK_FORK: f64 = 58.;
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
    [0., if c.nearest(d).stop.name == "강동" { gap - siding_at(c, d) } else { gap }]
}

/// 반대 선로까지의 거리. 지상과 고가의 역 사이는 OSM에서 잰 값이다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    // 지선의 두 선로는 성수를 벗어나 본선 아래에서 만날 때까지 떨어져 있다.
    let leaving = |c: &Course| c.stations.first().is_some_and(|s| s.stop.name == "성수" && (0. ..700.).contains(&(d - s.d)));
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
        _ => mapped,
    }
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
    spans(c).iter().map(|s| side(s.a, s.a - d).max(side(s.b, d - s.b))).fold(1., f64::min)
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
    /// 승강장 끝에서 휘기 시작하는 자리까지 가며 더 벌어지는 거리. 떠나온 쪽만.
    drift: f64,
}
const REFUGES: [Refuge; 3] = [
    // OSM 635106247, 635106243. 구파발 쪽은 171 m에서 본선에 붙는다. 삼송 쪽은 290 m까지
    // 7.6 m로 벌어지며 나란히 가다가 본선 아래를 지나 기지로 간다. 기지로 내려가는 선로는
    // 모형에 없어, 거기서 425 m까지 본선에 붙는 것은 지어낸 것이다.
    Refuge { line: "K3", code: "319", width: 5., ends: [[290., 425.], [113., 171.]], drift: 2.6 },
    // OSM 584256531, 584256538, 1434651156, 1434651159.
    Refuge { line: "Kh", code: "K415", width: 10.9, ends: [[100., 255.], [100., 250.]], drift: 0. },
    // OSM 584251558, 584251559, 892900375, 892900377.
    Refuge { line: "Kh", code: "K418", width: 10.8, ends: [[115., 274.], [85., 263.]], drift: 0. },
];
fn refuge(c: &Course, st: &Platform, side: f64) -> Option<(&'static Refuge, bool)> {
    let row = REFUGES.iter().find(|r| r.line == c.line.code && r.code == st.stop.code)?;
    Some((row, side * c.dir > 0.))
}
/// 강동의 셋째 선로는 천호 쪽에서만 5호선에 붙는다(158 m). 마천 쪽은 307 m까지 나란히 가다가
/// 5호선 아래를 건너 멀어진다(OSM 641231853). 멀어지는 선로는 5호선의 장면에 없어, 거기서
/// 450 m까지 상행 선로에 붙는 것은 지어낸 것이다.
const MACHEON: [f64; 2] = [300., 450.];
fn macheon_side(c: &Course, st: &Platform, side: f64) -> bool {
    c.line.code == "K5" && st.stop.code == "548" && side * c.dir > 0.
}
/// 대피선까지의 거리.
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    let s = c.nearest(d);
    if c.line.code == "KoS" {
        return passing(&s.stop.code, s.siding.as_deref(), js::abs(d - s.d) - s.half);
    }
    if macheon_side(c, s, d - s.d) {
        let far = js::abs(d - s.d);
        return if far <= s.half { own } else { siding_at(c, s.d) * (1. - smoothstep(MACHEON[0], MACHEON[1], far)) };
    }
    if sindorim_side(c, s, d - s.d) {
        return if js::abs(d - s.d) <= SINDORIM_END + 1e-6 { -OUTER_ROAD } else { 0. };
    }
    let Some((row, ahead)) = refuge(c, s, d - s.d) else { return own };
    let ([from, to], far) = (row.ends[usize::from(ahead)], js::abs(d - s.d));
    let drift = if ahead { 0. } else { row.drift * smoothstep(s.half, 261., far) };
    -(row.width + drift) * (1. - smoothstep(from, to, far))
}
/// 대피선 분기기의 끝.
pub fn fit_turnout(c: &Course, st: &Platform, side: f64, own: f64) -> f64 {
    if sindorim_side(c, st, side) {
        return st.d + side * SINDORIM_END;
    }
    if c.line.code == "KoS" {
        return st.d + side * (st.half + passing_plan(&st.stop.code).1[1]);
    }
    if macheon_side(c, st, side) {
        return st.d + side * MACHEON[1];
    }
    refuge(c, st, side).map_or(own, |(row, ahead)| st.d + side * row.ends[usize::from(ahead)][1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::way::far_siding_at;
    use crate::seoul::network::Database;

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
                    let toe = s.d + side * (s.half + passing_plan(&s.stop.code).1[1] - 30.);
                    if !(100. ..c.length + 300.).contains(&toe) {
                        continue;
                    }
                    let own = turn(&|_| 0., toe);
                    let mains = [turn(&|d| siding_at(&c, d), toe), turn(&|d| far_siding_at(&c, d), toe)];
                    println!("{} {side}: GTX {own:.2} 본선 {mains:.2?}", s.stop.name);
                    // 성남의 동탄 쪽은 본선이 곡선이다. 두 본선이 함께 돌고 GTX는 거기서 따로 돈다.
                    assert!((mains[0] - mains[1]).abs() < 0.2, "{} {side}: {mains:?}", s.stop.name);
                    assert!((own - mains[0]).abs() > 2., "{} {side}: {own} {mains:?}", s.stop.name);
                    let curved = s.stop.name == "성남" && side * c.dir > 0.;
                    assert!(curved || mains[0].abs() < 0.5, "{} {side}: {mains:?}", s.stop.name);
                }
            }
        }
    }
}
