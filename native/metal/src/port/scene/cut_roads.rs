//! Streets beside a ramp, kept off its retaining walls. Those of no width go. See scripts/seoul/cut-roads.mjs.
use super::road_network::{Cell, Edit, Road, RoadNetwork};
use crate::course::Course;
use crate::js;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Line -> both ends on the map, both ends in the model, width.
static NARROWED: LazyLock<HashMap<String, Vec<[f64; 9]>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/cut-roads.json")).expect("cut roads"));

/// Streets the map draws into the bed of a side track, the same for every line. See scripts/seoul/yard-roads.py.
static BESIDE_YARDS: LazyLock<Vec<[f64; 10]>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/yard-roads.json")).expect("yard roads"));

/// Tongil-ro over the railway north of Wollong: the ends of each piece after `relane`, whether it is a bridge,
/// and the lift at both ends in dm. The map calls one carriageway a bridge (OSM 233362812) and lets the other,
/// 8 m beside it, cross at the level of the rails (524380685). Both go over here, side by side, with the two
/// lanes each has in the node and link data; that both do, and the lifts, are estimates. No photograph shows
/// the place.
const TONGIL: [([f64; 4], bool, [f64; 2]); 14] = [
    ([-16678.3, -24789.1, -16684.7, -24760.2], false, [0., 8.]),
    ([-16684.7, -24760.2, -16688., -24727.1], false, [8., 27.]),
    ([-16688., -24727.1, -16685., -24702.], false, [27., 38.]),
    ([-16685., -24702., -16681., -24668.], true, [38., 38.]),
    ([-16681., -24668., -16682.2, -24654.7], true, [38., 38.]),
    ([-16682.2, -24654.7, -16681.7, -24628.5], true, [38., 38.]),
    ([-16681.7, -24628.5, -16678.7, -24602.5], true, [38., 19.]),
    ([-16678.7, -24602.5, -16676.5, -24576.8], false, [19., 0.]),
    // Beside the track already, where a street on the ground would be left out.
    ([-16663.4, -24621.4, -16667.8, -24649.2], true, [16., 38.]),
    ([-16667.8, -24649.2, -16673., -24674.], true, [38., 38.]),
    ([-16673., -24674., -16677., -24699.], true, [38., 38.]),
    ([-16677., -24699., -16675., -24726.8], true, [38., 38.]),
    ([-16675., -24726.8, -16670., -24760.4], false, [38., 11.]),
    ([-16670., -24760.4, -16667.8, -24790.], false, [11., 0.]),
];

/// 서부여성회관역 옆 가남로. 지도에는 한 방향 다섯 차로이지만 사진 43904와 43907에서는 고속도로 방음벽 옆의 한 차로
/// 일방통행이고, 출구는 방음벽과 길 사이의 보도에 선다. 역 둘레의 두 교차로 사이만 고친다. 폭은 도로에 연석과
/// 보도가 붙는 가장 좁은 값이고(사진으로는 4~5 m), 서쪽으로 옮긴 1.5 m는 출구가 들어갈 만큼 어림한 것이다.
const GANAM: [([f64; 4], [f64; 4]); 4] = [
    ([-26729., 7247., -26730., 7282.], [-26729., 7247., -26731.5, 7282.]),
    ([-26730., 7282., -26731., 7318.], [-26731.5, 7282., -26732.5, 7318.]),
    ([-26731., 7318., -26732., 7353.], [-26732.5, 7318., -26733.5, 7353.]),
    ([-26732., 7353., -26734., 7397.], [-26733.5, 7353., -26734., 7397.]),
];

