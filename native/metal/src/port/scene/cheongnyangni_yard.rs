//! 청량리의 일반열차와 KTX-이음이 본선과 7·8번 승강장 사이를 다니는 길.
//!
//! 회기 쪽 분기기부터 승강장을 지나 왕십리 쪽 측선까지, OSM의 선로를 땅 위의 점으로 둔다.
//! 내려가는 열차는 8번에서 떠나 상행 본선을 잠깐 탄 뒤 건넘선(405047368)으로 하행 본선에
//! 들고, 올라오는 열차는 상행 본선에서 7번으로 든다. 어느 열차가 7번이고 어느 열차가 8번인지는
//! 자료를 찾지 못해 이렇게 정했다. 두 선로 모두 양쪽 본선과 이어져 있다.
//!
//! 강릉선의 KTX-이음과 서울역을 오가는 KTX-이음은 본선 옆의 3번과 6번에 선다.
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};

/// OSM 829963343 … 634734086, 1025050678, 1025050694, 405047375, 405403202, 405047368, 405403205.
const EIGHT: &[[f64; 2]] = &[
    [5921.72, -1146.64], [5946.50, -1188.06], [5959.34, -1208.43], [5972.75, -1229.70], [5980.73, -1244.53], [5997.06, -1266.85],
    [6014.74, -1286.56], [6039.51, -1312.27], [6052.49, -1327.63], [6067.98, -1349.26], [6107.24, -1402.97], [6160.43, -1481.73],
    [6163.58, -1486.99], [6242.37, -1618.72], [6310.58, -1732.72], [6322.01, -1753.19], [6324.29, -1757.62], [6332.14, -1772.78],
    [6340.39, -1791.99], [6347.69, -1809.31], [6357.69, -1834.18], [6366.37, -1855.61], [6369.87, -1864.25], [6374.88, -1876.25],
    [6382.64, -1894.11], [6387.82, -1906.23], [6397.61, -1925.07], [6407.34, -1943.80], [6409.57, -1947.83], [6428.28, -1977.45],
    [6439.67, -1995.80], [6444.60, -2005.18], [6455.21, -2025.32], [6457.77, -2030.13], [6468.06, -2049.50], [6476.86, -2063.30],
    [6486.37, -2078.72], [6500.12, -2100.66], [6508.31, -2114.56], [6521.6, -2136.], [6549.1, -2179.2],
];
/// OSM 829963343 … 405403192, 1225872571, 1225872570, 405047375, 405403202, 405403201, 405047363.
const SEVEN: &[[f64; 2]] = &[
    [5921.72, -1146.64], [5946.50, -1188.06], [5959.34, -1208.43], [5972.75, -1229.70], [5980.73, -1244.53], [6002.04, -1277.13],
    [6015.55, -1295.86], [6028.06, -1311.80], [6046.79, -1337.29], [6096.59, -1404.29], [6118.39, -1437.79], [6151.92, -1492.15],
    [6153.25, -1494.38], [6282.85, -1709.96], [6312.87, -1760.82], [6333.97, -1795.43], [6343.52, -1811.08], [6356.43, -1834.71],
    [6366.04, -1855.82], [6369.87, -1864.25], [6374.88, -1876.25], [6382.64, -1894.11], [6387.82, -1906.23], [6397.61, -1925.07],
    [6407.34, -1943.80], [6409.57, -1947.83], [6428.28, -1977.45], [6439.67, -1995.80], [6445.41, -2004.96], [6460.23, -2028.54],
    [6471.69, -2047.33], [6480.68, -2061.04], [6490.22, -2075.80], [6504.59, -2097.70], [6514.2, -2113.2], [6526.5, -2132.8], [6552.9, -2176.7],
];
/// 정차 위치에서 회기 쪽으로 잰, 그린 본선으로 옮겨 가는 구간. 경춘선 하행은 575 m쯤에서야
/// 경의중앙선 하행에 붙으므로 그 뒤에 둔다.
const JOIN: [f64; 2] = [590., 640.];
/// 왕십리 쪽으로는 여기까지만 있다.
const WEST: f64 = -540.;

