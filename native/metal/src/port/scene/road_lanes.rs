//! 상하행이 갈라진 도로의 차로 수와 자리.
//!
//! 지도 자료는 차로 수가 적히지 않은 일방 도로에 왕복 도로의 값을 주고, 넓어진 만큼 상하행을 벌려 놓았다.
//! scripts/seoul/road-lanes.py가 국토교통부 표준노드링크의 방향별 차로 수와 OSM의 가운데 선으로 고친 표를
//! 쓴다. 폭은 3.25 m 차로로 셈한 값이고 연석을 잰 값이 아니다.
use super::road_network::Road;
use crate::js;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::LazyLock;

/// 데시미터로 적은 두 끝.
type Ends = [i32; 4];
#[derive(Clone, Copy)]
struct Lanes {
    ends: Ends,
    width: u8,
    forward: u8,
    chain: i32,
    bends: [i8; 2],
    bus: u8,
}
/// 지하차도의 어귀에 닿은 길. 표를 만들 때 끊긴 갈래로 잘못 보고 옆 큰길의 가장자리로 끌어가, 이미 옮긴 굴의
/// 어귀와 천천지하차도에서 4.4 m, 평택지제 남쪽에서 5.9 m 어긋났다. 끌기 전의 두 끝과 꺾임으로 되돌린다. 값은 표에서 거꾸로 셈했다.
/// scripts/seoul/road-lanes.py도 고쳤으므로 표를 다시 만들면 앞의 네 줄은 없어도 된다.
///
/// 마지막 두 줄은 평촌지하차도 남쪽에서 좁아진 길이 다섯 차로로 돌아오는 토막이다. 다섯 차로의 끝은 옮기지 않은 큰길에
/// 닿는데 표가 1.6 m 떼어 놓았다. 그 끝만 지도의 자리로 되돌린다. 좁아진 쪽의 끝은 앞 토막과 이어져 있어 그대로 둔다.
#[rustfmt::skip]
const MOUTHS: [(Ends, Ends, [i8; 2]); 6] = [
    ([-30780, 357853, -30349, 357853], [-30780, 357808, -30349, 357809], [0, 0]),
    ([-30349, 357853, -29919, 357845], [-30349, 357809, -29920, 357810], [0, 0]),
    ([84894, 616560, 84524, 616310], [84882, 616577, 84512, 616328], [-1, 0]),
    ([85253, 616811, 84894, 616560], [85243, 616826, 84882, 616577], [1, -1]),
    ([-4912, 199795, -4938, 200117], [-4885, 199797, -4919, 200119], [2, 6]),
    ([-4938, 200117, -4973, 200440], [-4919, 200119, -4973, 200440], [6, 0]),
];
static TABLE: LazyLock<HashMap<Ends, Lanes>> = LazyLock::new(|| {
    let mut text = vec![];
    flate2::read::GzDecoder::new(&include_bytes!("../data/road-lanes.bin")[..]).read_to_end(&mut text).expect("road lanes");
    let rows: Vec<(i32, i32, i32, i32, i32, i32, i32, i32, u8, u8, i32, i8, i8, u8)> = serde_json::from_slice(&text).expect("road lanes");
    let row = |(x, z, u, v, a, b, c, d, width, forward, chain, begin, end, bus)| {
        ([x, z, u, v], Lanes { ends: [a, b, c, d], width, forward, chain, bends: [begin, end], bus })
    };
    let mut table: HashMap<Ends, Lanes> = rows.into_iter().map(row).collect();
    for (key, ends, bends) in MOUTHS {
        if let Some(lanes) = table.get_mut(&key) {
            (lanes.ends, lanes.bends) = (ends, bends);
        }
    }
    table
});
fn key(ends: [f64; 4]) -> Ends {
    ends.map(|v| js::round(v * 10.) as i32)
}
/// 지도의 끝점(데시미터)이 고친 도로와 함께 옮겨 간 자리. 표에 없는 길이 거기에 이어질 때 쓴다.
pub fn moved_ends(points: &HashSet<[i32; 2]>) -> HashMap<[i32; 2], [f64; 2]> {
    let ends = TABLE.iter().flat_map(|(from, fix)| [0, 2].map(|i| ([from[i], from[i + 1]], [fix.ends[i], fix.ends[i + 1]])));
    ends.filter(|(from, _)| points.contains(from)).map(|(from, to)| (from, to.map(|v| f64::from(v) / 10.))).collect()
}
/// 지도의 토막을 고친다. 지도에서의 두 끝은 `mapped`에 남는다.
pub fn relane(road: &mut Road) {
    let ends = [road.x, road.z, road.u, road.v];
    let Some(fix) = TABLE.get(&key(ends)) else { return };
    // 폭이 0인 줄은 좁아진 큰길까지 끝점만 옮기는 옆길이고, 나머지는 앞으로만 달리는 길이다.
    let side = fix.width == 0;
    if !side && (!road.chained || road.back > 0. || road.freeway) {
        return;
    }
    let (before, width) = (road.length(), road.width);
    [road.x, road.z, road.u, road.v] = fix.ends.map(|v| f64::from(v) / 10.);
    if !side {
        (road.width, road.forward, road.chain) = (fix.width.into(), fix.forward.into(), fix.chain.into());
        road.bus_lane = fix.bus.into();
        [road.begin, road.end] = fix.bends.map(f64::from);
    }
    if road.centre > 0. {
        road.centre = js::max(0., road.centre + js::round((road.length() - before) * 10.));
    }
    road.mapped = Some(Box::new((ends, width)));
}

