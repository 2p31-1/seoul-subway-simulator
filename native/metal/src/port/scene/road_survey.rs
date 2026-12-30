//! `src/scene/road-survey.ts`.
//!
//! Local checks against MOLIT's 2026-12-01 MOCT_LINK (EPSG:5186, LANES is
//! directional) https://its.go.kr/nodelink/nodelinkRef, release DF_223.
//! OSM has separate one-way carriageways here, often with no lane count.
//! The old extractor assigned the full road width to EACH carriageway.
//!
//! Retain the OSM bends and crossings. The table gives approximate lateral
//! corrections (metres south, by x) to undo the excessive median separation
//! from roads.py divide(). Interpolating the same shared nodes avoids cracks
//! at tile boundaries. Width uses the simulator's 3.25 m pitch, not a
//! surveyed curb width. Chain salts are local selectors, not OSM way IDs.
use super::road_network::Road;
use super::teal_overpass::{RING_LANES, ring_road};
use crate::js;

struct Check {
    road: &'static str,
    z: [f64; 2],
    lanes: f64,
    original: f64,
    east: bool,
    offsets: &'static [(f64, f64)],
    median: bool,
    /// A north-south road: `z` is then the x range, east means south, and
    /// offsets are metres east by z.
    meridian: bool,
}
fn check(salt: f64) -> Option<Check> {
    let (road, z, lanes, original, east, offsets, median): (_, _, _, _, _, &'static [(f64, f64)], _) = match salt as i64 {
        // Achasan-ro, Ttukseom to Seongsu: links 10300091xx/92xx,
        // 10300075xx/76xx and 10300067xx/68xx. Stop before the Konkuk flare.
        6461 => (
            "아차산로",
            [1970., 2660.],
            3.,
            4.,
            true,
            &[(5870.5, 0.), (5990., -2.), (6200., -1.7), (6420., 0.), (6790., -0.7), (7150., -1.5), (7450., -1.2), (7606., 0.)],
            false,
        ),
        4552 => (
            "아차산로",
            [1970., 2660.],
            3.,
            4.,
            false,
            &[(5870.4, 0.), (6200., 0.5), (6420., 2.1), (6790., 1.6), (7150., 0.8), (7450., 1.1), (7598., 0.)],
            false,
        ),
        // Noryangjin-ro, links 11900057xx–60xx, 63xx/64xx, 51xx/52xx.
        // Seoul's central bus corridor: https://mediahub.seoul.go.kr/archives/162243
        2220 => (
            "노량진로",
            [5780., 5940.],
            3.,
            5.,
            true,
            &[(-4607.8, -1.3), (-4200., -1.8), (-3800., -2.1), (-3410., -3.1), (-2750., -2.9), (-2411., -2.2), (-2375., -0.7), (-2290., -0.7), (-2200., -1.1), (-2158., 0.)],
            true,
        ),
        8025 => (
            "노량진로",
            [5780., 5940.],
            3.,
            5.,
            false,
            &[(-4076.9, 1.9), (-3820., 2.5), (-3410., 1.2), (-2750., 1.6), (-2411., 2.4), (-2378., 1.), (-2290., 1.), (-2200., 1.2), (-2161., 0.)],
            true,
        ),
        6303 => ("노량진로", [5780., 5940.], 3., 3., false, &[(-4643., 0.), (-4077., 0.)], true),
        2613 => ("노량진로", [5780., 5940.], 3., 3., true, &[(-4644., 0.), (-4608., 0.)], true),
        // Nodeul-ro past the fish market. Use the main links 11900067xx/68xx
        // and 11900073xx/74xx, not the ramps to the market and the riverbank.
        2207 => (
            "노들로",
            [5440., 5730.],
            2.,
            5.,
            true,
            &[(-4275.5, -4.1), (-4110., -2.5), (-3820., -0.8), (-3250., -0.5), (-2730., -1.), (-2199.9, 0.)],
            false,
        ),
        3585 => (
            "노들로",
            [5440., 5730.],
            2.,
            5.,
            false,
            &[(-4276.4, 4.1), (-4110., 3.5), (-3820., 5.7), (-3250., 6.), (-2730., 4.5), (-2166.1, 0.)],
            false,
        ),
        // Dongil-ro, Suraksan to Nowon. Both one-way halves carry the lane count
        // of the whole road. The same road is mapped as 4+4 just north of here.
        1292 => ("동일로", [6850., 7300.], 4., 8., true, &[(-11825.4, 3.9), (-11770., 6.7), (-10000., 6.7), (-9944.3, 3.)], false),
        7264 => ("동일로", [6850., 7300.], 4., 8., false, &[(-11831.3, -3.), (-11770., -6.7), (-10000., -6.7), (-9951.3, -3.)], false),
        _ => return None,
    };
    let meridian = matches!(salt as i64, 1292 | 7264);
    Some(Check { road, z, lanes, original, east, offsets, median, meridian })
}
fn shift(check: &Check, x: f64) -> f64 {
    let points = check.offsets;
    for i in 1..points.len() {
        let ((a, start), (b, end)) = (points[i - 1], points[i]);
        if x <= b {
            return start + (end - start) * js::max(0., (x - a) / (b - a));
        }
    }
    points[points.len() - 1].1
}
/// 노량진로에서 셋보다 차로가 많은 구간: 줄기, x, 차로 수(버스차로를 넣어 셈). 노량진역 네거리의 서쪽은 북쪽 차도가 버스차로 하나와
/// 일반 차로 셋이고, 네거리의 동쪽과 남쪽 차도는 하나와 둘이다(서울연구데이터서비스의 서울경관기록 2024–25, 노량진역 07L01101과
/// 07L01105). 노들역의 서쪽은 남쪽 차도가 버스차로 없이 유턴 차로를
/// 넣어 다섯, 북쪽 차도가 버스차로 하나와 일반 차로 셋이다(서울경관기록 2019–20, 노량진배수지공원 06L02606). 그 구간이 서쪽으로
/// 어디까지인지는 1번 출구의 자리로 어림했다. 다른 구간은 중앙 정류장의 둘레로, 섬에 내줄 차로를 더한 추정이다.
const NORYANGJIN_WIDE: [(i64, [f64; 2], f64); 10] = [
    (2220, [-4150., -4070.], 4.),
    (2220, [-3540., -3440.], 4.),
    (2220, [-3050., -3000.], 4.),
    (2220, [-2590., -2500.], 4.),
    (2220, [-2420., -2375.], 4.),
    (2220, [-2375., -2158.], 5.),
    (8025, [-4080., -4000.], 4.),
    (8025, [-3570., -3341.], 4.),
    (8025, [-2970., -2910.], 4.),
    (8025, [-2378., -2161.], 4.),
];
/// 월계로53길이 월계역 승강장의 서쪽을 나란히 지나는 자리의 가운데(x). 지도(way 712245634)의 가운데는 7131.8인데 자료가 1 m로
/// 반올림해 7132가 되고, 폭 6 m의 동쪽 끝이 승강장 자리에 0.1 m쯤 걸려 두 토막이 끊겼다. 지도의 자리에서 0.3 m 더 서쪽으로
/// 둔 것과 폭은 추정이다. 동쪽 끝이 7134.5라 3번 출구의 벽(7134.7)에 닿지 않는다.
const WOLGYE_LANE: f64 = 7131.5;
/// 옮기는 토막: 시작하는 z, 두 끝을 옮기는가, 두 끝에서 꺾이는 각(1/100 rad).
const WOLGYE_BENDS: [(f64, [bool; 2], [f64; 2]); 6] = [
    (-7253., [false, false], [-1., -2.]),
    (-7280., [false, true], [-2., 9.]),
    (-7307., [true, true], [9., 0.]),
    (-7345., [true, true], [0., 2.]),
    (-7384., [true, false], [2., 1.]),
    (-7405., [false, false], [1., -3.]),
];
/// The corrected road, or nothing when the original stands.
pub fn survey(road: &Road) -> Option<Road> {
    let &Road { x, z, u, v, width, bridge, forward, back, freeway, salt, stop, .. } = road;
    // Manyang-ro 14ga-gil merges obliquely into Manyang-ro. Project the
    // outer sidewalk corner too (7 m carriageway + 1.64 m paving, 10 cm lip).
    // Both incoming ways share one crossing node. Give the zebra to the
    // through road alone. Slide its intermediate point south on the straight
    // by 2 m so the signal (2.54 m beyond the zebra) also clears the branch.
    let local = width == 7. && !bridge && !freeway && forward == 1. && back == 1.;
    if local && salt == 3826. && x == -2983. && u == x && z == 5852. && v == 5831. {
        return Some(Road { v: v + 2., ..road.clone() });
    }
    if local && u == -2983. && v == 5820. && (salt == 2315. && x == -2971. && z == 5827. || salt == 3826. && x == -2983. && z == 5831.) {
        let setback = (10. * (3.5 * js::hypot(&[12., 7.]) + 5.24 * 7.) / 12.).ceil();
        let through = salt != 2315.;
        let centre = if through { 29. } else { 0. };
        if stop >= setback && road.centre == centre {
            return None;
        }
        let mut out = road.clone();
        if through {
            out.z += 2.;
            out.chain -= 20.;
        }
        out.stop = js::max(stop, setback);
        out.crossing = if through { 2. } else { 0. };
        out.centre = centre;
        return Some(out);
    }
    if width == 7. && forward == 2. && back == 0. && ring_road(road) {
        let (width, forward) = RING_LANES;
        return Some(Road { width, forward, ..road.clone() });
    }
    // Dongho-ro beside Oksu station (Line 3). The map gives this way five lanes,
    // but keeps its line 11–13 m from the middle of the tracks, as on the bridge
    // with two. Five lanes would run across the platform, which ends at 7.7 m.
    if salt == 1884. && forward == 5. && width == 17. && z > 2580. && v > 2580. {
        return Some(Road { width: 7., forward: 2., ..road.clone() });
    }
    // 4호선 옆에서 서쪽으로 가는 길이 가로지르는 큰길(5488)의 포장 7 m 앞에서 끊겨 있다. 교차로를 찾지 못해 정지선도 신호등도
    // 없었고, 차가 빨간불에도 줄지어 들었다. 같은 방향으로 큰길의 차도 안까지 늘인다. 늘인 길이는 추정이다.
    if salt == 2704. && width == 10. && [x, z, u, v] == [205., 7106., 175., 7103.] {
        return Some(Road { u: 157.2, v: 7101.2, ..road.clone() });
    }
    // 세평지하차도로 들어가는 길이 덕영대로에서 갈라지는 6 m 토막. 다섯 차로로 적혀 있으나 이어지는 길은 두 차로다. 이 폭이
    // 네거리를 평평하게 눌러 옆 합류에 1 m 턱을 만든다. 두 차로는 이어지는 길에 맞춘 추정이다.
    if salt == 5258. && forward == 5. && width == 17. && x == 2245. && z == 33727. {
        return Some(Road { width: 7., forward: 2., ..road.clone() });
    }
    // 군포로. 차로 표가 다음 토막의 끝만 0.2 m 옮겨 두 길의 마디가 어긋났고, 지하차도로 내려가는 옹벽이 거기서 1.1 m 깊이로
    // 끊겼다. OSM에서는 두 길(473991411, 1472797182)이 한 마디를 쓴다.
    if salt == 395. && width == 7. && [x, z, u, v] == [-2639., 22947., -2639., 22935.] {
        return Some(Road { u: -2638.8, ..road.clone() });
    }
    if salt == 3861. && width == 6. && forward == 1. {
        let &(_, [near, far], [begin, end]) = WOLGYE_BENDS.iter().find(|(start, ..)| *start == z)?;
        let lane = |moved: bool, x: f64| if moved { WOLGYE_LANE } else { x };
        return Some(Road { x: lane(near, x), u: lane(far, u), begin, end, ..road.clone() });
    }
    let check = check(salt)?;
    if bridge
        || back > 0.
        || freeway
        // 노량진로의 버스차로는 차로 표가 정류장을 보고 이미 적어 둔다.
        || road.bus_lane == 2. && !check.median
        || forward != check.original
        || road.name.as_deref().is_some_and(|name| name != check.road)
    {
        return None;
    }
    let [from, to, side, far] = if check.meridian { [z, v, x, u] } else { [x, u, z, v] };
    if (to > from) != check.east
        || from.min(to) < check.offsets[0].0
        || from.max(to) > check.offsets[check.offsets.len() - 1].0
        || side.min(far) < check.z[0]
        || side.max(far) > check.z[1]
    {
        return None;
    }
    let mut out = road.clone();
    let (side, far) = (side + shift(&check, from), far + shift(&check, to));
    if check.meridian {
        (out.x, out.u) = (side, far);
    } else {
        (out.z, out.v) = (side, far);
    }
    let middle = (x + u) / 2.;
    let wide = NORYANGJIN_WIDE.iter().find(|(id, [a, b], _)| *id as f64 == salt && (*a..*b).contains(&middle));
    let lanes = wide.map_or(check.lanes, |w| w.2);
    out.width = lanes * 3.25 + 0.62;
    out.forward = lanes;
    if out.centre > 0. {
        let delta = out.length() - road.length();
        out.centre = js::max(0., out.centre + js::round(delta * 10.));
    }
    if check.median {
        // 다섯 차로인 노들역 앞의 남쪽 차도에는 버스차로가 없다.
        out.bus_lane = if lanes == 5. { 0. } else { 2. };
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::super::road_network::RoadMap;
    use super::*;

    /// 노량진로는 차로 표가 버스차로를 적은 뒤에도 좁혀지고, 중앙 정류장의 둘레와 역 네거리의 서쪽만 네 차로다.
    #[test]
    fn noryangjin_ro_keeps_its_surveyed_lanes() {
        let map = RoadMap::open();
        let near = (-19..=-8).flat_map(|i| (22..=24).map(move |j| (i, j)));
        let near: Vec<&Road> = near.flat_map(|c| map.range(c)).map(|id| &map[id]).collect();
        let along = |r: &&&Road| {
            let west = if r.salt == 2220. { -4607.8 } else { -4076.9 };
            (r.salt == 2220. || r.salt == 8025.) && r.forward == 5. && r.z.min(r.v) > 5780. && r.x.min(r.u) >= west && r.x.max(r.u) <= -2158.
        };
        let rows: Vec<(&Road, Road)> = near.iter().filter(along).map(|r| (*r, survey(r).unwrap_or_else(|| panic!("고치지 않은 토막 {r:?}")))).collect();
        assert!(rows.len() > 100, "{}", rows.len());
        assert!(rows.iter().all(|(_, r)| if r.forward == 5. { r.bus_lane == 0. } else { r.bus_lane == 2. && (r.forward == 3. || r.forward == 4.) }));
        let wide = rows.iter().filter(|(_, r)| r.forward == 4.).count();
        assert!((15..=36).contains(&wide), "{wide}");
        // 노들역의 서쪽: 넓힌 두 차도가 서로 겹치지 않는다.
        let nodeul = |salt: f64| rows.iter().map(|(_, r)| r).filter(move |r| r.salt == salt && r.x.min(r.u) >= -2378.);
        let at = |r: &Road, x: f64| r.z + (r.v - r.z) * (x - r.x) / (r.u - r.x);
        assert!(nodeul(2220.).count() == 6 && nodeul(2220.).all(|r| r.forward == 5.));
        assert!(nodeul(8025.).count() == 6 && nodeul(8025.).all(|r| r.forward == 4.));
        for (south, north) in nodeul(2220.).flat_map(|s| nodeul(8025.).map(move |n| (s, n))) {
            let (a, b) = (south.x.max(north.u), south.u.min(north.x));
            for x in [a, b] {
                let gap = at(south, x) - at(north, x) - (south.width + north.width) / 2.;
                assert!(a >= b || gap > 0.2, "{x} {gap}");
            }
        }
        // 7번 출구 앞의 북쪽 차도 끝에서 상가의 앞면(z 5803.7)까지 보도가 남는다.
        let (_, front) = rows.iter().find(|(r, _)| r.salt == 8025. && r.x == -3341.1).unwrap();
        assert!(front.forward == 4. && front.z - front.width / 2. - 5803.7 > 5., "{front:?}");
    }
    /// 덕영대로에서 세평지하차도로 갈라지는 토막은 이어지는 길과 같은 두 차로다.
    #[test]
    fn the_turn_into_sepyeong_underpass_is_as_wide_as_the_road_after_it() {
        let map = RoadMap::open();
        let near: Vec<&Road> = map.range((8, 134)).map(|id| &map[id]).filter(|r| [r.x, r.z, r.u, r.v] == [2245., 33727., 2240., 33730.]).collect();
        assert_eq!(near.len(), 1, "{near:?}");
        let turn = survey(near[0]).expect("고친 토막");
        assert!(turn.width == 7. && turn.forward == 2. && [turn.x, turn.z, turn.u, turn.v] == [2245., 33727., 2240., 33730.], "{turn:?}");
    }
    /// 4호선 옆의 길은 가로지르는 큰길의 포장 안에서 끝난다.
    #[test]
    fn the_road_beside_line_4_reaches_the_avenue() {
        let map = RoadMap::open();
        let near: Vec<&Road> = map.range((0, 28)).map(|id| &map[id]).collect();
        let short: Vec<&&Road> = near.iter().filter(|r| r.salt == 2704. && [r.u, r.v] == [175., 7103.]).collect();
        assert_eq!(short.len(), 1, "{short:?}");
        let fixed = survey(short[0]).expect("고친 토막");
        let paved = |r: &Road| {
            near.iter().filter(|o| o.salt == 5488.).any(|o| {
                let (dx, dz) = ((o.u - o.x) / o.length(), (o.v - o.z) / o.length());
                let (x, z) = (r.u - o.x, r.v - o.z);
                (0. ..=o.length()).contains(&(x * dx + z * dz)) && (z * dx - x * dz).abs() < o.width / 2.
            })
        };
        assert!(!paved(short[0]) && paved(&fixed), "{fixed:?}");
        assert!([fixed.x, fixed.z] == [205., 7106.] && fixed.length() < 48.1, "{fixed:?}");
    }
    /// 군포로의 두 토막은 지하차도로 내려가는 길에서 같은 마디로 이어진다.
    #[test]
    fn gunpo_ro_stays_joined_above_its_underpass() {
        let map = RoadMap::open();
        let cells = (-11..=-10).flat_map(|i| (91..=92).map(move |j| (i, j)));
        let near: Vec<&Road> = cells.flat_map(|c| map.range(c)).map(|id| &map[id]).collect();
        let upper: Vec<&&Road> = near.iter().filter(|r| r.salt == 395. && [r.u, r.v] == [-2639., 22935.]).collect();
        assert_eq!(upper.len(), 1, "{upper:?}");
        let fixed = survey(upper[0]).expect("고친 토막");
        let next = near.iter().filter(|r| r.salt == 309. && [r.x, r.z] == [fixed.u, fixed.v]).count();
        assert!(next == 1 && [fixed.x, fixed.z] == [-2639., 22947.], "{fixed:?}");
    }
    /// 월계로53길은 옮긴 뒤에도 토막이 이어지고, 승강장 옆에서 3번 출구의 벽(x 7134.7)에 닿지 않는다.
    #[test]
    fn wolgye_lane_stays_joined_beside_the_platform() {
        let map = RoadMap::open();
        let cells = (27..=29).flat_map(|i| (-31..=-28).map(move |j| (i, j)));
        let mut rows: Vec<Road> = cells.flat_map(|c| map.range(c)).map(|id| &map[id]).filter(|r| r.salt == 3861.).map(|r| survey(r).unwrap_or_else(|| r.clone())).collect();
        rows.sort_by(|a, b| a.chain.total_cmp(&b.chain));
        rows.dedup_by(|a, b| a.chain == b.chain);
        assert_eq!(rows.iter().filter(|r| r.x == WOLGYE_LANE).count(), 3);
        for pair in rows.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            assert!(a.u == b.x && a.v == b.z && a.end == b.begin, "{a:?} {b:?}");
            // 꺾이는 각은 두 토막의 방향에서 나온다.
            let turn = 100. * ((b.u - b.x).atan2(b.z - b.v) - (a.u - a.x).atan2(a.z - a.v));
            assert!((turn - a.end).abs() < 1.1, "{turn} {a:?}");
        }
        for r in rows.iter().filter(|r| r.x == WOLGYE_LANE && r.u == WOLGYE_LANE) {
            assert!(r.x + r.width / 2. < 7134.7, "{r:?}");
        }
    }
}