/// 3번과 6번. 본선 승강장 4번과 5번이 있는 섬의 반대쪽 면으로, 본선에서 갈라졌다가 다시 만난다.
/// 강릉선 열차가 내려갈 때 3번, 올라올 때 6번에 선다(철도경제 2021-08-13의 승강장 안내와 역을 설명한 다른 글,
/// OSM의 고속 운행 계통도 3번). 7·8번에서 떠난다고 적은 2026년 8월의 안내 글이 하나 있어 어긋난다.
/// OSM 405430422, 1010188327, 1025050688, 405047378.
const THREE: &[[f64; 2]] = &[
    [5923.77, -1168.43], [5938.65, -1194.33], [5958.09, -1232.31], [5969.00, -1254.49], [5979.52, -1278.46], [5990.73, -1298.27],
    [6078.65, -1443.10], [6119.15, -1512.22], [6120.56, -1514.56], [6146.10, -1556.77], [6193.30, -1635.09], [6280.25, -1777.26],
    [6284.97, -1784.28], [6305.14, -1810.39], [6333.67, -1847.05], [6345.28, -1862.60], [6348.37, -1866.51], [6361.44, -1883.64],
    [6374.40, -1900.53], [6377.89, -1905.08], [6392.29, -1927.86], [6402.16, -1943.48], [6406.39, -1950.27], [6424.52, -1979.36],
    [6435.68, -1997.98], [6441.46, -2007.25], [6456.40, -2031.21], [6468.06, -2049.50], [6468.76, -2050.58], [6476.86, -2063.30],
    [6486.37, -2078.72], [6500.12, -2100.66], [6508.31, -2114.56], [6509.35, -2116.25], [6521.55, -2136.01], [6549.07, -2179.20],
    [6576.30, -2220.12],
];
/// OSM 405403187, 1025050691, 1568955441.
const SIX: &[[f64; 2]] = &[
    [5971.76, -1237.03], [5982.22, -1254.29], [6034.56, -1340.07], [6058.71, -1374.97], [6084.09, -1409.27], [6118.59, -1457.68],
    [6142.30, -1493.54], [6145.36, -1498.65], [6305.85, -1765.58], [6325.93, -1800.36], [6333.74, -1815.41], [6345.93, -1839.32],
    [6357.07, -1861.14], [6360.32, -1867.52], [6367.73, -1879.66], [6378.50, -1897.31], [6385.17, -1908.22], [6396.11, -1925.79],
    [6407.34, -1943.80], [6409.57, -1947.83], [6428.28, -1977.45], [6439.67, -1995.80], [6445.41, -2004.96], [6460.23, -2028.54],
    [6471.69, -2047.33], [6472.42, -2048.44], [6480.68, -2061.04], [6490.22, -2075.80], [6504.59, -2097.70], [6514.20, -2113.25],
    [6526.47, -2132.76], [6552.85, -2176.67], [6566.20, -2197.17], [6579.96, -2217.55],
];
/// 두 길이 본선을 떠나고 돌아오는 구간. 정차 위치에서 회기 쪽으로 잰 거리다.
const LOOPS: [[[f64; 2]; 2]; 2] = [[[-535., -505.], [300., 325.]], [[-330., -300.], [255., 283.]]];

