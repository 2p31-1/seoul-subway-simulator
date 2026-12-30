//! 종점 너머의 차량기지로 드는 두 본선. 광교와 양촌의 승강장 너머에서 선형을 곧게 늘이지 않고 지도의 입출고선(OSM)을 따라가다가,
//! 두 선로의 점이 나란한 `end`에서 배경의 구내 선로(seoul-yards.bin)에 잇는다. 정차점과 승강장의 자리는 그대로다.
//! 두 역의 레일은 땅과 거의 같은 높이다(height.json). 지상역의 공통값(땅 위 6.5 m)이면 어귀가 둑 위에 선다.
use super::l1::{Pair, along_table};
use crate::course::{Course, Platform, Track};
use crate::js;
use crate::lines::{Line, mix, smoothstep};
use crate::scene::sidetrack_support::RAIL_TOP;

/// 노선 하나의 끝에 이어진 기지.
struct Yard {
    line: &'static str,
    code: &'static str,
    name: &'static str,
    /// 하행의 거리가 기지 쪽으로 늘면 1, 줄면 -1.
    out: f64,
    /// 정차점에서 본선이 배경의 구내 선로로 넘어가는 자리까지(m). 지도의 두 선로가 모두 여기서 토막이 나뉜다.
    end: f64,
    /// 하행의 곧은 연장선에서 지도의 하행 선로까지. 앞의 값은 역에서 하행의 방향으로 잰 거리다. 오른쪽이 +다.
    lead: &'static [Pair],
    /// 승강장을 벗어난 두 선로의 간격과, 승강장의 간격에서 거기로 옮기는 두 끝.
    apart: f64,
    parting: [f64; 2],
    /// 넘겨주는 자리의 레일 높이. 표고에 노반 0.6 m를 얹은 추정이다.
    level: f64,
    /// 거기까지 내려가는 가장 큰 높이. 역이 높으면 다 내려가지 못하고, 나머지는 배경 선로가 내려간다.
    fall: f64,
}
/// 본선의 여유와 땅은 이만큼 앞에서 멈춘다. 넘겨받는 토막이 본선에 걸려 숨지 않게 한다.
const SHORT: f64 = 6.;
#[rustfmt::skip]
const YARDS: [Yard; 2] = [
    // 지도의 간격은 5.99~6.12 m, 땅의 표고는 78.0 m다. 사진(46511, 53828)에서 역의 선로와 기지의 선로가 한 높이에 있어 역의
    // 레일도 78.6 m에 둔다(height.json, 추정). 그래서 지금은 내려가지 않고 평평하게 넘어간다. `fall`은 역이 더 높을 때의 한도다.
    Yard {
        line: "Kg", code: "D19", name: "광교", out: 1., end: 180.4,
        lead: &[
            [78., 0.], [90., 0.2], [102., 0.82], [114., 1.42], [126., 2.], [138., 2.52],
            [150., 3.05], [162., 3.57], [180., 4.45], [200., 5.2], [220., 6.1],
        ],
        apart: 6.08, parting: [78., 142.], level: 78.6, fall: 2.7,
    },
    // 지도의 간격은 5.9~6.2 m, 넘기는 자리의 표고는 9.0 m다. 역의 레일은 사진(45544, 45547, 45550)에서 땅과 거의 같아 11.2 m에
    // 둔다(height.json, 추정). 그래서 1.6 m만 내려간다. `fall`은 평균 비탈 30‰의 한도다.
    Yard {
        line: "Km", code: "G100", name: "양촌", out: -1., end: 169.,
        lead: &[
            [-230., -4.88], [-212., -4.41], [-187., -3.7], [-169., -3.2], [-150., -2.87], [-130., -2.6],
            [-110., -2.33], [-90., -1.98], [-75., -1.62], [-60., -1.1], [-45., -0.42], [-30., 0.],
        ],
        apart: 6.12, parting: [30., 75.], level: 9.6, fall: 3.75,
    },
];
fn yard(line: &str) -> Option<&'static Yard> {
    YARDS.iter().find(|y| y.line == line)
}