#[cfg(test)]
mod tests {
    use super::super::road_network::{RoadId, tests::MAP};
    use super::*;

    #[test]
    fn corrected_carriageways_stay_joined_and_only_get_narrower() {
        let raw = MAP.raw();
        let mut found = 0;
        let mut ends: HashMap<[i32; 2], HashSet<[i32; 2]>> = HashMap::new();
        for id in 0..MAP.len() as RoadId {
            let (r, old) = (&MAP[id], &raw[id as usize]);
            let (a, b) = (key([r.x, r.z, r.u, r.v]), key([old.x, old.z, old.u, old.v]));
            for i in [0, 2] {
                ends.entry([b[i], b[i + 1]]).or_default().insert([a[i], a[i + 1]]);
            }
            let side = TABLE.get(&b).is_some_and(|fix| fix.width == 0);
            assert_eq!(r.mapped.is_some(), side || TABLE.contains_key(&b) && old.chained && old.back == 0. && !old.freeway);
            if r.mapped.is_none() {
                continue;
            }
            found += 1;
            if side {
                assert!(r.length() > 0.9 && js::hypot(&[r.x - old.x, r.z - old.z]) + js::hypot(&[r.u - old.u, r.v - old.v]) < 30., "{r:?} {old:?}");
                continue;
            }
            assert!(r.width <= old.width && r.forward <= old.forward && r.forward >= 1., "{r:?} {old:?}");
            assert!(r.length() > 0.39 && js::hypot(&[r.x - old.x, r.z - old.z]) < 12., "{r:?} {old:?}");
            let along = (r.u - r.x) * (old.u - old.x) + (r.v - r.z) * (old.v - old.z);
            assert!(along > 0.7 * r.length() * old.length(), "{r:?} {old:?}");
        }
        // 지하차도의 토막은 지도가 아니라 road-underpasses.json에 있다.
        assert!(found <= TABLE.len() && found + 400 > TABLE.len(), "{found} {}", TABLE.len());
        let torn: Vec<_> = ends.iter().filter(|(_, to)| to.len() > 1).collect();
        assert!(torn.is_empty(), "{} {:?}", torn.len(), &torn[..torn.len().min(5)]);
    }
    /// 차도를 좁혀도 정류장은 그 길에 남는다.
    #[test]
    fn stops_keep_their_streets() {
        use super::super::{bus_routes::nearby_bus_stops, bus_shelter::bus_berth};
        let raw = MAP.raw();
        let (mut kept, mut lost) = (0, vec![]);
        for stop in nearby_bus_stops(0., 0., 1e6) {
            let tiles = |v: f64| ((v - 50.) / 250.).floor() as i32..=((v + 50.) / 250.).floor() as i32;
            let near: Vec<RoadId> = tiles(stop.x).flat_map(|i| tiles(stop.z).map(move |j| (i, j))).flat_map(|c| MAP.range(c)).collect();
            if bus_berth(stop, near.iter().map(|id| (*id, &raw[*id as usize]))).is_none() {
                continue;
            }
            match bus_berth(stop, near.iter().map(|id| (*id, &MAP[*id]))) {
                Some(_) => kept += 1,
                None => lost.push(&stop.name),
            }
        }
        assert!(kept > 600 && lost.len() < 8, "{kept} {lost:?}");
    }
    /// 차로 수가 그대로인 길은 좁아진 이웃과 이어지는 데서만 옮긴다. 폭이 7 m로 같아도 두 차로에서 한 차로로 준 길은 세지 않는다.
    #[test]
    fn streets_that_keep_their_lanes_stay_in_place() {
        let raw = MAP.raw();
        let mut moved = vec![];
        for id in 0..MAP.len() as RoadId {
            let (r, old) = (&MAP[id], &raw[id as usize]);
            let far = js::max(js::hypot(&[r.x - old.x, r.z - old.z]), js::hypot(&[r.u - old.u, r.v - old.v]));
            if r.mapped.is_some() && r.back == 0. && r.width == old.width && r.forward == old.forward && r.width >= 7. && far > 1.5 {
                moved.push((r.length(), far, r.x, r.z));
            }
        }
        let length: f64 = moved.iter().map(|m| m.0).sum();
        moved.sort_by(|a, b| b.1.total_cmp(&a.1));
        assert!(length < 1500., "{length} {:?}", &moved[..5]);
    }
}
