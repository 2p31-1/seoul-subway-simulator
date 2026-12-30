//! 지도의 측선이 땅에서 길을 건너는 자리. 도로면은 `RoadGrade`가 레일 높이에 맞추지만 연석과 보도는 길을 따라 이어져
//! 레일을 덮었다. 여기서 연석과 보도를 끊을 자리와 포장에 드러나는 레일을 정한다. 이촌의 군용선은 사진의 치수를 따라
//! base_crossing.rs가, 열차가 달리는 선로는 road_rail.rs가 맡는다. 차단기와 표지는 자료가 없어 두지 않는다.
use super::base_crossing;
use super::geometry::Batch;
use super::land::{Land, Yards};
use super::road_corner::footway;
use super::road_grade::RoadGrade;
use super::road_network::{Road, RoadId};
use super::sidetrack_support::joined;
use super::underpass::buried;
use crate::geom::v3;
use crate::js;
use crate::lines::mix;
use crate::material::WEB_LOOK;

type Row = [f64; 4];
/// 연석과 보도가 끊기는 반너비. 침목의 끝(1.3 m)까지 드러나고 1 m 비탈이 침목에 닿지 않는 가장 작은 값에 가깝다. 추정.
pub(super) const OPEN: f64 = 3.;
/// 레일에서 도로면까지가 이 안이면 같은 높이에서 만난다. 옆길을 내느라 깎인 땅의 측선은 1 m쯤 낮기도 하다.
pub(super) const LEVEL: std::ops::Range<f64> = -0.3..1.6;
/// 차선이 끊기는 반너비, 추정.
const BARE: f64 = 2.;
/// 건너는 자리에서 선로를 따라 이만큼까지 본다. 비스듬한 측선은 다음 토막의 보도 밑으로도 지난다.
const AROUND: f64 = 60.;
/// 측선의 한 토막은 18 m까지이다.
const HALF: f64 = 9.1;

/// 도로 한 토막의 연석과 보도에 걸리는, 땅에서 길을 건너는 측선의 토막들.
#[derive(Default)]
pub struct Rails(Vec<Row>);

