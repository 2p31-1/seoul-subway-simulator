//! 간선열차가 노선의 끝 역에서 달리고 서는 선로: 지평, 춘천, 부발, 판교.
//!
//! 지평에서는 두 본선이 승강장 2번과 3번 앞을 지난다(OSM 403234819, 341203837). 전철이 되돌아가는
//! 4번과는 다른 선로다. 좌측통행이라 서원주 쪽으로 가는 열차가 2번에 선다.
//!
//! 춘천에서 ITX-청춘이 3번에 선 것은 사진 19372, 전철이 없는 4번에 선 것은 사진 26761에 있다. 4번은 이
//! 모형에서 전철이 닿는 선로라, 닿는 열차는 하행 본선과 이어진 그 섬의 다른 면 5번(OSM 478408638)에,
//! 떠나는 열차는 상행 본선인 3번(942194598, 203125338)에 둔다. 어느 열차가 어디에 서는지는 추정.
//!
//! 부발에서 중부내륙선 열차는 본선 바깥의 1번과 4번에 서고(OSM 1017529394, 1017529395), 505 m 너머에서
//! 경강선을 떠난다. 그 너머의 선로는 모형에 없다. 판교에서는 전철과 같은 승강장에 서고(사진 36305,
//! 45225) 역 너머의 인상선(OSM 892900371, 892900372)을 드나든다.
use super::stations::neighbour::beside_road;
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};

/// 정차 위치 너머로 열차가 보이는 거리. 노선의 축은 끝에서 500 m까지 이어진다.
pub const PAST: f64 = 480.;
/// 부발에서 경강선을 떠나는 분기기(OSM 584251565).
const BUBAL: f64 = 505.;

/// 옆 선로 하나: neighbour.rs의 표에서 몇째 줄인지, 본선에서 옮겨 가는 구간, 표의 끝부터 쓰는 OSM의 점.
struct Road {
    row: usize,
    join: [f64; 2],
    beyond: &'static [[f64; 2]],
}
struct End {
    code: &'static str,
    /// 멀어지는 열차와 돌아오는 열차의 선로.
    roads: [Road; 2],
}
const ENDS: [End; 2] = [
    End {
        code: "K138",
        roads: [
            Road {
                row: 0,
                join: [-520., -470.],
                beyond: &[
                    [57340.3, 9729.3], [57625.9, 9950.6], [57763.8, 10057.5], [57854.6, 10125.4], [57884.1, 10149.5], [57959.0, 10209.8],
                    [58084.7, 10307.7],
                ],
            },
            Road {
                row: 1,
                join: [-365., -345.],
                beyond: &[
                    [57386.9, 9771.1], [57422.3, 9799.1], [57761.8, 10060.6], [57851.5, 10128.9], [57882.4, 10153.7], [57904.0, 10171.3],
                    [58081.3, 10312.7],
                ],
            },
        ],
    },
    End {
        code: "P140",
        roads: [
            Road {
                row: 0,
                join: [-292., -272.],
                beyond: &[
                    [65319.2, -35444.0], [65348.2, -35502.8], [65375.9, -35552.3], [65447.3, -35674.5], [65467.7, -35727.2], [65501.1, -35801.8],
                    [65543.3, -35874.6], [65582.7, -35938.8],
                ],
            },
            Road {
                row: 1,
                join: [-334., -314.],
                beyond: &[
                    [65298.0, -35351.6], [65380.4, -35523.0], [65447.3, -35674.5], [65467.7, -35727.2], [65501.1, -35801.8], [65543.3, -35874.6],
                    [65582.7, -35938.8],
                ],
            },
        ],
    },
];
/// 표의 끝에서 OSM의 점으로 옮겨 가는 길이.
const EASE: f64 = 60.;