/// 이 노선에서 그 길이 있는 구간. 거리는 `Roads`처럼 용문 쪽으로 커진다.
#[derive(Clone, Copy, Debug)]
pub struct Yard {
    /// 정차 위치.
    pub stop: f64,
    pub west: f64,
}
impl Yard {
    pub fn new(c: &Course) -> Option<Self> {
        if !c.line.shared || !matches!(&*c.line.code, "Kc" | "Kf") {
            return None;
        }
        let stop = c.stations.iter().find(|s| s.stop.code == "K117")?.d * c.dir;
        Some(Self { stop, west: stop + WEST })
    }
    /// 정차 위치에 서는 열차인가.
    pub fn at_stop(&self, c: &Course, at: f64) -> bool {
        js::abs(at * c.dir - self.stop) < 1.
    }
    /// `d`에서 그 선로가 노선의 축에서 오른쪽으로 떨어진 거리. `down`은 용문 쪽으로 가는 열차이고,
    /// `main`은 본선의 자리다.
    pub fn axis(&self, c: &Course, d: f64, down: bool, main: f64) -> Option<f64> {
        let t = d * c.dir - self.stop;
        if t >= JOIN[1] {
            return Some(main);
        }
        if t < WEST {
            return None;
        }
        let own = across(c, d, if down { EIGHT } else { SEVEN })?;
        Some(mix(own, main, smoothstep(JOIN[0], JOIN[1], t)))
    }
    /// 3번이나 6번으로 지나는 열차의 자리. 그 길의 앞뒤에서는 본선이다. 경춘선의 축은 2번 승강장 선로라
    /// 본선에 붙은 뒤에야 옮겨 간다.
    pub fn beside(&self, c: &Course, d: f64, down: bool, main: f64) -> Option<f64> {
        let t = d * c.dir - self.stop;
        let [west, east] = LOOPS[usize::from(!down)];
        let east = if &*c.line.code == "Kc" { east } else { JOIN };
        if t <= west[0] || t >= east[1] {
            return Some(main);
        }
        let own = across(c, d, if down { THREE } else { SIX })?;
        Some(mix(main, own, smoothstep(west[0], west[1], t) * (1. - smoothstep(east[0], east[1], t))))
    }
    /// 3번이나 6번이 왕십리 쪽에서 본선을 떠나는 곳.
    pub fn beside_from(&self, down: bool) -> f64 {
        self.stop + LOOPS[usize::from(!down)][0][0]
    }
}
/// `d`에서 노선에 직각인 선이 `road`와 만나는 자리.
fn across(c: &Course, d: f64, road: &[[f64; 2]]) -> Option<f64> {
    let p = c.frame(d);
    // 앞뒤로 잰 거리와 옆으로 잰 거리.
    let local = |q: &[f64; 2]| {
        let (x, z) = (q[0] - p.x, q[1] - p.z);
        [x * p.dx + z * p.dz, z * p.dx - x * p.dz]
    };
    let hit = |w: &[[f64; 2]]| {
        let ([u, a], [v, b]) = (local(&w[0]), local(&w[1]));
        ((u <= 0.) != (v <= 0.)).then(|| a + (b - a) * u / (u - v))
    };
    let near = road.windows(2).filter_map(hit).min_by(|a, b| js::abs(*a).total_cmp(&js::abs(*b)))?;
    (js::abs(near) < 90.).then_some(near * c.layout_sign(d))
}
/// `d`에서 두 길이 노선의 축에서 오른쪽으로 떨어진 거리. 본선으로 옮겨 가기 전까지만 있다.
pub fn roads(c: &Course, d: f64) -> Vec<f64> {
    let Some(yard) = Yard::new(c) else { return vec![] };
    let t = d * c.dir - yard.stop;
    if !(WEST..JOIN[0]).contains(&t) {
        return vec![];
    }
    [SEVEN, EIGHT].into_iter().filter_map(|road| across(c, d, road)).collect()
}
/// `d`에서 두 길의 한가운데가 노선의 축에서 오른쪽으로 떨어진 거리.
pub fn between(c: &Course, d: f64) -> Option<f64> {
    Some((across(c, d, SEVEN)? + across(c, d, EIGHT)?) / 2.)
}
/// 두 길 사이의 승강장 위인가. 전차선 기둥이 서지 않도록 조금 넓게 본다.
/// 두 끝은 OSM 623814221의 것이다.
pub fn on_mainline_island(x: f64, z: f64) -> bool {
    const ENDS: [[f64; 2]; 2] = [[6149.9, -1480.], [6286.85, -1706.8]];
    /// 두 선로 사이는 12.4 m쯤이다. 그 바깥에서는 두 거리의 합이 이보다 빨리 커진다.
    const BETWEEN: f64 = 12.9;
    let [[a, b], [u, v]] = ENDS;
    let (dx, dz) = (u - a, v - b);
    let length = js::hypot(&[dx, dz]);
    let t = ((x - a) * dx + (z - b) * dz) / length;
    if !(-1. ..=length + 1.).contains(&t) || js::hypot(&[x - a - dx * t / length, z - b - dz * t / length]) > 12. {
        return false;
    }
    let to = |road: &[[f64; 2]]| {
        let far = |w: &[[f64; 2]]| {
            let ([a, b], [u, v]) = (w[0], w[1]);
            let (dx, dz) = (u - a, v - b);
            let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
            js::hypot(&[x - a - dx * t, z - b - dz * t])
        };
        road.windows(2).map(far).fold(f64::INFINITY, js::min)
    };
    to(SEVEN) + to(EIGHT) < BETWEEN
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::way::gap_at;
    use crate::seoul::network::{Database, departure};

    /// 기둥은 7번과 8번의 바깥쪽 어깨에만 선다.
    #[test]
    fn masts_keep_off_the_island() {
        // 섬은 7번의 오른쪽, 8번의 왼쪽이다.
        for (road, inner) in [(SEVEN, 1.), (EIGHT, -1.)] {
            let i = road.windows(2).position(|w| w[0][1] > -1600. && w[1][1] <= -1600.).unwrap();
            let ([a, b], [u, v]) = (road[i], road[i + 1]);
            let length = js::hypot(&[u - a, v - b]);
            let (dx, dz) = ((u - a) / length, (v - b) / length);
            let t = (-1600. - b) / dz;
            // 용문 쪽을 보고 오른쪽이 +다.
            let at = |q: f64| on_mainline_island(a + dx * t - dz * q, -1600. + dx * q);
            assert!(at(2. * inner) && at(2.32 * inner) && at(6. * inner));
            assert!(!at(-2. * inner) && !at(-2.32 * inner));
        }
    }
    /// 3번과 6번은 승강장 옆에서 본선과 12 m쯤 떨어지고, 두 끝에서 끊기거나 튀지 않고 본선에 붙는다.
    #[test]
    fn the_roads_beside_the_mains_leave_them_and_come_back() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for key in ["Kc", "Kf"] {
            for dir in [1., -1.] {
                let from = if dir > 0. { 0 } else { crate::seoul::network::seoul_network(&db).iter().find(|l| l.code == key).unwrap().stops.len() - 1 };
                let (plan, tracks) = departure(&db, key, from, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let yard = Yard::new(&c).unwrap();
                for down in [true, false] {
                    let forward = if down { dir } else { -dir };
                    let main = |d: f64| if forward > 0. { 0. } else { gap_at(&c, d) };
                    let mut last: Option<f64> = None;
                    let first = if key == "Kc" { -560. } else { -150. };
                    for t in js::through(first, 670., 2.) {
                        let d = (yard.stop + t) * c.dir;
                        if d < 0. || d > c.length {
                            continue;
                        }
                        let x = yard.beside(&c, d, down, main(d)).unwrap_or_else(|| panic!("{key} {dir} {t}"));
                        if let Some(was) = last {
                            assert!((x - was).abs() < 0.75, "{key} {dir} down {down} {t}: {was:.2} -> {x:.2}");
                        }
                        last = Some(x);
                    }
                    if key == "Kc" {
                        let d = yard.stop * c.dir;
                        let off = (yard.beside(&c, d, down, main(d)).unwrap() - main(d)).abs();
                        assert!((11. ..13.).contains(&off), "{dir} down {down}: {off:.2} m");
                    }
                }
            }
        }
    }
    /// 두 노선의 양방향에서 길이 끊기거나 튀지 않고 본선에 이어진다.
    #[test]
    fn both_roads_run_from_the_platform_onto_the_mains() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for key in ["Kc", "Kf"] {
            for dir in [1., -1.] {
                let from = if dir > 0. { 0 } else { crate::seoul::network::seoul_network(&db).iter().find(|l| l.code == key).unwrap().stops.len() - 1 };
                let (plan, tracks) = departure(&db, key, from, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let yard = Yard::new(&c).unwrap();
                for down in [true, false] {
                    let forward = if down { dir } else { -dir };
                    let main = |d: f64| if forward > 0. { 0. } else { gap_at(&c, d) };
                    let mut last: Option<f64> = None;
                    // 경춘선은 이 역에서 시작하므로 그 뒤쪽은 노선이 없다.
                    for t in js::through(-150., 670., 2.) {
                        let d = (yard.stop + t) * c.dir;
                        if d < 0. || d > c.length {
                            continue;
                        }
                        let x = yard.axis(&c, d, down, main(d)).unwrap_or_else(|| panic!("{key} {dir} {t}"));
                        if let Some(was) = last {
                            assert!((x - was).abs() < 0.75, "{key} {dir} down {down} {t}: {was:.2} -> {x:.2}");
                        }
                        last = Some(x);
                    }
                    let d = (yard.stop + JOIN[0]) * c.dir;
                    let off = yard.axis(&c, d, down, main(d)).unwrap() - main(d);
                    println!("{key} {dir} down {down}: 본선과 {off:.2} m");
                    assert!(off.abs() < 0.8, "{key} {dir} down {down}: {off:.2} m");
                }
            }
        }
    }
}
