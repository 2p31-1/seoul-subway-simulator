//! 중앙버스차로의 정류장 섬. 버스가 문을 여는 오른쪽, 버스차로와 일반 차로 사이에 놓인다.
//!
//! 모양은 위키미디어 공용의 사진을 보았다: "KT Yongsan Bus stop.JPG"(붉은 벽돌 블록, 밝은 연석, 연석을 따라가는
//! 노란 띠, 검회색 지붕, 일반 차로 쪽의 가로대 네 줄 난간), "Gangnam Station Bus Stop.jpg", "Dobongsan Station
//! Bus stop.JPG"(노란 띠를 두른 봉). 길이와 간격은 사진을 보고 어림했다. 실제 길은 정류장 앞에서 넓어지지만 지도의
//! 폭은 차로 수로 셈한 값이라, 버스차로 옆의 한 차로를 섬에 내준다. 그래서 네 차로보다 좁은 길에는 놓지 않는다.
use super::bus_routes::{BusStop, nearby_bus_stops};
use super::bus_shelter::{Berth, Post, shelter};
use super::geometry::Batch;
use super::road_network::{Cell, Road, RoadId, RoadNetwork};
use super::street_finish::SIDEWALK;
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, WEB_LOOK};

/// 정류장 자리에서 섬의 끝까지.
const REACH: f64 = 27.;
/// 지붕을 세우는 범위와 간격.
const ROOFS: f64 = 14.;
const PITCH: f64 = 8.2;
/// 섬에 내준 차로에 차를 두지 않는 거리. 차가 섬을 뚫고 달리지 않게 한다.
const CLEAR: f64 = 170.;
const BRICK: u32 = 0xb07a68;
const KERB: u32 = 0xc9c6bd;
const GUIDE: u32 = 0xd9ad3c;
const RAIL: u32 = 0x4b5051;

