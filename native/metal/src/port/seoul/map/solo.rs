//! 나머지 계통.
use super::Shared;
use crate::course::{Course, Platform, elevation};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::scene::bridges::spans;
use crate::scene::turnout::platform_reach;
use crate::scene::way::{gap_at, siding_at};
use crate::seoul::lanes::{mapped_spread, spread_at};
use crate::seoul::network::SINJEONG_DIVE;
use crate::seoul::seongsu::ISLAND_PITCH;

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[
    "K2", //
    "K2S", //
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
/// 각역 열차의 선로가 본선에서 갈라지는 역의 점열(seoul/map/roads.rs).
pub const ROADS: &[super::roads::Road] = &[];
/// 줄기 위를 달리는 구간. 한 줄에 하나.
pub const SHARED: &[Shared] = &[
    // 하행은 강동을 지나 270 m에서 갈라진다(OSM 641231859, 641231870). 상행은 강동에서 셋째 선로에 선다.
    Shared::new("K5M", "K5", "방화", "강동").beside(macheon).reach(160., 250.),
    // 발곡~탑석이 모두 같은 선로다. 임시승강장까지 이어지는 쪽이 줄기라 탑석 너머의 선로도 맞는다.
    Shared::new("Kj", "KjD", "발곡", "탑석"),
    // 까치산행은 두 방향 모두 3번 승강장의 선로 하나에 선다. 2호선의 바깥 선로다.
    Shared::new("K2D", "K2", "신도림", "신도림").beside(sinjeong).levels(sinjeong_level).reach(700., 280.),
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
/// 신정지선은 승강장을 지나 2호선의 두 선로 아래를 건너간다. OSM에서는 100~270 m 사이에서
/// 두 선로와 5 m 안쪽으로 붙어 가며 건넌다. 옮겨 가는 모양은 추정이다.
fn sinjeong(c: &Course, d: f64) -> [f64; 2] {
    let outside = -OUTER_ROAD;
    let x = mix(outside, gap_at(c, d) + 6., smoothstep(120., SINJEONG_DIVE[0], past_sindorim(c, d)));
    [x; 2]
}
/// 바깥 선로의 중심까지. scene/way.rs의 측선과 같다.
const OUTER_ROAD: f64 = 4.15;
fn sinjeong_level(c: &Course, d: f64) -> Option<[f64; 2]> {
    let [run, fall] = SINJEONG_DIVE;
    let dive = elevation(&[[0., 0., 69.], [run, -fall, 0.]], past_sindorim(c, d));
    Some([c.place(d, 0., 0.).y + dive; 2])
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
fn off_bridge(c: &Course, d: f64) -> f64 {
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
    if macheon_side(c, s, d - s.d) {
        let far = js::abs(d - s.d);
        return if far <= s.half { own } else { siding_at(c, s.d) * (1. - smoothstep(MACHEON[0], MACHEON[1], far)) };
    }
    let Some((row, ahead)) = refuge(c, s, d - s.d) else { return own };
    let ([from, to], far) = (row.ends[usize::from(ahead)], js::abs(d - s.d));
    let drift = if ahead { 0. } else { row.drift * smoothstep(s.half, 261., far) };
    -(row.width + drift) * (1. - smoothstep(from, to, far))
}
/// 대피선 분기기의 끝.
pub fn fit_turnout(c: &Course, st: &Platform, side: f64, own: f64) -> f64 {
    if macheon_side(c, st, side) {
        return st.d + side * MACHEON[1];
    }
    refuge(c, st, side).map_or(own, |(row, ahead)| st.d + side * row.ends[usize::from(ahead)][1])
}