fn middle([a, b, u, v]: Row) -> [f64; 2] {
    [(a + u) / 2., (b + v) / 2.]
}
/// 차가 다니는, 땅 위의 보통 길인가. 옆 선로 때문에 6 m보다 좁혀진 길에도 연석과 보도가 있다.
fn plain(r: &Road) -> bool {
    !r.bridge && !r.freeway && !r.is_campus() && !buried(r) && r.is_street() && !base_crossing::near((r.x + r.u) / 2., (r.z + r.v) / 2.)
}
/// 길을 따라 `along`, 옆으로 `aside` 안에 드는 선분의 두 끝: 길을 따라간 거리와 오른쪽으로 잰 거리.
fn clip(r: &Road, [a, b, u, v]: Row, along: [f64; 2], aside: [f64; 2]) -> Option<[[f64; 2]; 2]> {
    let length = r.length();
    let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
    let local = |x: f64, z: f64| [(x - r.x) * dx + (z - r.z) * dz, (z - r.z) * dx - (x - r.x) * dz];
    let (p, q) = (local(a, b), local(u, v));
    let (mut from, mut to) = (0., 1.);
    for (i, [low, high]) in [along, aside].into_iter().enumerate() {
        let way = q[i] - p[i];
        if js::abs(way) < 1e-9 {
            if p[i] < low || p[i] > high {
                return None;
            }
            continue;
        }
        let (s, t) = ((low - p[i]) / way, (high - p[i]) / way);
        from = js::max(from, js::min(s, t));
        to = js::min(to, js::max(s, t));
    }
    (to > from).then(|| [from, to].map(|k| [mix(p[0], q[0], k), mix(p[1], q[1], k)]))
}
/// 길의 가운데 선과 측선이 만나는 점까지 길을 따라간 거리.
fn meeting(r: &Road, row: Row) -> Option<f64> {
    let [[s, q], [t, w]] = clip(r, row, [f64::NEG_INFINITY, f64::INFINITY], [f64::NEG_INFINITY, f64::INFINITY])?;
    let at = (q * w < 0.).then(|| mix(s, t, q / (q - w)))?;
    (0. ..=r.length()).contains(&at).then_some(at)
}
fn rows_near(yards: &Yards, x: f64, z: f64, reach: f64) -> Vec<Row> {
    let reach = reach + HALF;
    let cells = |q: f64| ((q - reach) / 250.).floor() as i32..=((q + reach) / 250.).floor() as i32;
    let mut out = vec![];
    for i in cells(x) {
        for j in cells(z) {
            let rows = yards.get(&(i, j)).into_iter().flatten().copied();
            out.extend(rows.filter(|row| {
                let [a, b] = middle(*row);
                js::abs(a - x) < reach && js::abs(b - z) < reach
            }));
        }
    }
    out
}
impl Rails {
    pub fn beside(grade: &RoadGrade, land: &dyn Land, r: &Road) -> Self {
        let Some(yards) = grade.tracks.yards().filter(|_| !WEB_LOOK && plain(r)) else { return Self::default() };
        let (x, z, length) = ((r.x + r.u) / 2., (r.z + r.v) / 2., r.length());
        let wide = r.width / 2. + footway(r.width) + OPEN;
        let mut rows = rows_near(yards, x, z, length / 2. + wide);
        rows.retain(|row| clip(r, *row, [-OPEN, length + OPEN], [-wide, wide]).is_some());
        // 거의 모든 길은 여기서 끝난다.
        if rows.is_empty() {
            return Self::default();
        }
        // 이 토막과 이어지거나 같은 길인 토막만 본다. 옆길의 건널목 때문에 나란한 길의 보도를 끊지 않는다.
        let reach = length / 2. + AROUND + 25.;
        let cells = |q: f64| ((q - reach) / 250.).floor() as i32..=((q + reach) / 250.).floor() as i32;
        let ends = |o: &Road| [[o.x, o.z], [o.u, o.v]];
        let roads = &*grade.roads;
        let ways: Vec<RoadId> = cells(x)
            .flat_map(|i| cells(z).map(move |j| (i, j)))
            .flat_map(|cell| roads.corrected(cell))
            .filter(|id| {
                let o = &roads[*id];
                let same = r.chained && o.chained && r.salt == o.salt;
                plain(o) && (same || ends(o).iter().any(|p| ends(r).contains(p)))
            })
            .collect();
        let level = |row: Row| {
            ways.iter().any(|id| {
                let o = &roads[*id];
                let Some(t) = meeting(o, row) else { return false };
                let (g, k) = (grade.profile(*id), t / o.length());
                // 그려지는 레일이 도로면과 같은 높이인가.
                let rail = land.siding_rail(mix(o.x, o.u, k), mix(o.z, o.v, k));
                rail.is_some_and(|rail| LEVEL.contains(&(mix(g.a, g.b, k) - rail)))
            })
        };
        rows.retain(|row| {
            let [a, b] = middle(*row);
            land.siding_rail(a, b).is_some() && leads(yards, *row, &level)
        });
        Self(rows)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// 이 자리에서 연석(`edge`)이나 차선을 끊는가.
    pub fn over(&self, x: f64, z: f64, edge: bool) -> bool {
        self.0.iter().any(|&[a, b, u, v]| {
            let (dx, dz) = (u - a, v - b);
            let t = (((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.)).clamp(0., 1.);
            js::hypot(&[a + dx * t - x, b + dz * t - z]) < if edge { OPEN } else { BARE }
        })
    }
    /// 포장에 드러나는 레일. 포장은 레일 머리보다 1 cm쯤 높아 그대로는 레일이 끊겨 보인다. 도로 한 토막은 평평하므로
    /// 레일 하나를 상자 하나로 놓는다. `heights`는 두 끝의 도로면, `along`과 `aside`는 포장의 범위다.
    pub fn lay(&self, street: &Batch, r: &Road, heights: [f64; 2], along: [f64; 2], aside: [f64; 2]) {
        let length = r.length();
        let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
        let point = |[t, q]: [f64; 2]| v3(r.x + dx * t - dz * q, mix(heights[0], heights[1], t / length), r.z + dz * t + dx * q);
        for &[a, b, u, v] in &self.0 {
            let long = js::hypot(&[u - a, v - b]);
            for side in [-1., 1.] {
                let beside = |q: f64| {
                    let (x, z) = ((v - b) / long * q * side, (a - u) / long * q * side);
                    clip(r, [a + x, b + z, u + x, v + z], along, aside).filter(|[p, q]| js::hypot(&[q[0] - p[0], q[1] - p[1]]) > 0.03)
                };
                if let Some(ends) = beside(base_crossing::RAIL - 0.068) {
                    base_crossing::flange(street, ends.map(point), 0.);
                }
                if let Some(ends) = beside(base_crossing::RAIL) {
                    base_crossing::railhead(street, ends.map(point), 0.);
                }
            }
        }
    }
}
/// 이어진 측선을 따라 `AROUND` 안에 `found`인 토막이 있는가.
fn leads(yards: &Yards, row: Row, found: &impl Fn(Row) -> bool) -> bool {
    let mut seen = vec![(row, 0.)];
    let mut n = 0;
    while n < seen.len() {
        let (row, gone) = seen[n];
        n += 1;
        if found(row) {
            return true;
        }
        let [a, b, u, v] = row;
        let gone = gone + js::hypot(&[u - a, v - b]);
        if gone > AROUND {
            continue;
        }
        for [x, z] in [[a, b], [u, v]] {
            for next in joined(yards, x, z) {
                if !seen.iter().any(|(known, _)| known == next) {
                    seen.push((*next, gone));
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 비스듬한 선로가 길의 네모에 드는 만큼만 남고, 길 밖의 선로는 남지 않는다.
    #[test]
    fn a_track_is_clipped_to_the_road() {
        let r = Road { x: 10., z: 0., u: 10., v: 20., width: 14., ..Road::default() };
        // 길은 +z로 가고 오른쪽은 -x이다.
        let [[s, p], [t, q]] = clip(&r, [0., 0., 20., 20.], [0., 20.], [-5., 5.]).unwrap();
        assert!([s - 5., p - 5., t - 15., q + 5.].iter().all(|v| js::abs(*v) < 1e-9), "{s} {p} {t} {q}");
        assert!(clip(&r, [16., 0., 16., 20.], [0., 20.], [-5., 5.]).is_none());
        assert!(js::abs(meeting(&r, [0., 0., 20., 20.]).unwrap() - 10.) < 1e-9);
        assert!(meeting(&r, [0., 30., 20., 30.]).is_none() && meeting(&r, [16., 0., 16., 20.]).is_none());
    }

    /// 옆 선로 때문에 6 m보다 좁혀진 길에도 연석과 보도가 있어 측선에서 끊는다. 처음부터 좁은 골목에는 없다.
    #[test]
    fn a_squeezed_street_opens_for_the_track() {
        let r = Road { x: 90000., z: 90000., u: 90030., v: 90000., width: 5.62, ..Road::default() };
        assert!(!plain(&r) && plain(&Road { squeezed: true, ..r.clone() }));
    }

    /// 송탄역 북쪽에서 측선이 15도로 건너는 길. 옆 선로에서 떼어 놓는 표가 건너는 그 측선을 나란한 선로로 보고 길을
    /// 7.7 m 꺾고 14 m에서 10.6 m로 좁혔다.
    #[test]
    fn the_road_north_of_songtan_stays_where_the_map_has_it() {
        const WAY: [[f64; 2]; 7] = [[6703., 53991.], [6699., 54025.], [6699., 54032.], [6698., 54057.], [6698., 54082.], [6697., 54107.], [6697., 54144.]];
        let table: Vec<[f64; 10]> = serde_json::from_str(include_str!("../data/yard-roads.json")).unwrap();
        for w in WAY.windows(2) {
            let ends = [w[0][0], w[0][1], w[1][0], w[1][1]];
            assert!(table.iter().all(|r| r[..4] != ends), "{ends:?}");
        }
    }
}