/// 중앙 정류장 하나와, 그것이 놓인 길의 이름과 길을 따라 잰 자리(m).
#[derive(Clone, Debug)]
pub struct Halt {
    pub stop: &'static BusStop,
    pub salt: f64,
    pub chain: f64,
}
fn takes(r: &Road) -> bool {
    r.bus_lane == 2. && r.forward >= 4. && r.back == 0. && !r.bridge && !r.freeway && r.chained
}
/// 섬이 놓이는 차로의 한가운데와 차로의 폭. 오른쪽이 +이다.
fn slot(r: &Road) -> [f64; 2] {
    let pitch = (r.width - 0.62) / r.forward;
    [(r.width - 0.62) / 2. - (r.forward - 1.5) * pitch, pitch]
}
/// 정류장이 놓인 길. 섬의 자리에 가장 가까운, 중앙버스차로가 있는 길이다.
fn home(stop: &'static BusStop, roads: &RoadNetwork) -> Option<Halt> {
    let tiles = |v: f64| ((v - 50.) / 250.).floor() as i32..=((v + 50.) / 250.).floor() as i32;
    let near = tiles(stop.x).flat_map(|i| tiles(stop.z).map(move |j| (i, j))).flat_map(|c| roads.corrected(c));
    let fits = near.filter_map(|id: RoadId| {
        let r = &roads[id];
        let length = r.length();
        if !takes(r) || length < 1. {
            return None;
        }
        let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
        let t = (stop.x - r.x) * dx + (stop.z - r.z) * dz;
        let q = (stop.z - r.z) * dx - (stop.x - r.x) * dz;
        let error = js::abs(q - slot(r)[0]);
        ((-1. ..=length + 1.).contains(&t) && error < 7.).then(|| (error, Halt { stop, salt: r.salt, chain: r.chain * 0.1 + t }))
    });
    fits.min_by(|a, b| a.0.total_cmp(&b.0)).map(|f| f.1)
}
/// 이 칸의 길에 닿는 정류장들. 한 섬에 번호가 둘 붙은 곳은 하나로 센다.
pub fn halts(roads: &RoadNetwork, cell: Cell) -> Vec<Halt> {
    if WEB_LOOK {
        return vec![];
    }
    let middle = |i: i32| (f64::from(i) + 0.5) * 250.;
    let stops = nearby_bus_stops(middle(cell.0), middle(cell.1), 180. + CLEAR);
    let mut found: Vec<Halt> = vec![];
    for halt in stops.into_iter().filter(|s| s.kind == "중앙차로").filter_map(|s| home(s, roads)) {
        if !found.iter().any(|o| o.salt == halt.salt && js::abs(o.chain - halt.chain) < 2. * REACH + 4.) {
            found.push(halt);
        }
    }
    found
}
/// 이 토막에서 섬에 내준 차로. 연석 쪽에서 센다.
pub fn given_lane(halts: &[Halt], r: &Road) -> Option<f64> {
    let middle = r.chain * 0.1 + r.length() / 2.;
    (takes(r) && halts.iter().any(|h| h.salt == r.salt && js::abs(h.chain - middle) < CLEAR)).then_some(r.forward - 2.)
}
/// 토막을 따라 `lo`에서 `hi`까지 놓는 띠: 옆자리, 높이, 폭, 두께, 색, 양 끝.
pub type Strip<'a> = &'a dyn Fn(Mat, f64, f64, f64, f64, u32, f64, f64);
/// 이 토막에 걸치는 섬들. `free`는 옆자리에서 교차로와 횡단보도를 뺀 구간을 준다.
pub fn place(b: &Batch, halts: &[Halt], r: &Road, id: RoadId, at: &dyn Fn(f64, f64, f64) -> Vector3, strip: Strip, free: &dyn Fn(f64) -> Vec<[f64; 2]>, post: Post, yaw: f64) {
    if !takes(r) {
        return;
    }
    let length = r.length();
    let [q, pitch] = slot(r);
    let half = js::min(1.6, (pitch - 0.2) / 2.);
    for halt in halts.iter().filter(|h| h.salt == r.salt) {
        let t = halt.chain - r.chain * 0.1;
        for [lo, hi] in free(q) {
            // 이웃 토막으로 이어지는 끝은 그대로, 끊긴 끝은 조금 물린다.
            let [ends_lo, ends_hi] = [lo > 0.01, hi < length - 0.01];
            let lo = js::max(lo + if ends_lo { 0.5 } else { 0. }, t - REACH);
            let hi = js::min(hi - if ends_hi { 0.5 } else { 0. }, t + REACH);
            let (first, last) = (lo > 0.01, hi < length - 0.01);
            if hi - lo < if first && last { 6. } else { 0.3 } {
                continue;
            }
            strip(SIDEWALK, q, -0.19, half * 2. - 0.3, 0.65, BRICK, lo, hi);
            for side in [-1., 1.] {
                strip(Mat::CEMENT, q + side * (half - 0.08), -0.187, 0.16, 0.65, KERB, lo, hi);
            }
            if first {
                strip(Mat::CEMENT, q, -0.183, half * 2., 0.65, KERB, lo, lo + 0.16);
            }
            if last {
                strip(Mat::CEMENT, q, -0.183, half * 2., 0.65, KERB, hi - 0.16, hi);
            }
            strip(Mat::BASE, q - half + 0.5, 0.141, 0.3, 0.014, GUIDE, lo + if first { 0.4 } else { 0. }, hi - if last { 0.4 } else { 0. });
            let back = q + half - 0.12;
            let (a, z) = (lo + if first { 0.9 } else { 0. }, hi - if last { 0.9 } else { 0. });
            for y in [0.42, 0.62, 0.82, 1.08] {
                strip(Mat::PAINT, back, y, 0.05, 0.05, RAIL, a, z);
            }
            let stand = |t: f64, q: f64, w: f64, low: f64, high: f64, color: u32| {
                let p = at(t, q, (low + high) / 2.);
                b.block(Mat::PAINT, p.x, p.y, p.z, w, high - low, w, color, yaw);
            };
            for t in js::upto(a + 0.05, z, 2.) {
                stand(t, back, 0.08, 0.13, 1.14, RAIL);
            }
            // 섬의 머리와 꼬리에 선 봉.
            for t in [first.then_some(lo + 0.35), last.then_some(hi - 0.35)].into_iter().flatten() {
                for side in [-0.6, 0.6] {
                    let u = q + side * half;
                    stand(t, u, 0.1, 0.13, 0.95, 0x6f7473);
                    for y in [0.55, 0.78] {
                        stand(t, u, 0.112, y, y + 0.12, 0xf0b429);
                    }
                }
            }
            // `shelter`는 길가의 연석에서 바깥쪽으로 짓는다. 여기서는 버스 쪽 연석이 그 자리다.
            let [from, to] = [js::max(lo, t - ROOFS), js::min(hi, t + ROOFS)];
            let count = js::floor((to - from - 1.6) / PITCH);
            for i in js::range(0., count) {
                let t = (from + to) / 2. + (i - (count - 1.) / 2.) * PITCH;
                let berth = Berth { stop: halt.stop, road: id, width: 2. * (q - half), sign: 1., t, span: 6.64 };
                shelter(b, post, &berth, at, yaw);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::road_network::tests::MAP;
    use super::*;

    /// 넓은 길의 중앙 정류장은 제 길을 찾고, 섬은 버스차로와 일반 차로 사이에 든다.
    #[test]
    fn halts_stand_between_the_bus_lane_and_the_others() {
        if WEB_LOOK {
            return;
        }
        let roads = RoadNetwork::new(MAP.clone()).finish();
        let stops = nearby_bus_stops(0., 0., 1e6).into_iter().filter(|s| s.kind == "중앙차로");
        let found: Vec<Halt> = stops.filter_map(|s| home(s, &roads)).collect();
        println!("섬이 놓이는 중앙 정류장 {}", found.len());
        assert!(found.len() > 50, "{}", found.len());
        for h in &found {
            let cell = [h.stop.x, h.stop.z].map(|v| (v / 250.).floor() as i32);
            assert!(halts(&roads, (cell[0], cell[1])).iter().any(|o| o.salt == h.salt && js::abs(o.chain - h.chain) < 2. * REACH + 4.), "{}", h.stop.name);
        }
        for forward in [4., 5., 6.] {
            let r = Road { width: js::round(forward * 3.25 + 0.62), forward, bus_lane: 2., chained: true, u: 30., ..Road::default() };
            let [q, pitch] = slot(&r);
            // 왼쪽에 버스차로 하나가 남고 섬은 차로 안에 든다.
            assert!(js::abs(q - pitch / 2. - (pitch + 0.31 - r.width / 2.)) < 1e-9 && pitch > 3.);
            let halt = Halt { stop: found[0].stop, salt: r.salt, chain: 15. };
            assert_eq!(given_lane(&[halt], &r), Some(forward - 2.));
        }
    }
}
