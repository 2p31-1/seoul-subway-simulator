//! 도로 위를 지나는 도로. 지도 자료의 다리는 땅에서 3.8 m만 떠 있어, 다리끼리 엇갈리면 바닥판이 서로
//! 뚫고 다리 밑으로는 버스가 지나지 못했다. 위에 있는 다리를 여기서 들어 올린다. 끝점이 어긋난 채
//! 같은 높이에서 만나는 도로는 높이를 서로 잇는다.
use super::road_network::{Road, RoadId, RoadNetwork};
use super::ttukseom::ramp_row;
use crate::js;
use std::collections::HashMap;
use std::sync::LazyLock;

/// 밑 도로면에서 위 도로면까지. 버스 3.4 m, 바닥판과 들보 1.7 m, 틈 0.5 m다. 실제 다리의 높이를
/// 잰 값은 아니다.
pub const STOREY: f64 = 5.6;

/// 엇갈리는 다리 가운데 위에 있는 것과 그 밑에 놓인 다리의 수. scripts/seoul/road-layers.py가 쓴다.
fn table() -> &'static HashMap<[i64; 4], f64> {
    static TABLE: LazyLock<HashMap<[i64; 4], f64>> = LazyLock::new(|| {
        let rows: Vec<[f64; 5]> = serde_json::from_str(include_str!("../data/road-layers.json")).unwrap();
        rows.into_iter().map(|[x, z, u, v, rank]| (key([x, z, u, v]), rank)).collect()
    });
    &TABLE
}
fn key(ends: [f64; 4]) -> [i64; 4] {
    ends.map(|v| js::round(v * 10.) as i64)
}
/// 밑에 놓인 다리의 수.
pub fn storeys(r: &Road) -> f64 {
    if r.bridge { table().get(&key(r.map_ends())).copied().unwrap_or(0.) } else { 0. }
}

fn paved(r: &Road) -> bool {
    r.chained && r.width >= 6. && r.length() >= 1. && !super::underpass::buried(r)
}
/// 가장 가까운 두 끝과 그 거리.
fn nearest(r: &Road, o: &Road) -> (f64, usize, usize) {
    let ends = |r: &Road| [[r.x, r.z], [r.u, r.v]];
    let (a, b) = (ends(r), ends(o));
    let pairs = (0..4).map(|n| (n / 2, n % 2)).map(|(i, j)| (js::hypot(&[a[i][0] - b[j][0], a[i][1] - b[j][1]]), i, j));
    pairs.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}
/// 두 길의 가운데 선이 만나는 자리. `slack`만큼 못 미친 것도 센다.
fn cross(r: &Road, o: &Road, slack: f64) -> Option<[f64; 2]> {
    let (l, m) = (r.length(), o.length());
    let (dx, dz, ex, ez) = ((r.u - r.x) / l, (r.v - r.z) / l, (o.u - o.x) / m, (o.v - o.z) / m);
    let det = dx * ez - dz * ex;
    if js::abs(det) < 0.38 {
        return None;
    }
    let (x, z) = (o.x - r.x, o.z - r.z);
    let (s, t) = ((x * ez - z * ex) / det, (x * dz - z * dx) / det);
    let on = |s: f64, l: f64| s > -slack && s < l + slack;
    (on(s, l) && on(t, m)).then(|| [r.x + dx * s, r.z + dz * s])
}
/// 갈라진 길의 끝점이 옮겨졌을 수 있는 거리.
fn loose(r: &Road, o: &Road) -> f64 {
    if r.divided || o.divided { 8. } else { 1.5 }
}
/// 다리가 넘는 땅의 도로와 만나는 자리들. 끝점을 나누면 같은 높이의 교차로다.
pub fn beneath(roads: &RoadNetwork, r: &Road) -> Vec<[f64; 2]> {
    if !r.bridge || !paved(r) {
        return vec![];
    }
    let (x, z) = ((r.x + r.u) / 2., (r.z + r.v) / 2.);
    let cells = |q: f64| ((q - 50.) / 250.).floor() as i32..=((q + 50.) / 250.).floor() as i32;
    let near = cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|c| roads.corrected(c)).map(|id| &roads[id]);
    let under = near.filter(|o| !o.bridge && paved(o) && o.salt != r.salt && nearest(r, o).0 >= loose(r, o));
    under.filter_map(|o| cross(r, o, 0.)).collect()
}
/// 같은 높이에서 만나지만 끝점이 다른 두 도로의 가까운 끝: (차례, 끝)과 거리.
pub fn unjoined(roads: &RoadNetwork, ids: &[RoadId]) -> Vec<([(usize, usize); 2], f64)> {
    const BIN: f64 = 64.;
    let mut bins: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    let place = |r: &Road| (((r.x + r.u) / 2. / BIN).floor() as i32, ((r.z + r.v) / 2. / BIN).floor() as i32);
    for (n, id) in ids.iter().enumerate() {
        if paved(&roads[*id]) {
            bins.entry(place(&roads[*id])).or_default().push(n);
        }
    }
    let mut out = vec![];
    for (n, id) in ids.iter().enumerate() {
        let r = &roads[*id];
        if !paved(r) {
            continue;
        }
        let (i, j) = place(r);
        for m in (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).flat_map(|c| bins.get(&c).into_iter().flatten().copied()) {
            let o = &roads[ids[m]];
            if m <= n || o.salt == r.salt || o.freeway != r.freeway {
                continue;
            }
            // 자양의 램프는 이어지는 길과 끝점을 나눈다. 가까운 다른 길은 위나 밑으로 엇갈려, 묶으면 아래층의 본선이
            // 위층으로 끌려 올라간다.
            if ramp_row(r) || ramp_row(o) {
                continue;
            }
            let (gap, a, b) = nearest(r, o);
            let limit = if r.bridge || o.bridge { loose(r, o) } else { 14. };
            if gap > 0.01 && gap < limit && cross(r, o, 1.).is_some() {
                out.push(([(n, a), (m, b)], gap));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bridge_passes_over_what_it_does_not_join() {
        let road = |x: f64, z: f64, u: f64, v: f64, bridge, salt| Road { x, z, u, v, width: 14., bridge, chained: true, salt, ..Road::default() };
        let deck = road(-20., 0., 20., 0., true, 1.);
        let under = road(0., -20., 0., 20., false, 2.);
        let joined = road(-20., 0., -20., 40., false, 3.);
        assert_eq!(cross(&deck, &under, 0.), Some([0., 0.]));
        assert!(nearest(&deck, &under).0 > loose(&deck, &under));
        assert_eq!(nearest(&deck, &joined).0, 0.);
    }
    #[test]
    fn the_interchange_at_siheung_has_an_upper_deck() {
        // 구로디지털단지역 앞에서 시흥대로 위를 넘는 남부순환로.
        let upper = Road { x: -6627., z: 9008., u: -6585., v: 9011., bridge: true, ..Road::default() };
        assert_eq!(storeys(&upper), 1.);
        assert_eq!(storeys(&Road { bridge: false, ..upper }), 0.);
    }
}