/// 도봉역의 동쪽 옆을 나란히 지나는 골목. 지도의 가운데가 하행 레일에서 7.2~8.2 m라, 폭 4 m의 골목이 어림한 폭 5.8 m의 승강장 밑 벽과 대합실로
/// 1.4 m 들어갔다. 레일에서 9.7 m로 옮기고 폭을 3 m로 줄인다. 자리와 폭은 추정이다. 남쪽(z -12467 너머)은 벽과 집 사이에 길이
/// 들어갈 틈이 없어 지도대로 둔다.
const DOBONG: [([f64; 4], [f64; 4]); 6] = [
    ([5999., -12701., 5993., -12658.], [5999., -12701., 5995.4, -12657.7]),
    ([5993., -12658., 5987., -12615.], [5995.4, -12657.7, 5989.4, -12614.7]),
    ([5987., -12615., 5982., -12572.], [5989.4, -12614.7, 5983.5, -12571.8]),
    ([5982., -12572., 5977., -12541.], [5983.5, -12571.8, 5979.2, -12540.7]),
    ([5977., -12541., 5973., -12509.], [5979.2, -12540.7, 5974.8, -12508.8]),
    ([5973., -12509., 5967., -12467.], [5974.8, -12508.8, 5967., -12467.]),
];

/// The widths of the tables come from the map as it was before `relane`. Where that has since narrowed a
/// carriageway to its real lanes, the narrower one holds.
pub fn cut_roads(c: &Course, roads: &mut RoadNetwork) {
    for (ends, bridge, lift) in TONGIL {
        change(roads, ends, |row| Edit::Replace(Box::new(Road { bridge, lift, ..row.clone() })));
    }
    for (ends, [x, z, u, v]) in GANAM {
        change(roads, ends, |row| Edit::Replace(Box::new(Road { x, z, u, v, width: 6., forward: 1., turns: 0., mapped: Some(Box::new((ends, row.width))), ..row.clone() })));
    }
    for (ends, [x, z, u, v]) in DOBONG {
        change(roads, ends, |row| Edit::Replace(Box::new(Road { x, z, u, v, width: 3., mapped: Some(Box::new((ends, row.width))), ..row.clone() })));
    }
    // 가남로와 같은 점에서 갈라지는 골목도 따라 옮긴다.
    change(roads, [-26732., 7353., -26739., 7366.], |row| Edit::Replace(Box::new(Road { x: -26733.5, ..row.clone() })));
    for &[x, z, u, v, x1, z1, u1, v1, width] in NARROWED.get(&*c.line.code).into_iter().flatten() {
        change(roads, [x, z, u, v], |row| {
            if width == 0. {
                return Edit::Drop;
            }
            Edit::Replace(Box::new(Road { x: x1, z: z1, u: u1, v: v1, width: js::min(width, row.width), ..row.clone() }))
        });
    }
    fit_relaned(roads, NARROWED.get(&*c.line.code).map_or(&[][..], Vec::as_slice));
    // What the ramps of the line moved no longer matches the map and stays.
    for &[x, z, u, v, x1, z1, u1, v1, width, chain] in &*BESIDE_YARDS {
        change(roads, [x, z, u, v], |row| Edit::Replace(Box::new(beside_yard(row, [x1, z1, u1, v1], width, chain))));
    }
}
/// 옆 선로에서 떼어 놓은 길. 6 m 밑으로 좁아져도 차가 다니던 길은 차로를 잃지 않는다. 문산 통일로의 북행 차도가
/// 건널목 앞뒤에서 끊겨 차가 한 대도 건너지 않았다.
fn beside_yard(row: &Road, [x, z, u, v]: [f64; 4], width: f64, chain: f64) -> Road {
    let width = js::min(width, row.width);
    Road { x, z, u, v, width, chain, squeezed: row.is_street() && width < 6., ..row.clone() }
}
/// `relane`이 끝을 옮긴 도로는 표에 적힌 지도의 끝으로 찾을 수 없어 표가 듣지 않았다(인천 2호선 검바위의 옹벽 옆).
/// 지도의 끝으로 찾아, 좁아진 차도가 표의 폭 안에 들 만큼만 옮긴다. 그 끝에 이어진 다른 도로도 함께 옮긴다.
fn fit_relaned(roads: &mut RoadNetwork, table: &[[f64; 9]]) {
    let mut moves: Vec<([f64; 2], [f64; 2], f64)> = vec![];
    let mut around: Vec<Cell> = vec![];
    for &[x, z, u, v, x1, z1, u1, v1, width] in table.iter().filter(|row| row[8] > 0.) {
        let ends = [x, z, u, v];
        let (i, j) = middle_cell(ends);
        let Some(id) = roads.cell((i, j)).find(|id| roads[*id].map_ends() == ends) else { continue };
        let row = &roads[id];
        let now = [row.x, row.z, row.u, row.v];
        // 옮기지 않은 도로는 위에서 이미 고쳤다.
        if now == ends || now == [x1, z1, u1, v1] {
            continue;
        }
        let spare = js::max(0., (width - row.width) / 2.);
        for ([a, b], [p, q]) in [([row.x, row.z], [x1, z1]), ([row.u, row.v], [u1, v1])] {
            let far = js::hypot(&[p - a, q - b]);
            let step = far - spare;
            if step < 0.05 {
                continue;
            }
            let to = [a + (p - a) * step / far, b + (q - b) * step / far];
            // 두 줄이 만나는 끝에서는 더 옮기는 쪽을 따른다.
            match moves.iter_mut().find(|m| m.0 == [a, b]) {
                Some(m) if m.2 < step => (m.1, m.2) = (to, step),
                Some(_) => {}
                None => moves.push(([a, b], to, step)),
            }
        }
        let near = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
        around.extend(near);
        roads.edit((i, j), |row| {
            if row.map_ends() != ends || row.width <= width {
                return Edit::Keep;
            }
            Edit::Replace(Box::new(Road { width, ..row.clone() }))
        });
    }
    around.sort_unstable();
    around.dedup();
    let place = |at: [f64; 2]| moves.iter().find(|m| m.0 == at).map_or(at, |m| m.1);
    for cell in around {
        roads.edit(cell, |row| {
            let ([x, z], [u, v]) = (place([row.x, row.z]), place([row.u, row.v]));
            if [x, z, u, v] == [row.x, row.z, row.u, row.v] {
                return Edit::Keep;
            }
            Edit::Replace(Box::new(Road { x, z, u, v, ..row.clone() }))
        });
    }
}
/// 지도에서 두 끝의 가운데가 든 칸.
fn middle_cell([x, z, u, v]: [f64; 4]) -> Cell {
    (((x + u) / 500.).floor() as i32, ((z + v) / 500.).floor() as i32)
}
/// The first road of the map between these ends.
fn change(roads: &mut RoadNetwork, [x, z, u, v]: [f64; 4], with: impl Fn(&Road) -> Edit) {
    let cell = (((x + u) / 500.).floor() as i32, ((z + v) / 500.).floor() as i32);
    let mut found = false;
    roads.edit(cell, |row| {
        if found || (row.x, row.z, row.u, row.v) != (x, z, u, v) {
            return Edit::Keep;
        }
        found = true;
        with(row)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each half of Tongil-ro is on the map as listed, runs on without a step or a gap, and keeps off the other.
    #[test]
    fn both_halves_of_tongil_ro_go_over_the_railway() {
        use super::super::road_network::tests::MAP;
        let (west, east) = TONGIL.split_at(8);
        let width = |[x, z, u, v]: [f64; 4]| {
            let cell = (((x + u) / 500.).floor() as i32, ((z + v) / 500.).floor() as i32);
            let id = MAP.range(cell).find(|id| [MAP[*id].x, MAP[*id].z, MAP[*id].u, MAP[*id].v] == [x, z, u, v]);
            MAP[id.unwrap_or_else(|| panic!("no road at {x}, {z}"))].width
        };
        for half in [west, east] {
            for pair in half.windows(2) {
                assert_eq!(pair[0].0[2..], pair[1].0[..2]);
                assert_eq!(pair[0].2[1], pair[1].2[0]);
            }
            assert!(half.iter().any(|r| r.1));
        }
        for (a, ..) in west {
            let z = (a[1] + a[3]) / 2.;
            let Some((b, ..)) = east.iter().find(|(b, ..)| (js::min(b[1], b[3])..js::max(b[1], b[3])).contains(&z)) else { continue };
            let x = b[0] + (b[2] - b[0]) * (z - b[1]) / (b[3] - b[1]);
            let apart = js::abs(x - (a[0] + a[2]) / 2.);
            assert!(apart > (width(*a) + width(*b)) / 2., "{a:?}: {apart}");
        }
    }

    /// 표의 줄은 모두 지도의 도로를 가리킨다. 차로를 고치며 옮긴 도로도 지도의 끝으로 찾는다.
    #[test]
    fn every_narrowed_road_is_on_the_map() {
        use super::super::road_network::tests::MAP;
        for (line, rows) in &*NARROWED {
            for &[x, z, u, v, ..] in rows {
                let ends = [x, z, u, v];
                assert!(MAP.range(middle_cell(ends)).any(|id| MAP[id].map_ends() == ends), "{line} {ends:?}");
            }
        }
    }

    /// 두 차로 길은 옆 선로 때문에 5.62 m로 좁아져도 차로가 남고, 거울을 접으면 버스 옆으로 다른 차가 지난다. 처음부터
    /// 좁은 골목은 그대로 골목이다.
    #[test]
    fn a_street_squeezed_by_a_side_track_keeps_its_lanes() {
        use super::super::road_models::RoadVehicle;
        use super::super::props::road_cars::street::spec;
        use super::super::road_traffic::{RoadSpan, lanes};
        let row = |width: f64| Road { u: 30., width, forward: 2., chained: true, ..Road::default() };
        let street = beside_yard(&row(7.), [0., 1., 30., 1.], 5.62, 0.);
        assert!(street.is_street() && street.squeezed && street.width == 5.62);
        assert!(beside_yard(&street, [0., 1., 30., 1.], 5., 0.).is_street());
        assert!(!beside_yard(&row(5.), [0., 1., 30., 1.], 4., 0.).is_street());
        let wide = beside_yard(&row(10.), [0., 1., 30., 1.], 8.12, 0.);
        assert!(wide.is_street() && !wide.squeezed);
        let lanes = lanes(&RoadSpan { x: 0., z: 1., dx: 1., dz: 0., length: 30., a: 0., b: 0., width: street.width, forward: 2., back: 0., freeway: false, salt: 5., offset: 0., entry: 0., exit: 0. });
        assert_eq!(lanes.len(), 2);
        // 거울은 한쪽에 0.15 m로 본다(어림).
        let half = |kind| spec(kind).claim().0 - 0.15;
        let apart = js::abs(lanes[0].q - lanes[1].q);
        for kind in [RoadVehicle::Sedan, RoadVehicle::Suv, RoadVehicle::Van, RoadVehicle::Truck] {
            assert!(half(kind) + half(RoadVehicle::Blue) < apart, "{kind:?}: {apart}");
        }
    }

    /// 가남로의 네 토막은 지도에 있는 그대로 적혔고, 옮긴 뒤에도 끝이 서로 맞는다.
    #[test]
    fn ganam_ro_stays_joined_beside_the_station() {
        use super::super::road_network::tests::MAP;
        for (ends, _) in GANAM.iter().chain([&([-26732., 7353., -26739., 7366.], [0.; 4])]) {
            let cell = (((ends[0] + ends[2]) / 500.).floor() as i32, ((ends[1] + ends[3]) / 500.).floor() as i32);
            assert!(MAP.range(cell).any(|id| [MAP[id].x, MAP[id].z, MAP[id].u, MAP[id].v] == *ends), "{ends:?}");
        }
        assert!(GANAM.windows(2).all(|p| p[0].1[2..] == p[1].1[..2]));
        assert_eq!((GANAM[0].1[..2].to_vec(), GANAM[3].1[2..].to_vec()), (GANAM[0].0[..2].to_vec(), GANAM[3].0[2..].to_vec()));
    }

    /// 도봉역 옆 골목의 여섯 토막은 지도에 있는 그대로 적혔고, 옮긴 뒤에도 끝이 서로 맞는다.
    #[test]
    fn the_lane_beside_dobong_stays_joined() {
        use super::super::road_network::tests::MAP;
        for (ends, _) in &DOBONG {
            assert!(MAP.range(middle_cell(*ends)).any(|id| [MAP[id].x, MAP[id].z, MAP[id].u, MAP[id].v] == *ends), "{ends:?}");
        }
        assert!(DOBONG.windows(2).all(|p| p[0].1[2..] == p[1].1[..2] && p[0].0[2..] == p[1].0[..2]));
        assert_eq!((DOBONG[0].1[..2].to_vec(), DOBONG[5].1[2..].to_vec()), (DOBONG[0].0[..2].to_vec(), DOBONG[5].0[2..].to_vec()));
    }
}