/// 이 노선에서 그 역의 정차 위치. 거리는 `Roads`처럼 용문·춘천·여주 쪽으로 커진다.
fn stop(c: &Course, code: &str) -> Option<f64> {
    Some(c.stations.iter().find(|s| s.stop.code == code).filter(|_| c.line.shared)?.d * c.dir)
}
/// 지평이나 춘천을 지나 열차가 보이는 곳.
pub fn east(c: &Course) -> Option<f64> {
    let code = if c.line.code == "Kc" { "K138" } else { "P140" };
    stop(c, code).map(|d| d + PAST)
}
/// 경강선에서 간선열차가 있는 구간.
pub fn gyeonggang(c: &Course) -> Option<[f64; 2]> {
    Some([stop(c, "K409")? - PAST, stop(c, "K418")? + BUBAL])
}
/// 열차의 앞이나 뒤가 이 거리에서 끝 역의 둘레에 있는가. 거기서는 멀리 떠나는 것까지 보인다.
pub fn around(c: &Course, d: f64) -> bool {
    matches!(&*c.nearest(d).stop.code, "K138" | "P140" | "K409" | "K418") && c.line.shared && js::abs(d - c.nearest(d).d) < BUBAL
}
/// 간선열차가 모두 서거나 지나는 제 선로를 가진 역인가. 부발의 대피선은 way.rs가 그린다.
pub fn own_road(code: &str) -> bool {
    matches!(code, "K138" | "P140" | "K418")
}
/// `d`에서 그 선로가 노선의 축에서 오른쪽으로 떨어진 거리. `down`은 서울에서 멀어지는 열차이고 `main`은
/// 본선의 자리다. 그 역의 둘레가 아니면 `None`.
pub fn axis(c: &Course, d: f64, down: bool, main: f64) -> Option<f64> {
    let s = c.nearest(d);
    let end = ENDS.iter().find(|e| e.code == s.stop.code).filter(|_| c.line.shared)?;
    let road = &end.roads[usize::from(!down)];
    let t = (d - s.d) * c.dir;
    if t <= road.join[0] {
        return None;
    }
    let (own, last) = beside_road(c, s, road.row, d)?;
    if t < road.join[1] {
        return Some(mix(main, own, smoothstep(road.join[0], road.join[1], t)));
    }
    if t <= last {
        return Some(own);
    }
    let edge = s.d + last * c.dir;
    let off = beside_road(c, s, road.row, edge)?.0 - across(c, edge, road.beyond)?;
    Some(across(c, d, road.beyond)? + off * (1. - smoothstep(last, last + EASE, t)))
}
/// 승강장이 어느 쪽인지, 열차의 오른쪽이면 1.
pub fn platform_side(c: &Course, at: f64, down: bool) -> Option<f64> {
    let s = c.nearest(at);
    if !c.line.shared || js::abs(s.d - at) > 1. {
        return None;
    }
    match &*s.stop.code {
        "K138" => Some(-1.),
        "P140" => Some(if down { 1. } else { -1. }),
        "K418" => Some(1.),
        // 전철과 같은 승강장이고, 두 방향의 문이 같은 쪽에 있다.
        "K409" => Some(js::sign(c.door_side(&s.track))),
        _ => None,
    }
}
/// `d`에서 노선에 직각인 선이 `road`와 만나는 자리.
fn across(c: &Course, d: f64, road: &[[f64; 2]]) -> Option<f64> {
    let p = c.frame(d);
    let local = |q: &[f64; 2]| {
        let (x, z) = (q[0] - p.x, q[1] - p.z);
        [x * p.dx + z * p.dz, z * p.dx - x * p.dz]
    };
    let hit = |w: &[[f64; 2]]| {
        let ([u, a], [v, b]) = (local(&w[0]), local(&w[1]));
        ((u <= 0.) != (v <= 0.)).then(|| a + (b - a) * u / (u - v))
    };
    let near = road.windows(2).filter_map(hit).min_by(|a, b| js::abs(*a).total_cmp(&js::abs(*b)))?;
    Some(near * c.layout_sign(d))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::intercity::{ABREAST, IntercityTraffic, Roads, TrainId};
    use crate::scene::way::gap_at;
    use crate::seoul::intercity_schedule::tests::{plan, state};
    use crate::seoul::intercity_schedule::{intercity_clock, standing};
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::collections::BTreeSet;

    fn courses() -> Vec<(&'static str, f64, Course)> {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut out = vec![];
        for key in ["Kc", "Kf", "KfG", "Kh"] {
            let stops = seoul_network(&db).iter().find(|l| l.code == key).unwrap().stops.len();
            for dir in [1., -1.] {
                let from = if dir > 0. { 0 } else { stops - 1 };
                let (plan, tracks) = departure(&db, key, from, dir, None, None);
                out.push((key, dir, Course::new(&plan.line, dir, &tracks)));
            }
        }
        out
    }

    /// 두 방향의 선로가 어디에서도 끊기거나 튀지 않고, 전철과 다른 선로인 데서는 전철과 떨어져 있다.
    #[test]
    fn the_roads_run_on_through_the_last_stations() {
        let mut seen = 0;
        for (key, dir, c) in courses() {
            let roads = Roads::new(&c);
            let paths = IntercityTraffic::new(&c).unwrap().paths().to_vec();
            for code in ["K138", "P140", "K409", "K418"] {
                let Some(s) = c.stations.iter().find(|s| s.stop.code == code) else { continue };
                for down in [true, false] {
                    let there = |p: &&crate::scene::intercity::Path| (p.forward * dir > 0.) == down && p.calls.iter().any(|q| (q.at - s.d).abs() < 1.);
                    let path = paths.iter().find(there).unwrap_or_else(|| panic!("{key} {dir} {code} down {down}: no train"));
                    let mut last: Option<f64> = None;
                    let (from, to) = if code == "K409" { (-PAST + 2., 500.) } else { (-600., PAST - 2.) };
                    for t in js::through(from, to, 2.) {
                        let d = s.d + t * dir;
                        let x = roads.axis(&c, path, d).unwrap_or_else(|| panic!("{key} {dir} {code} down {down} {t}: no road"));
                        if let Some(was) = last {
                            assert!((x - was).abs() < 0.75, "{key} {dir} {code} down {down} {t}: {was:.2} -> {x:.2}");
                        }
                        last = Some(x);
                        if t.abs() < 90. && own_road(code) {
                            let [own, other] = [x.abs(), (x - gap_at(&c, d)).abs()];
                            assert!(own > ABREAST && other > ABREAST, "{key} {dir} {code} down {down} {t}: {own:.2}, {other:.2}");
                        }
                    }
                    println!("{key} {dir} {code} down {down}: {:.2} m", roads.axis(&c, path, s.d).unwrap());
                    seen += 1;
                }
            }
        }
        assert_eq!(seen, 2 * 2 * 5);
    }
    /// 하루 동안 그 역에 서는 열차가 모두 와서 승강장 쪽 문을 열고, 온전한 편성으로 떠난다.
    #[test]
    fn every_train_of_a_day_calls_at_the_last_stations() {
        for (key, dir, c) in courses() {
            let plan = plan(&c, None);
            for code in ["K138", "P140", "K409", "K418"] {
                let Some(s) = c.stations.iter().find(|s| s.stop.code == code) else { continue };
                // 노선 안쪽으로 떨어져서 본다. 판교에서는 전철의 자리에 서기 때문이다.
                let at = s.d + if code == "K409" { 330. } else { -330. } * dir;
                let mut traffic = IntercityTraffic::new(&c).unwrap();
                let (mut due, mut opened) = (BTreeSet::new(), BTreeSet::new());
                for t in js::upto(0., 86400., 5.) {
                    let sim = state(&c, &plan, t, at);
                    let clock = intercity_clock(&sim);
                    traffic.update(&sim, &[], None);
                    for (i, p) in traffic.paths().iter().enumerate() {
                        let here = p.calls.iter().any(|q| !q.pass && (q.at - s.d).abs() < 1. && (q.time - clock.time).abs() < 8.);
                        if here && standing(&p.calls, p.days, clock).is_some() {
                            due.insert(i);
                        }
                    }
                    for train in traffic.trains() {
                        let TrainId::Road(i) = train.id else { continue };
                        assert_eq!(train.cars.len(), train.kind.lengths().len());
                        let p = c.place(s.d, 0., 0.);
                        // 선로를 따라 잰다. 춘천의 5번 선로는 상행의 자리에서 옆으로 32.7 m 떨어져 있다.
                        let near = train.cars.iter().any(|car| {
                            let (x, z) = (car.position[0] - p.x, car.position[2] - p.z);
                            js::abs(x * p.dx + z * p.dz) < 30. && js::abs(z * p.dx - x * p.dz) < 45.
                        });
                        if near && train.doors != [0.; 2] {
                            assert!(train.doors[0] == 0. || train.doors[1] == 0.);
                            opened.insert(i);
                        }
                    }
                }
                println!("{key} {dir} {code}: 서는 열차 {}편, 문을 연 열차 {}편", due.len(), opened.len());
                assert!(due.len() >= 4 && due.is_subset(&opened), "{key} {dir} {code}: {due:?} {opened:?}");
            }
        }
    }
}