/// 하행의 선형을 연장선에서 지도의 선로로 옮기는 거리.
pub fn aside(line: &Line, track: &Track, d: f64) -> f64 {
    let Some(y) = yard(&line.code) else { return 0. };
    let stop = track.stops.iter().find(|s| line.stops[s.i].code == y.code);
    stop.map_or(0., |s| along_table(y.lead, d - s.d))
}
/// 종점에서 기지 쪽으로 간 거리. 기지는 어느 방향에서나 노선의 끝 너머다.
fn past(c: &Course, d: f64) -> Option<(f64, &'static Yard)> {
    let y = yard(&c.line.code).filter(|_| c.line.shared)?;
    let st = c.stations.iter().find(|s| s.stop.code == y.code)?;
    Some(((d - st.d) * c.dir * y.out, y))
}
/// 반대 선로까지의 거리. `own`은 승강장의 간격이다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    past(c, d).map_or(own, |(out, y)| mix(own, y.apart, smoothstep(y.parting[0], y.parting[1], out)))
}
/// 승강장의 기지 쪽인가. 여기서는 두 선로가 한 높이로 내려간다.
pub fn beyond(c: &Course, d: f64) -> bool {
    past(c, d).is_some_and(|(out, _)| out > 0.)
}
/// 하행의 높이표에 넘겨주는 자리를 더한다.
pub fn fit_profile(key: &str, dir: f64, stops: &[(&str, f64)], profile: &mut Vec<[f64; 3]>) {
    let Some(y) = yard(key).filter(|_| dir > 0.) else { return };
    let Some(&(_, d)) = stops.iter().find(|s| s.0 == y.name) else { return };
    let Some(level) = profile.iter().find(|p| p[0] == d).map(|p| p[1]) else { return };
    let row = [d + y.out * y.end, y.level.max(level - y.fall).min(level), 0.];
    // 기지는 노선의 끝 너머이므로 표에서도 맨 끝이다.
    if y.out > 0. { profile.push(row) } else { profile.insert(0, row) }
}
/// 이 역이 기지가 이어진 종점이면 그 기지.
fn at(c: &Course, st: &Platform) -> Option<&'static Yard> {
    past(c, st.d).filter(|(out, _)| *out == 0.).map(|(_, y)| y)
}
/// 본선의 레일이 끝나는 거리와, 거기서 기지를 향한 부호.
pub fn end(c: &Course) -> Option<[f64; 2]> {
    let (st, y) = c.stations.iter().find_map(|s| Some((s, at(c, s)?)))?;
    let out = c.dir * y.out;
    Some([st.d + out * y.end, out])
}
/// 이 역의 너머로 본선의 여유와 땅을 맞추는 거리.
pub fn reach(c: &Course, st: &Platform) -> Option<f64> {
    at(c, st).map(|y| y.end - SHORT)
}
/// 두 본선이 넘어가는 자리와 레일의 높이.
pub fn handover(c: &Course) -> Option<[[f64; 3]; 2]> {
    let [d, _] = end(c)?;
    let gap = crate::scene::way::gap_at(c, d);
    Some([0., gap].map(|x| {
        let p = c.place(d, x * c.layout_sign(d), 0.);
        [p.x, p.y, p.z]
    }))
}
/// 본선을 이어받는 구내 선로의 노반 높이(`SideTrack::y`). 넘어가는 자리에서는 본선과 같고, 거기서 본선의 한도인 30‰로
/// 내려간다. 부르는 쪽이 땅보다 낮은 값을 버리므로 땅에 닿으면 끝난다. 나란하지만 이어지지 않은 옆 유치선은 땅에 둔다.
pub fn bed(c: &Course, x: f64, z: f64) -> Option<f64> {
    /// 두 토막이 이어지는 데서는 평평하다.
    const LEVEL: f64 = 8.;
    const GRADE: f64 = 0.03;
    /// 넘어가는 자리에서 살피는 거리와, 선로를 따라 뒤로, 옆으로 살피는 거리. 옆은 갈라지는 세 선로가 들고 19 m 옆의 유치선은
    /// 들지 않는다.
    const REACH: f64 = 70.;
    const BACK: f64 = 20.;
    const ASIDE: f64 = 9.;
    let [face, out] = end(c)?;
    let f = c.frame(face);
    let [p, q] = handover(c)?.map(|[a, y, b]| {
        let (u, v) = (x - a, z - b);
        let (along, across) = ((u * f.dx + v * f.dz) * out, v * f.dx - u * f.dz);
        (js::hypot(&[u, v]), along > -BACK && js::abs(across) < ASIDE, y)
    });
    let (far, inside, rail) = if p.0 < q.0 { p } else { q };
    (inside && far < REACH).then(|| rail - RAIL_TOP - GRADE * js::max(0., far - LEVEL))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::way::gap_at;
    use crate::seoul::network::Database;

    /// 광교와 양촌 너머의 두 본선은 지도의 선로를 따라가다 넘겨준다. 승강장 옆은 전처럼 평평하고 곧다.
    #[test]
    fn the_mains_beyond_the_terminals_follow_the_map() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let yards = crate::seoul::pack::yards();
        let near = |x: f64, z: f64| {
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
            let rows = cells.filter_map(|k| yards.get(&k)).flatten();
            let away = rows.map(|&[a, b, u, v]| {
                let (dx, dz) = (u - a, v - b);
                let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                js::hypot(&[a + t * dx - x, b + t * dz - z])
            });
            away.fold(f64::INFINITY, js::min)
        };
        for (y, c) in YARDS.iter().flat_map(|y| db.trunk(y.line).map(|c| (y, c))) {
            let st = c.stations.iter().find(|s| s.stop.code == y.code).unwrap();
            let [face, out] = end(&c).unwrap();
            assert!(((face - st.d) * out - y.end).abs() < 1e-6);
            let mut worst = [0f64; 2];
            for run in js::through(y.parting[1] - 5., y.end, 3.) {
                let d = st.d + out * run;
                for (k, x) in [0., gap_at(&c, d)].into_iter().enumerate() {
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    worst[k] = js::max(worst[k], near(p.x, p.z));
                }
            }
            println!("{} {} 지도에서 가장 먼 곳: 달리는 선로 {:.2} m, 반대 선로 {:.2} m", y.name, c.dir, worst[0], worst[1]);
            assert!(worst.iter().all(|x| *x < 0.4), "{} {} {worst:?}", y.name, c.dir);
            let level = c.frame(st.d).y;
            for run in [-st.half, 0., st.half] {
                assert!((c.frame(st.d + run).y - level).abs() < 0.001, "{} {} {run}", y.name, c.dir);
            }
            for run in js::through(-20., y.end, 2.) {
                let d = st.d + out * run;
                assert!(c.grade(d).abs() < 0.0385, "{} {} {run}: {}", y.name, c.dir, c.grade(d));
                assert!(c.beside(d).abs() < 0.01, "{} {} {run}: {}", y.name, c.dir, c.beside(d));
                assert!(c.curvature(d).abs() < 1. / 150., "{} {} {run}: {}", y.name, c.dir, c.curvature(d));
            }
        }
    }
    /// 선형을 옮기는 표는 승강장에 닿지 않는다. 역의 레일은 지상역의 공통값(땅 위 6.5 m)이 아니라, 사진에서 땅과 거의 같은
    /// 높이로 보여 땅 위 1.6 m(광교)와 1.2 m(양촌)다. 광교는 넘겨주는 자리까지 평평하고, 양촌은 1.6 m 내려간다.
    #[test]
    fn the_platforms_of_the_terminals_stay_where_they_were() {
        /// 역의 레일이 땅에서 선 높이와, 넘겨주는 자리까지 내려가는 높이.
        const LEVELS: [(&str, f64, f64); YARDS.len()] = [("광교", 1.6, 0.), ("양촌", 1.2, 1.6)];
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for (y, (name, above, down)) in YARDS.iter().zip(LEVELS) {
            assert_eq!(y.name, name);
            let [c, _] = db.trunk(y.line);
            let st = if y.out > 0. { c.stations.last() } else { c.stations.first() }.unwrap();
            assert_eq!(st.stop.code, y.code);
            assert!(st.half <= y.parting[0], "{} {}", y.name, st.half);
            let level = c.frame(st.d).y;
            assert!((level - st.track.ground.unwrap() - above).abs() < 0.01, "{} {level}", y.name);
            assert!((level - c.frame(end(&c).unwrap()[0]).y - down).abs() < 0.01, "{}", y.name);
            for run in js::through(-st.half, c.length, 1.) {
                assert_eq!(aside(&c.line, &c.track, st.d - y.out * run), 0., "{} {run}", y.name);
            }
        }
    }
    /// 이어받는 선로의 노반은 본선과 만나고, 멀어지며 낮아지고, 옆의 유치선은 올리지 않는다.
    #[test]
    fn the_bed_of_the_depot_meets_the_mains_and_goes_down() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        // 지도의 마디: 넘어간 뒤 약 17, 34, 50 m(광교)와 18, 30, 43 m(양촌)의 하행 쪽 선로, 그리고 옆 유치선의 점.
        let rows = [
            ("Kg", [[5625.4, 29142.8], [5611.5, 29133.8], [5597.5, 29124.7]], [5634.2, 29176.8]),
            ("Km", [[-32013.9, -8233.7], [-32007.9, -8222.9], [-32002.1, -8212.3]], [-32005.6, -8262.3]),
        ];
        for (line, along, [u, v]) in rows {
            for c in db.trunk(line) {
                for [x, y, z] in handover(&c).unwrap() {
                    assert!((bed(&c, x, z).unwrap() + RAIL_TOP - y).abs() < 1e-6, "{line}");
                }
                let levels = along.map(|[x, z]| bed(&c, x, z).unwrap());
                println!("{line} {} {levels:.2?}", c.dir);
                assert!(levels.windows(2).all(|p| p[1] < p[0] - 0.3), "{line} {levels:?}");
                assert_eq!(bed(&c, u, v), None, "{line}");
            }
        }
    }
}
