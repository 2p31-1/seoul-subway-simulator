//! 모든 계통의 모든 종별이 달리는 자리에 선로가 그려져 있는지 1 m마다 본다. 레일, 침목(콘크리트 받침
//! 포함), 전차선을 따로 센다. 그림은 그리지 않고 `track_section`이 지은 삼각형만 읽는다.
//! `cargo test --release -p seoul-port --test ground own_road -- --nocapture`
//! PLACES=K9,Kd처럼 적으면 그 계통만 본다.
//! 급행을 먼저 보내는 완행의 대피선은 땅이 지도의 측선으로 그린다. 그 열차에서는 앱과 같은 땅을 지어 측선과 이음도 읽는다.
use super::clearance::{Piece, Stretch};
use super::{FILES, db, land_of, lines};
use seoul_port::course::Course;
use seoul_port::material::{Mat, Surfaces};
use seoul_port::model::Model;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::way::{far_siding_at, gap_at, laid, siding_at, track_section};
use seoul_port::seoul::map::l1::{Stance, crossovers, held_stances, road_kind, south_turn};
use seoul_port::seoul::network::departure;
use seoul_port::seoul::service::{Booking, corridor, local, read_runs, runs_file};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

/// 앱이 선로를 흘려 짓는 토막의 길이.
const SECTION: f64 = 60.;
/// 재는 간격.
const STEP: f64 = 1.;
/// 침목과 침목 사이를 건너 찾는 길이.
const TIE: f64 = 0.75;
/// 분기기의 결선부처럼 잠깐 비는 것보다 길면 끊긴 것이다. 추정.
const SHORT: f64 = 4.;
/// 캔트로 레일이 오르내리는 폭.
const CANT: f64 = 0.17;
const NAMES: [&str; 3] = ["레일", "침목", "전차선"];

/// 한 열차. `booking`이 없으면 시각표 없이 떠나는 기본 열차다.
struct Train {
    dir: f64,
    index: usize,
    booking: Option<Booking>,
    name: String,
    /// 선로를 고르는 종별.
    kind: String,
    /// 서거나 지나는 역. 비면 모든 역이다.
    calls: HashSet<String>,
}

/// 이 계통에서 선로가 갈릴 수 있는 열차들. 종별, 첫 역과 끝 역, 지나는 역, 오래 서는 역이 같으면 하나만 잰다.
fn trains(key: &str) -> Vec<Train> {
    let db = db();
    let stops = &db.route(key).stops;
    let last = stops.len() - 1;
    let mut out: Vec<Train> = [1., -1.]
        .map(|dir| Train {
            dir,
            index: if dir > 0. || key == "K2" { 0 } else { last },
            booking: None,
            name: format!("{key} {dir} 기본"),
            kind: String::new(),
            calls: HashSet::new(),
        })
        .into();
    // K9X의 시각표는 9호선의 역 번호를 쓴다.
    let numbered = &db.route(corridor(key)).stops;
    let names: Vec<&str> = numbered.iter().map(|s| s.name.as_str()).collect();
    let shift = usize::from(key == "K9X");
    let mut seen = HashSet::new();
    for day in [0., 1.] {
        let Ok(file) = seoul_port::seoul::city::read(&format!("data/{}", runs_file(key, day)))
        else {
            continue;
        };
        let runs = read_runs(&file, key).unwrap();
        for run in runs
            .iter()
            .filter(|r| r.key == corridor(key) && !(shift == 1 && local(r)))
        {
            let Some(first) = run.calls.first() else {
                continue;
            };
            let Some(index) = (first.station as usize).checked_sub(shift) else {
                continue;
            };
            let passed: Vec<usize> = run
                .calls
                .iter()
                .filter(|c| c.arr == 0.)
                .map(|c| c.station as usize)
                .collect();
            let waited: Vec<usize> = run
                .calls
                .iter()
                .filter(|c| {
                    c.pass_at.is_some_and(|t| t != 0.) || c.arr > 0. && c.dep - c.arr >= 120.
                })
                .map(|c| c.station as usize)
                .collect();
            let end = run.calls[run.calls.len() - 1].station as usize;
            let way = (
                run.dir > 0.,
                run.type_.clone(),
                first.station as usize,
                end,
                run.calls.len(),
                passed,
                waited,
            );
            if !seen.insert(way) {
                continue;
            }
            let kind = south_turn(key, &names, run).or(road_kind(key, &names, run));
            let ends = [first.station as usize, end].map(|i| names.get(i).copied().unwrap_or("?"));
            out.push(Train {
                dir: run.dir,
                index,
                kind: format!("{} {}", run.type_, kind.unwrap_or("")),
                name: format!(
                    "{key} {} {} {:?} {} {}→{}",
                    run.dir, run.type_, kind, run.number, ends[0], ends[1]
                ),
                calls: run
                    .calls
                    .iter()
                    .filter_map(|c| names.get(c.station as usize))
                    .map(|n| n.to_string())
                    .collect(),
                booking: Some(Booking {
                    run: run.clone(),
                    day,
                    at: 0,
                    runs: runs.clone(),
                }),
            });
        }
    }
    out
}

/// 우이신설선과 김포골드라인의 터널은 침목 대신 기운 콘크리트 판에 레일을 고정한다.
/// 김포공항 상행에서는 맞은편 건넘선의 긴 받침목이 보여도 내 선로의 체결구가 빠진 적이 있다.
#[test]
fn light_rail_curves_keep_slab_and_clips() {
    let kit = Surfaces::open();
    let db = db();
    for (key, station, dir, camera) in [
        ("Kl", "S115", 1., 275.),  // 삼양
        ("Kl", "S117", 1., 415.),  // 솔샘
        ("Km", "G108", 1., 5320.), // 고촌
        ("Km", "G109", -1., 205.), // 김포공항
    ] {
        let start = if dir > 0. { 0 } else { db.route(key).stops.len() - 1 };
        let (plan, tracks) = departure(&db, key, start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let st = c.stations.iter().find(|s| &*s.stop.code == station).unwrap();
        // 전면 화면의 15 m 앞에서 잰다. 체결구 한 간격을 같은 토막에서 보도록 이음은 피한다.
        let at = st.d + camera + 15.;
        let a = (at / SECTION).floor() * SECTION;
        let z = a + SECTION;
        let d = at.clamp(a + 1., z - 1.);
        assert!(c.tunnel(d), "{key} {station} {d:.1}: 터널 밖");
        let built = Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z);
        let heads = built.rails(d);
        let slab = built.across(d, |m| m == Mat::CEMENT);
        let half = seoul_port::scene::turnout::rail_centre(c.line.train.gauge);
        for x in [-half, half] {
            let &[rail, top] = heads.iter()
                .find(|r| (r[0] - x).abs() < 0.06 && r[1].abs() < CANT)
                .unwrap_or_else(|| panic!("{key} {station} {x:+.2}: 레일 없음"));
            // 판의 양 끝이 아닌 각 레일 바로 밑에서 윗면까지의 깊이를 확인한다.
            let supported = slab.iter().any(|&[[p, y], [q, v]]| {
                if p > rail || q < rail || q - p < 1e-6 {
                    return false;
                }
                let bed = y + (v - y) * (rail - p) / (q - p);
                (top - bed - 0.154).abs() < 0.01
            });
            assert!(supported, "{key} {station} {rail:+.2}: 콘크리트 판 높이");
            // 0.625 m 간격으로 놓인 체결구의 양쪽 클립을 같은 단면에서 찾는다.
            let held = (-14..=14).any(|i| {
                let clips = built.across(d + f64::from(i) * 0.025, |m| m == Mat::BASE);
                [-1., 1.].iter().all(|side| {
                    let target = rail + side * 0.092;
                    clips.iter().any(|[p, q]| {
                        p[0] <= target && target <= q[0] && (0.07..0.17).contains(&(top - p[1]))
                    })
                })
            });
            assert!(held, "{key} {station} {rail:+.2}: 체결구 없음");
        }
    }
}

/// 그려지는 것이 같을 토막은 한 번만 잰다. 종별이 다르면 따로 잰다.
fn signature(c: &Course, kind: &str, a: f64, z: f64) -> u64 {
    let mut h = DefaultHasher::new();
    (&*c.line.code, c.dir > 0., kind, (a / SECTION) as usize).hash(&mut h);
    for i in 0..=6 {
        let d = a + (z - a) * f64::from(i) / 6.;
        let p = c.frame(d);
        for v in [
            p.x,
            p.y,
            p.z,
            gap_at(c, d),
            siding_at(c, d),
            far_siding_at(c, d),
        ] {
            ((v * 10.).round() as i64).hash(&mut h);
        }
        laid(c, d).hash(&mut h);
    }
    let st = c.nearest((a + z) / 2.);
    (
        &st.stop.code,
        st.platform.as_deref(),
        st.siding.as_deref(),
        st.layout.as_deref(),
    )
        .hash(&mut h);
    h.finish()
}

/// `d`에서 1 m 가는 동안 열차의 선로가 제 단면에 대해 옆으로 가는 거리. 줄기의 옆 선로를 달리는 열차의 단면은 줄기에 직각이다.
fn slant(c: &Course, d: f64) -> f64 {
    let (p, q, r) = (c.frame(d), c.frame(d - 1.), c.frame(d + 1.));
    let (u, v) = (r.x - q.x, r.z - q.z);
    (v * p.dx - u * p.dz) / (u * p.dx + v * p.dz) * c.layout_sign(d)
}

/// `x`를 덮는 단면인가.
fn covers(s: &[[f64; 2]; 2], x: f64) -> bool {
    s[0][0] - 0.05 < x && s[1][0] + 0.05 > x
}
/// 두 레일이 땅에 있어야 할 자리와, 그것을 `Stretch`의 좌표로 옮긴 것.
fn rail_places(c: &Course, d: f64) -> [(f64, f64); 2] {
    let (p, side, half) = (c.frame(d), c.layout_sign(d), (c.line.train.gauge + 0.067) / 2.);
    [-half, half].map(|x| (x, p.flat(x * side) * side))
}
/// 그 자리마다 레일의 머리가 있는가.
fn headed(heads: &[[[f64; 2]; 2]], roads: [(f64, f64); 2]) -> [bool; 2] {
    roads.map(|(_, x)| heads.iter().any(|s| covers(s, x) && s[0][1].max(s[1][1]).abs() < CANT))
}
/// 선로 토막에서 비어 있던 레일만, 측선까지 더한 `built`에서 다시 본다. `rails`는 `places`마다 왼쪽과 오른쪽 레일이 있는가이다.
pub(super) fn lend(c: &Course, built: &Stretch, places: &[f64], rails: &mut [[bool; 2]]) {
    for (d, there) in places.iter().zip(rails).filter(|(_, there)| **there != [true; 2]) {
        let lent = headed(&built.across(*d, |m| m == Mat::CHROME), rail_places(c, *d));
        for (there, lent) in there.iter_mut().zip(lent) {
            *there |= lent;
        }
    }
}

/// `d`에서 레일, 침목, 전차선이 있는가. 재지 않는 것은 있다고 한다.
fn there(c: &Course, built: &Stretch, d: f64) -> [bool; 3] {
    let train = &c.line.train;
    // 고무바퀴와 자기부상에는 레일이 없다.
    let rails = !["Kj", "Kn", "Kp"].contains(&train.code.as_str());
    // 줄기의 옆 선로를 달리는 열차의 단면은 제 선로가 아니라 줄기에 직각이다. 대방의 서울 급행은 완행과 15도로 엇갈려,
    // 제 선로에 직각인 침목의 양 끝이 단면에서 0.4 m 앞뒤에 있다. 레일마다 그만큼 옮겨 본다.
    let lean = slant(c, d);
    let roads = rail_places(c, d);
    // `x`에서의 높이.
    let level = |s: &[[f64; 2]; 2], x: f64| {
        let [[p, y], [q, v]] = *s;
        let t = if q - p > 1e-6 { ((x - p) / (q - p)).clamp(0., 1.) } else { 1. };
        y + (v - y) * t
    };
    let (mut rail, mut tie) = (true, true);
    if rails {
        let heads = built.across(d, |m| m == Mat::CHROME);
        rail = headed(&heads, roads) == [true; 2];
        // 측선의 침목은 제 선로에 직각이다. 줄기가 놓는 것은 `askew::lean`이 고치는 몫만 돌아 있어 완만한 갈래에서는 단면에 나란하고, 여러
        // 선로를 받치는 긴 침목은 언제나 그렇다. 그 사이를 하나로만 보면 영등포 남쪽의 광명셔틀(기울기 0.12)에서 한 레일은 침목을,
        // 다른 레일은 침목 사이를 읽는다.
        let turned = lean * seoul_port::lines::smoothstep(0.1, 0.16, lean.abs());
        // 더 비스듬한 선로에서는 단면에 나란한 침목을 받아들이지 않는다. 노량진 북쪽에서 15도 어긋난 침목이 그것이었다.
        let flat = if lean.abs() < 0.16 { 0. } else { lean };
        tie = [lean, turned, flat].into_iter().any(|lean| (0..=(TIE * 8.) as usize).any(|i| {
            let beds = |x: f64| {
                built.across(d - TIE + i as f64 / 4. - lean * x, |m| {
                    m == Mat::SLEEPER || m == Mat::CEMENT
                })
            };
            // 캔트가 있는 곳에서는 바닥이 레일과 함께 기운다. 두 레일의 머리를 잇는 선에서 잰다.
            roads.iter().all(|&(ground, x)| {
                let head = heads.iter().filter(|s| covers(s, x)).map(|s| level(s, x));
                let head = head.filter(|y| y.abs() < CANT).fold(f64::NAN, f64::max);
                let head = if head.is_nan() { 0. } else { head };
                beds(ground)
                    .iter()
                    .any(|s| covers(s, x) && (-0.6..-0.1).contains(&(level(s, x) - head)))
            })
        }));
    }
    // 광명역 구내의 전차선은 역 모형이 그리고, 개화의 차량기지 쪽 끝에는 걸지 않는다.
    let st = c.nearest(d);
    let elsewhere = st.stop.code == "P144-1"
        || c.line.code == "K9" && st.stop.code == "901" && (d - st.d) * c.dir < -80.;
    let h = seoul_port::scene::wire_height::wire_height(c, d);
    let wire = h == 0.
        || elsewhere
        || built
            .across(d, |m| m == Mat::STEEL || m == Mat::BASE)
            .iter()
            .any(|s| {
                let level = s.iter().all(|p| (h - 0.12..h + 0.16).contains(&p[1]));
                level && s[1][0] - s[0][0] < 0.3 && (s[0][0] + s[1][0]).abs() < 1.5
            });
    [rail, tie, wire]
}

/// 끊긴 자리: 역 이름과 거기서 잰 거리의 첫 끝과 마지막 끝.
#[derive(Default)]
struct Gaps([Option<[f64; 2]>; 3]);
impl Gaps {
    fn note(&mut self, c: &Course, name: &str, found: [bool; 3], d: f64, out: &mut Vec<String>) {
        for (k, there) in found.into_iter().enumerate() {
            if there {
                continue;
            }
            match &mut self.0[k] {
                Some(run) if d - run[1] <= 1.5 * STEP => run[1] = d,
                _ => {
                    self.flush(c, name, k, out);
                    self.0[k] = Some([d, d]);
                }
            }
        }
    }
    fn flush(&mut self, c: &Course, name: &str, k: usize, out: &mut Vec<String>) {
        let Some([a, z]) = self.0[k].take() else {
            return;
        };
        if z - a + STEP <= SHORT {
            return;
        }
        let st = c.before(a);
        let [u, v] = [a - st.d, z - st.d];
        out.push(format!(
            "{name} | {} | {} {u:+.0}~{v:+.0} m ({:.0} m)",
            NAMES[k],
            st.stop.name,
            z - a + STEP
        ));
    }
}

/// 이 열차가 급행을 먼저 보내려고 드는 대피선 가운데 지도의 측선으로 놓이는 것. 수원의 것은 줄기가 그린다.
fn refuges(key: &str, train: &Train) -> Vec<Stance> {
    train.booking.as_ref().map_or_else(Vec::new, |booking| mapped_refuges(key, booking))
}
fn mapped_refuges(key: &str, booking: &Booking) -> Vec<Stance> {
    let db = db();
    let stops: Vec<&str> = db.route(key).stops.iter().map(|s| s.name.as_str()).collect();
    held_stances(key, &stops, &booking.run).into_iter().filter(|s| s.name != "수원").collect()
}
/// 비키는 역에서 대피선이 끝나는 데까지보다 멀다(가장 긴 평택의 남쪽이 830 m쯤이다).
const REACH: f64 = 860.;
/// 이 열차가 그 대피선을 달릴 수 있는 구간들. 비키지 않는 열차에는 없다.
pub(super) fn beside_refuges(c: &Course) -> Vec<[f64; 2]> {
    let Some(booking) = c.track.service.as_ref().and_then(|s| s.booking.as_ref()) else { return vec![] };
    let held = mapped_refuges(&c.line.code, booking);
    c.stations.iter().filter(|s| held.iter().any(|h| s.stop.name == h.name)).map(|s| [s.d - REACH, s.d + REACH]).collect()
}
/// 측선이 그리는 것 가운데 달리는 선로일 수 있는 것: 열차와 나란한 레일과 전선, 그 직각으로 놓인 침목. 비스듬히 건너는 측선의
/// 레일도 한 점에서는 두 레일의 자리에 놓이므로, 세면 끊긴 자리를 둘로 나누어 짧아 보이게 한다. 침목도 빠진 침목을 가린다.
///
/// `turn`은 열차의 선로에 직각인 침목이 단면에서 1 m 옆으로 가며 앞으로 나가는 거리다(`square_to_the_road`). 단면은 줄기에 직각이라,
/// 줄기에서 벌어지는 대피선에서는 0이 아니다. 진위의 상행 대피선은 132 m 동안 0.08~0.09라, 0으로 보면 제 침목을 모두 버렸다.
fn along_the_road(p: &Piece, turn: f64) -> bool {
    /// 열차의 방향에서 이만큼까지 기운다. 4도이고, 분기기에서 갈라지는 각(8번은 7도)보다 작다.
    const LEAN: f64 = 0.07;
    /// 분기기의 긴 침목은 함께 받치는 두 선로 가운데 하나에만 직각이다. 비키는 네 역의 860 m 안에서는 0.17까지 기운다(셈).
    const SHARED: f64 = 0.2;
    /// 긴 침목은 통짜 상자이고 보통 침목은 0.6 m가 안 되는 면으로 나뉘어, 삼각형의 너비로 가린다.
    const WHOLE: f64 = 1.;
    let sides = [(0, 1), (1, 2), (2, 0)].map(|(i, k)| [0, 1].map(|n| p.at[i][n] - p.at[k][n]));
    // 가장 긴 변의 길이와 기울기. `n`은 0이면 열차의 방향, 1이면 그 옆이다. 짧은 도막에서는 삼각형의 빗변이 레일이나 침목의
    // 너비만큼 기운다. 길이가 비슷한 두 변 가운데 덜 기운 것이 그 방향이다.
    // `due`는 제 선로의 것이 기우는 만큼이고, 거기서 얼마나 어긋났는지를 낸다.
    let toward = |n: usize, due: f64| {
        let most = sides.iter().map(|s| s[n].abs()).fold(0., f64::max);
        let lean = sides.iter().filter(|s| s[n].abs() > 0.5 * most).map(|s| (s[1 - n] / s[n] - due).abs()).fold(f64::INFINITY, f64::min);
        (most, lean)
    };
    match p.material {
        Mat::SLEEPER => {
            let (wide, lean) = toward(1, turn);
            lean < if wide > WHOLE { SHARED } else { LEAN }
        }
        // 제 선로의 자리에서 옆 거리를 재므로, 제 레일은 단면이 비스듬해도 옆으로 가지 않는다.
        Mat::CHROME | Mat::STEEL => toward(0, 0.).1 < LEAN,
        _ => false,
    }
}
/// `d`에서 열차의 선로에 직각인 침목이 `Stretch`의 좌표에서 1 m 옆으로 가며 앞으로 나가는 거리. 배치가 땅보다 늘어난 곳에서는 같은 침목이
/// 그만큼 덜 기운다.
fn square_to_the_road(c: &Course, d: f64) -> f64 {
    let p = c.frame(d);
    -slant(c, d) / ((p.flat(1.) - p.flat(-1.)) / 2.)
}
/// `a`부터 `z`까지의 토막에 읽은 측선의 삼각형이 이 열차가 달리는 선로의 것일 수 있는가.
fn of_the_road(c: &Course, a: f64, z: f64) -> impl Fn(&Piece) -> bool {
    // 토막의 앞뒤로 조금 나간 침목도 있다. 1 m마다의 값에서 가장 가까운 것을 쓴다.
    const BEYOND: f64 = 5.;
    let turns: Vec<f64> = (0..=(z - a + 2. * BEYOND) as usize).map(|i| square_to_the_road(c, (a - BEYOND + i as f64).clamp(0., c.length))).collect();
    move |p| {
        let d = (p.at[0][0] + p.at[1][0] + p.at[2][0]) / 3.;
        along_the_road(p, turns[(d - a + BEYOND).round().clamp(0., turns.len() as f64 - 1.) as usize])
    }
}
/// 이 열차가 보는 땅과, 거기 그려지는 측선. 땅이 있으면 선로 토막에는 측선과 본선을 잇는 이음도 들어 있다.
pub(super) struct Yard {
    land: Arc<SeoulLand>,
    /// 250 m 칸마다 지은 측선.
    cells: HashMap<(i32, i32), Model>,
}
impl Yard {
    fn new(c: &Arc<Course>) -> Self {
        Self::on(land_of(c))
    }
    /// 이미 지은 땅을 쓴다.
    pub(super) fn on(land: Arc<SeoulLand>) -> Self {
        Self { land, cells: HashMap::new() }
    }
    /// 선로 토막 `track`에 그 옆의 측선을 더한다.
    pub(super) fn beside(&mut self, track: Stretch, kit: &Arc<Surfaces>, c: &Course, a: f64, z: f64) -> Stretch {
        let corners = [a, (a + z) / 2., z].into_iter().flat_map(|d| {
            let p = c.frame(d);
            [(-30., -30.), (-30., 30.), (30., -30.), (30., 30.)].map(|(x, z)| [p.x + x, p.z + z].map(|v: f64| (v / 250.).floor() as i32))
        });
        let near: HashSet<(i32, i32)> = corners.map(|[i, j]| (i, j)).collect();
        self.cells.retain(|cell, _| near.contains(cell));
        let land = &self.land;
        let own = of_the_road(c, a, z);
        near.into_iter().fold(track, |built, cell| {
            let model = self.cells.entry(cell).or_insert_with(|| {
                let b = Batch::new(&land.course, kit, "");
                land.sidetracks(&b, cell);
                b.finish()
            });
            built.with(Stretch::new(model, c, a, z).only(&own))
        })
    }
}

/// 한 열차가 달리는 동안을 본다.
fn ride(
    key: &str,
    train: &Train,
    kit: &Arc<Surfaces>,
    seen: &mut HashSet<u64>,
    out: &mut Vec<String>,
) {
    let (plan, tracks) = departure(
        &db(),
        key,
        train.index,
        train.dir,
        train.booking.as_ref(),
        None,
    );
    let c = Arc::new(Course::new(&plan.line, train.dir, &tracks));
    let called = |name: &str| train.calls.is_empty() || train.calls.contains(name);
    let at: Vec<f64> = c
        .stations
        .iter()
        .filter(|s| called(&s.stop.name))
        .map(|s| s.d)
        .collect();
    if at.is_empty() {
        out.push(format!("{} | 서는 역을 선형에서 찾지 못함", train.name));
        return;
    }
    let lo = (at.iter().copied().fold(f64::INFINITY, f64::min) - c.half_train).max(0.);
    let hi = (at.iter().copied().fold(f64::NEG_INFINITY, f64::max) + c.half_train).min(c.length);
    let last = (c.length / SECTION).ceil() as usize - 1;
    let span = |i: usize| (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
    let mut models: HashMap<usize, Model> = HashMap::new();
    let mut gaps = Gaps::default();
    let refuge = !refuges(key, train).is_empty();
    let mut yard: Option<Yard> = None;
    for i in (lo / SECTION) as usize..=((hi / SECTION) as usize).min(last) {
        let (a, z) = span(i);
        if !seen.insert(signature(&c, &train.kind, a, z)) {
            continue;
        }
        // 이음은 땅이 있어야 그려지므로 선로보다 먼저 짓는다.
        if refuge && yard.is_none() {
            yard = Some(Yard::new(&c));
        }
        let near = i.saturating_sub(1)..=(i + 1).min(last);
        models.retain(|k, _| near.contains(k));
        for k in near.clone() {
            let (a, z) = span(k);
            models
                .entry(k)
                .or_insert_with(|| track_section(&c, kit, a, z).model);
        }
        let around: Vec<&Model> = near.filter(|k| *k != i).map(|k| &models[&k]).collect();
        let track = Stretch::beside(&models[&i], &around, &c, a, z);
        let built = match &mut yard {
            Some(yard) => yard.beside(track, kit, &c, a, z),
            None => track,
        };
        let places = (0..)
            .map(|j| a + STEP / 2. + f64::from(j) * STEP)
            .take_while(|d| *d < z);
        for d in places.filter(|d| (lo..=hi).contains(d)) {
            gaps.note(&c, &train.name, there(&c, &built, d), d, out);
        }
    }
    for k in 0..NAMES.len() {
        gaps.flush(&c, &train.name, k, out);
    }
}

/// 걸린 것은 계통마다 모아 한 번에 적는다. 한 토막은 처음 잰 열차의 이름으로 남는다.
#[test]
fn every_train_has_its_own_road() {
    let every: Vec<String> = FILES.net.iter().map(|l| l.code.to_string()).collect();
    let usual: Vec<&str> = every.iter().map(String::as_str).collect();
    let mut bad: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for key in lines(&usual) {
        let kit = Surfaces::open();
        seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
        let (mut seen, mut out) = (HashSet::new(), vec![]);
        let trains = trains(&key);
        let mut measure = |train: &Train, kit: &Arc<Surfaces>| {
            if catch_unwind(AssertUnwindSafe(|| {
                ride(&key, train, kit, &mut seen, &mut out)
            }))
            .is_err()
            {
                out.push(format!("{} | 짓다가 멈춤", train.name));
            }
        };
        let (held, others): (Vec<&Train>, Vec<&Train>) = trains.iter().partition(|t| !refuges(&key, t).is_empty());
        others.into_iter().for_each(|train| measure(train, &kit));
        // 땅은 여러 열차가 함께 쓰는 줄기에도 붙는다. 다른 열차가 재는 것이 달라지지 않게, 비키는 완행은 노선 자료를 따로 읽는
        // 스레드에서 맨 뒤에 잰다. 앞에서 잰 토막은 건너뛰므로 대피선과 그 둘레만 새로 짓는다.
        if !held.is_empty() {
            std::thread::scope(|s| {
                s.spawn(|| {
                    let kit = Surfaces::open();
                    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
                    held.into_iter().for_each(|train| measure(train, &kit));
                });
            });
        }
        eprintln!(
            "{key}: 열차 {}, 토막 {}, 걸린 구간 {}",
            trains.len(),
            seen.len(),
            out.len()
        );
        for row in &out {
            eprintln!("  {row}");
        }
        if !out.is_empty() {
            bad.insert(key, out);
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 병점, 오산, 평택, 성환에서 급행을 먼저 보내는 완행은 대피선에서도 제 레일과 침목, 전차선을 따라 달린다. 온 노선을 재는 위의
/// 시험은 30분이 넘게 걸려, 비키는 역의 둘레만 같은 간격과 허용값으로 본다.
#[test]
fn locals_that_wait_have_their_own_road() {
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let (mut seen, mut bad) = (HashSet::new(), vec![]);
    for train in trains("K1S") {
        let fresh: Vec<Stance> = refuges("K1S", &train).into_iter().filter(|s| seen.insert((s.name, s.down))).collect();
        if fresh.is_empty() {
            continue;
        }
        let (plan, tracks) = departure(&db(), "K1S", train.index, train.dir, train.booking.as_ref(), None);
        let c = Arc::new(Course::new(&plan.line, train.dir, &tracks));
        let mut yard = Yard::new(&c);
        for stance in fresh {
            let st = c.stations.iter().find(|s| s.stop.name == stance.name).unwrap();
            let what = format!("{} {}", stance.name, train.name);
            let (lo, hi) = ((st.d - REACH).max(0.), (st.d + REACH).min(c.length));
            let (mut gaps, mut lent, before) = (Gaps::default(), 0, bad.len());
            let mut models: HashMap<usize, Model> = HashMap::new();
            for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
                let span = |i: usize| (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
                // 앞뒤의 토막은 다음 차례에 다시 쓴다.
                let near = i.saturating_sub(1)..=i + 1;
                models.retain(|k, _| near.contains(k));
                for k in near.clone() {
                    let (a, z) = span(k);
                    models.entry(k).or_insert_with(|| track_section(&c, &kit, a, z).model);
                }
                let (a, z) = span(i);
                let around: Vec<&Model> = near.filter(|k| *k != i).map(|k| &models[&k]).collect();
                let track = Stretch::beside(&models[&i], &around, &c, a, z);
                let places = (0..).map(|j| a + STEP / 2. + f64::from(j) * STEP).take_while(|d| *d < z);
                let places: Vec<f64> = places.filter(|d| (lo..=hi).contains(d)).collect();
                let bare: Vec<bool> = places.iter().map(|d| !there(&c, &track, *d)[0]).collect();
                let built = yard.beside(track, &kit, &c, a, z);
                for (d, bare) in places.into_iter().zip(bare) {
                    let found = there(&c, &built, d);
                    lent += usize::from(bare && found[0]);
                    gaps.note(&c, &what, found, d, &mut bad);
                }
            }
            for k in 0..NAMES.len() {
                gaps.flush(&c, &what, k, &mut bad);
            }
            println!("{what}: 측선의 레일로 달리는 거리 {lent} m, 걸린 곳 {}", bad.len() - before);
            // 승강장의 길이(200 m)보다는 길다. 짧으면 측선을 읽지 못한 것이다.
            assert!(lent > 200, "{what}: {lent}");
        }
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
    assert!(bad.is_empty(), "{bad:#?}");
}
/// 측선의 레일은 열차와 나란할 때만 제 선로로 센다.
#[test]
fn a_siding_across_the_road_is_not_its_rail() {
    let rail = |lean: f64, material: Mat| Piece { at: [[0., 0.72, 0.], [2., 0.72 + 2. * lean, 0.], [2., 0.76 + 2. * lean, 0.]], material };
    assert!(along_the_road(&rail(0., Mat::CHROME), 0.) && along_the_road(&rail(-0.03, Mat::STEEL), 0.));
    assert!(!along_the_road(&rail(0.12, Mat::CHROME), 0.) && !along_the_road(&rail(-0.12, Mat::STEEL), 0.));
    let short = Piece { at: [[0., 0.72, 0.], [0.3, 0.72, 0.], [0.3, 0.76, 0.]], material: Mat::CHROME };
    assert!(along_the_road(&short, 0.));
    // 침목은 아래의 시험이 본다.
    assert!(!along_the_road(&rail(0., Mat::CEMENT), 0.));
}
/// 측선은 선로 토막의 빈 레일을 열차와 나란히 놓인 만큼만 채운다. 15 m까지는 선로 토막에, 30 m까지는 측선에 두 레일이 있다. 45 m까지는
/// 측선이 같은 자리를 비스듬히 건너고, 그 뒤에는 왼쪽 레일뿐이다. 건너는 곳과 오른쪽 레일은 빈 채로 남아야 한다.
#[test]
fn sidings_do_not_fill_a_real_gap() {
    use seoul_port::geom::{BoxGeometry, Matrix4, v3};
    use seoul_port::model::Draw;
    let (plan, tracks) = departure(&db(), "K4", 0, 1., None, None);
    let c = Arc::new(Course::new(&plan.line, 1., &tracks));
    let bend = |a: f64| (0..=6).map(|i| c.curvature(a + f64::from(i) * 10.).abs()).fold(0., f64::max);
    let a = (1..(c.length / SECTION) as usize - 1).map(|i| i as f64 * SECTION).min_by(|p, q| bend(*p).total_cmp(&bend(*q))).unwrap();
    let z = a + SECTION;
    let half = (c.line.train.gauge + 0.067) / 2.;
    // `from`에서 `to`까지 1 m마다 놓은 레일의 도막. `lean`은 도막이 저마다 제자리에서 도는 기울기다.
    let lay = |model: &mut Model, [from, to]: [i32; 2], sides: &[f64], lean: f64| {
        for (t, side) in (from..to).flat_map(|t| sides.iter().map(move |side| (f64::from(t) + 0.5, *side))) {
            let p = c.frame(a + t);
            let q = side * half * c.layout_sign(a + t);
            let (rx, rz) = (-p.dz, p.dx);
            let mut at = *Matrix4::new().make_basis(
                v3(rx - lean * p.dx, 0., rz - lean * p.dz),
                v3(0., 1., 0.),
                v3(-p.dx - lean * rx, 0., -p.dz - lean * rz),
            );
            at.set_position(p.x + rx * q, p.y - 0.05, p.z + rz * q);
            let node = model.node(0, at);
            model.push(Draw { node, ..Draw::new(BoxGeometry(&[0.067, 0.1, 1.]), Mat::CHROME) });
        }
    };
    let (mut track, mut siding) = (Model::default(), Model::default());
    lay(&mut track, [0, 15], &[-1., 1.], 0.);
    lay(&mut siding, [15, 30], &[-1., 1.], 0.);
    lay(&mut siding, [30, 45], &[-1., 1.], 0.25);
    lay(&mut siding, [45, 60], &[-1.], 0.);
    let read = |model: &Model| Stretch::new(model, &c, a, z);
    let places: Vec<f64> = (0..120).map(|j| a + 0.25 + f64::from(j) * 0.5).collect();
    let mut rails = vec![[false; 2]; places.len()];
    lend(&c, &read(&track), &places, &mut rails);
    assert!(rails[..30].iter().all(|r| *r == [true; 2]) && rails[30..].iter().all(|r| *r == [false; 2]), "{rails:?}");
    // 거르지 않으면 건너는 측선도 두 레일의 자리에 놓인다.
    let mut loose = rails.clone();
    lend(&c, &read(&track).with(read(&siding)), &places, &mut loose);
    assert!(loose[60..90].iter().all(|r| *r == [true; 2]), "{loose:?}");
    lend(&c, &read(&track).with(read(&siding).only(of_the_road(&c, a, z))), &places, &mut rails);
    for (j, found) in rails.iter().enumerate() {
        let wanted = match j {
            0..=59 => [true; 2],
            60..=89 => [false; 2],
            _ => [true, false],
        };
        assert_eq!(*found, wanted, "{:.2} m", places[j] - a);
    }
}
/// 측선의 침목은 열차와 직각일 때만 제 침목으로 센다. 두 선로를 함께 받치는 긴 침목은 분기기의 각만큼 기울 수 있다.
#[test]
fn a_sleeper_of_a_siding_across_the_road_is_not_its_own() {
    // 윗면의 삼각형 둘: 옆으로 `from`에서 `to`까지, 열차의 방향으로 `deep`.
    let top = |[from, to]: [f64; 2], deep: f64, lean: f64| {
        let at = |d: f64, x: f64| [d + lean * x, x - lean * d, -0.16];
        let [p, q, r, s] = [at(0., from), at(0., to), at(deep, to), at(deep, from)];
        [[p, q, r], [p, r, s]].map(|at| Piece { at, material: Mat::SLEEPER })
    };
    // 레일이 앉는 면과, 옆 측선까지 받치는 긴 침목.
    let seat = |lean: f64| top([0.54, 0.99], 0.22, lean).iter().all(|p| along_the_road(p, 0.));
    let long = |lean: f64| top([-1.235, 2.4], 0.26, lean).iter().all(|p| along_the_road(p, 0.));
    assert!(seat(0.) && seat(0.05) && seat(-0.05) && long(0.) && long(0.15) && long(-0.15));
    let none = |pieces: [Piece; 2]| !pieces.iter().any(|p| along_the_road(p, 0.));
    for lean in [0.12, -0.12] {
        assert!(none(top([0.54, 0.99], 0.22, lean)), "{lean}");
    }
    for lean in [0.35, -0.35] {
        assert!(none(top([-1.235, 2.4], 0.26, lean)), "{lean}");
    }
    // 줄기에서 벌어지는 대피선. 그 선로에 직각인 침목은 세고, 줄기에 직각이거나 반대로 기운 침목은 세지 않는다.
    for turn in [0.09, -0.09, 0.13, -0.13] {
        let seat = |lean: f64| top([0.54, 0.99], 0.22, lean);
        assert!(seat(turn).iter().all(|p| along_the_road(p, turn)), "{turn}");
        assert!(!seat(0.).iter().chain(&seat(-turn)).any(|p| along_the_road(p, turn)), "{turn}");
    }
}

/// 구로와 용산에서 떠나거나 끝나는 1호선 열차의 전차선. 굴을 지나지 않는 이 열차들은 영등포, 구일, 개봉에서 전차선을 잃은
/// 적이 있다. 온 노선을 재는 위의 시험은 30분이 넘게 걸려, 세 역의 둘레에서 20 m마다만 본다.
#[test]
fn short_runs_keep_their_wire() {
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let (mut seen, mut bad) = (HashSet::new(), vec![]);
    let all = trains("K1");
    let ends = ["구로→인천", "인천→구로", "용산→동인천", "부천→용산", "구로→용산", "용산→구로"];
    let mut picked: Vec<&Train> = ends.iter().filter_map(|e| all.iter().find(|t| t.name.ends_with(e))).collect();
    // 굴을 지나는 온 노선의 열차와 견준다.
    picked.extend(all.iter().filter(|t| t.booking.is_none()));
    for train in picked {
        let (plan, tracks) = departure(&db(), "K1", train.index, train.dir, train.booking.as_ref(), None);
        let c = Arc::new(Course::new(&plan.line, train.dir, &tracks));
        let h = c.line.train.wire;
        for st in c.stations.iter().filter(|s| ["139", "142", "143"].contains(&&*s.stop.code)) {
            for t in [-420., -180., 240., 420.] {
                let i = ((st.d + t) / SECTION).floor();
                let (a, z) = (i * SECTION, (i + 1.) * SECTION);
                if a < 0. || z > c.length {
                    continue;
                }
                let built = Stretch::beside(&track_section(&c, &kit, a, z).model, &[], &c, a, z);
                for d in [a + 10.5, a + 30.5, a + 50.5] {
                    seen.insert((train.name.clone(), d as i64));
                    if there(&c, &built, d)[2] {
                        continue;
                    }
                    let near: Vec<String> = built
                        .across(d, |m| m == Mat::STEEL || m == Mat::BASE)
                        .iter()
                        .map(|s| [0, 1].map(|k| (s[0][k] + s[1][k]) / 2.))
                        .filter(|p| p[0].abs() < 6. && (h - 1.0..h + 2.4).contains(&p[1]))
                        .map(|[x, y]| format!("({x:+.2}, {y:.2})"))
                        .collect();
                    let p = seoul_port::scene::catenary::overhead(&c, d, 0.);
                    bad.push(format!(
                        "{} {} {:+.0} m: 놓을 자리 ({:+.2}, {:.2}), 가까운 쇠붙이 {}",
                        train.name, st.stop.name, d - st.d, p.x, p.y, near.join(" ")
                    ));
                }
            }
        }
    }
    eprintln!("잰 자리 {}, 전차선이 없는 자리 {}", seen.len(), bad.len());
    assert!(seen.len() > 60, "{}", seen.len());
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 두정과 천안, 병점의 건넘선 아홉, 두정의 두 갈래에서 두 레일 밑에는 어디에나 침목이 있다. 본선의 침목 끝에서 0.8 m까지 벗어난 채
/// 7~20 m씩 비어 있었다.
#[test]
fn crossovers_rest_on_ties() {
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let places = [("P157", [398., 574.]), ("P168", [-985., -805.]), ("P168", [-645., -500.]), ("P168", [155., 192.]), ("P169", [-445., -374.]), ("P169", [265., 351.])];
    let last = FILES.net.iter().find(|l| l.code == "K1S").unwrap().stops.len() - 1;
    let mut bad = vec![];
    for (dir, start) in [(1., 0), (-1., last)] {
        let (plan, tracks) = departure(&db(), "K1S", start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let mut seen: HashMap<usize, usize> = HashMap::new();
        for (code, ends) in places {
            let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
            let [p, q] = ends.map(|t| st.d + t * dir);
            let (lo, hi) = (p.min(q), p.max(q));
            for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
                let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                let built = Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z);
                for d in (0..).map(|j| a + 1.5 + f64::from(j)).take_while(|d| *d < z - 1.).filter(|d| (lo..=hi).contains(d)) {
                    let (p, side) = (c.frame(d), c.layout_sign(d));
                    for (which, y) in crossovers(&c, d).into_iter().enumerate().filter_map(|(i, y)| Some((i, y?))) {
                        *seen.entry(which).or_default() += 1;
                        let bare = [-0.751, 0.751].map(|q| p.flat(p.onto(y * side) + q) * side).into_iter().any(|x| {
                            // 침목은 0.625 m마다 있다.
                            !(-4..=4).any(|k| {
                                let ties = built.across(d + f64::from(k) / 10., |m| m == Mat::SLEEPER);
                                ties.iter().any(|[a, b]| a[0] - 0.05 < x && b[0] + 0.05 > x && (-1. ..0.).contains(&a[1]))
                            })
                        });
                        if bare {
                            bad.push(format!("{dir:+} {} {:+.1} m: {which}번 {y:+.2}", st.stop.name, (d - st.d) * dir));
                        }
                    }
                }
            }
        }
        println!("K1S {dir:+}: {seen:?}");
        assert_eq!(seen.len(), 11, "{dir:+}: {seen:?}");
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 병점, 두정, 천안의 건넘선이 줄기의 침목에 놓이는 곳. 역에서 하행으로 잰 두 끝이다.
const CROSSED_TIES: [(&str, [f64; 2]); 6] =
    [("P157", [412., 558.]), ("P168", [-980., -809.]), ("P168", [-639., -507.]), ("P168", [158., 188.]), ("P169", [-442., -378.]), ("P169", [269., 348.])];
/// 그 건넘선의 레일은 침목에 묻히지 않고, 침목마다 레일의 바로 밑에 받침이 있다. 천안 남쪽에서 침목이 하행의 캔트로 통째로 기울어
/// 레일이 4 cm 묻히고, 옆 침목의 앞에서 멈춘 침목의 받침이 레일에서 0.3 m까지 비켜 있었다.
#[test]
fn crossovers_have_a_pad_under_each_rail() {
    let (seen, bad) = unseated_crossings("K1S", &CROSSED_TIES);
    println!("건넘선의 레일 {seen}곳");
    assert!(seen > 1000, "{seen}");
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}
/// `key`의 두 방향의 장면에서 `places`에 있는 건넘선의 레일 가운데 살핀 수와, 침목이나 받침에 바로 놓이지 않은 자리.
fn unseated_crossings(key: &str, places: &[(&str, [f64; 2])]) -> (usize, Vec<String>) {
    /// 침목의 간격.
    const PITCH: f64 = 0.625;
    /// 레일 머리에서 받침의 윗면까지.
    const FOOT: f64 = 0.149;
    /// 침목이나 받침이 이만큼 어긋나는 것까지 본다. 비스듬한 선로에서 0.1 m 앞뒤를 읽는 몫이다.
    const SLACK: f64 = 0.012;
    /// 이보다 가까운 레일은 받침 하나를 함께 쓴다.
    const JOINED: f64 = 0.25;
    /// 이보다 가까운 두 레일은 `shared_sleeper`가 앞선 선로의 받침에 놓는다.
    const SHARED: f64 = 0.1;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let last = FILES.net.iter().find(|l| l.code == key).unwrap().stops.len() - 1;
    let (mut seen, mut bad) = (0, vec![]);
    for (dir, start) in [(1., 0), (-1., last)] {
        let (plan, tracks) = departure(&db(), key, start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        for (code, ends) in places {
            let st = c.stations.iter().find(|s| s.stop.code == *code).unwrap();
            let [p, q] = ends.map(|t| st.d + t * dir);
            let (lo, hi) = (p.min(q), p.max(q));
            for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
                let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                let model = track_section(&c, &kit, a, z).model;
                let built = Stretch::new(&model, &c, a, z);
                let ties = tie_places(&c, &model, [a, z]);
                bad.extend(wide_gaps(&ties, [lo, hi], PITCH).into_iter().map(|d| format!("{dir:+} {} {:+.1} m: 다음 침목이 없음", st.stop.name, (d - st.d) * dir)));
                for d in ties.into_iter().filter(|d| (lo..=hi).contains(d)) {
                    let (p, side) = (c.frame(d), c.layout_sign(d));
                    let heads = built.rails(d);
                    let mains = [0., gap_at(&c, d), siding_at(&c, d), far_siding_at(&c, d)];
                    for y in crossovers(&c, d).into_iter().flatten() {
                        for q in [-0.751, 0.751] {
                            // 크로싱에서 다른 선로의 레일과 겹치면 두 머리가 하나로 읽힌다. 캔트가 다른 두 레일이 받침 하나를 함께 쓴다.
                            if mains.iter().any(|r| [-0.751, 0.751].iter().any(|s| (r + s - y - q).abs() < SHARED)) {
                                continue;
                            }
                            let x = p.flat(p.onto(y * side) + q) * side;
                            // 텅레일과 크로싱처럼 다른 레일이 붙은 데는 뺀다.
                            let near: Vec<_> = heads.iter().filter(|r| (r[0] - x).abs() < JOINED).collect();
                            let [head] = near[..] else { continue };
                            if (head[0] - x).abs() > 0.05 {
                                continue;
                            }
                            // 배치를 옮기는 데서는 궤간이 몇 cm 달라, 그려진 레일의 자리에서 본다.
                            seen += 1;
                            let (tie, pad) = (seat_under(&built, d, head, Mat::SLEEPER), seat_under(&built, d, head, Mat::RUBBER));
                            if tie > SLACK - FOOT || (pad + FOOT).abs() > SLACK {
                                bad.push(format!("{dir:+} {} {:+.1} m: 레일 {:+.2}, 침목 {tie:+.3}, 받침 {pad:+.3}", st.stop.name, (d - st.d) * dir, head[0]));
                            }
                        }
                    }
                }
            }
        }
    }
    (seen, bad)
}
/// 신내의 봉화산 쪽 건넘선(OSM 769802931)과 그 앞뒤. 역에서 하행으로 잰 두 끝이다.
const SINNAE: [(&str, [f64; 2]); 1] = [("648", [-275., -181.])];
/// 신내의 건넘선은 하행에서 상행까지 끊기지 않는다: 두 끝에서 본선의 레일에 닿고, 그 사이 어디에나 두 레일이 땅에서 잰 궤간에 있다.
/// 레일마다 침목과 받침이 있고 침목은 겹치지 않는다. 전에는 아무것도 그려지지 않았다.
#[test]
fn the_crossover_before_sinnae_is_whole() {
    /// 텅레일과 겹친 레일은 머리의 가운데가 옮겨 읽히므로, 머리의 단면이 제자리에서 이만큼 안을 덮는지 본다.
    const SLACK: f64 = 0.03;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let last = FILES.net.iter().find(|l| l.code == "K6").unwrap().stops.len() - 1;
    let mut bad = vec![];
    for (dir, start) in [(1., 0), (-1., last)] {
        let (plan, tracks) = departure(&db(), "K6", start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let (code, ends) = SINNAE[0];
        let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
        let [p, q] = ends.map(|t| st.d + t * dir);
        let (lo, hi) = (p.min(q), p.max(q));
        // 건넘선이 있는 거리와 좌우 거리. 0.5 m마다 본다.
        let at = |d: f64| crossovers(&c, d).into_iter().flatten().next();
        let row: Vec<[f64; 2]> = (0..=((hi - lo) * 2.) as usize).map(|i| lo + i as f64 / 2.).filter_map(|d| Some([d, at(d)?])).collect();
        assert!(row.len() > 120, "{dir:+}: 건넘선이 {}곳에만 있음", row.len());
        assert!(row.windows(2).all(|w| w[1][0] - w[0][0] < 0.6), "{dir:+}: 건넘선이 끊김");
        let mut joined = [row[0], row[row.len() - 1]].map(|[d, y]| [y.abs(), (y - gap_at(&c, d)).abs()]);
        if dir < 0. {
            joined.reverse();
        }
        println!("K6 {dir:+}: {:+.1}~{:+.1} m, 두 끝에서 본선까지 {joined:.3?}", (row[0][0] - st.d) * dir, (row[row.len() - 1][0] - st.d) * dir);
        // 봉화산 쪽 끝은 하행에, 신내 쪽 끝은 상행에 붙는다. 열차의 제 선로가 0이다.
        let (down, up) = if dir > 0. { (0, 1) } else { (1, 0) };
        assert!(joined[0][down] < 0.05 && joined[1][up] < 0.05, "{dir:+}: {joined:.3?}");
        let mut seen = 0;
        for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
            let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
            let built = Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z);
            for &[d, y] in row.iter().filter(|[d, _]| (a + 0.5..z - 0.5).contains(d)) {
                let (p, side) = (c.frame(d), c.layout_sign(d));
                let heads = built.across(d, |m| m == Mat::CHROME);
                // 침목은 0.625 m마다 있다.
                let ties: Vec<_> = (-4..=4).flat_map(|k| built.across(d + f64::from(k) / 10., |m| m == Mat::SLEEPER)).collect();
                for x in [-0.751, 0.751].map(|q| p.flat(p.onto(y * side) + q) * side) {
                    seen += 1;
                    let head = heads.iter().any(|[a, b]| a[0] - SLACK < x && b[0] + SLACK > x && a[1].abs() < CANT);
                    let tie = ties.iter().any(|[a, b]| a[0] - 0.05 < x && b[0] + 0.05 > x && (-1. ..0.).contains(&a[1]));
                    if !head || !tie {
                        bad.push(format!("{dir:+} {:+.1} m: 레일 {x:+.2}{}{}", (d - st.d) * dir, if head { "" } else { " 없음" }, if tie { "" } else { ", 침목 없음" }));
                    }
                }
            }
        }
        assert!(seen > 240, "{dir:+}: {seen}");
    }
    let (ties, over) = overlapping_ties("K6", &SINNAE);
    let (seats, loose) = unseated_crossings("K6", &SINNAE);
    println!("침목 {ties}개, 받침을 본 레일 {seats}곳");
    assert!(ties > 300 && seats > 100, "{ties} {seats}");
    bad.extend(over.into_iter().chain(loose));
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}
/// `a`에서 `z`까지의 토막에 침목이 놓인 거리들. 두 끝의 0.5 m는 뺀다. 상행의 장면은 하행의 거리로 짓기 때문에, 침목이 상행의 거리로는
/// 0.625의 곱에 있지 않다.
fn tie_places(c: &Course, model: &Model, [a, z]: [f64; 2]) -> Vec<f64> {
    use seoul_port::geom::Matrix4;
    let sleepers = model.draws.iter().filter(|d| d.material == Mat::SLEEPER);
    let mut out: Vec<f64> = vec![];
    for (node, instance) in sleepers.flat_map(|d| d.instances.iter().map(move |i| (d.node, i))) {
        let e = Matrix4::new().multiply_matrices(model.world(node), instance.matrix()).elements;
        let mut d = (a + z) / 2.;
        for _ in 0..8 {
            let p = c.frame(d);
            d += (e[12] - p.x) * p.dx + (e[14] - p.z) * p.dz;
        }
        let p = c.frame(d);
        let across = (e[14] - p.z) * p.dx - (e[12] - p.x) * p.dz;
        if (a + 0.5..z - 0.5).contains(&d) && across.abs() < 32. {
            out.push(d);
        }
    }
    out.sort_by(f64::total_cmp);
    // 여러 선로의 침목은 같은 거리에 있다.
    out.dedup_by(|p, q| (*p - *q).abs() < 0.1);
    out
}
/// 침목이 놓인 거리들 가운데 `lo`에서 `hi`까지에서 `pitch`보다 벌어진 곳.
fn wide_gaps(ties: &[f64], [lo, hi]: [f64; 2], pitch: f64) -> Vec<f64> {
    ties.windows(2).filter(|w| w[0] >= lo && w[1] <= hi && w[1] - w[0] > pitch + 0.1).map(|w| w[0]).collect()
}
/// `d`의 앞뒤에서 레일 `head` 밑에 있는 가장 높은 윗면. 레일 머리에서 잰다. 없으면 음의 무한대다.
fn seat_under(built: &Stretch, d: f64, head: &[f64; 2], wanted: Mat) -> f64 {
    let [x, top] = *head;
    let level = |s: &[[f64; 2]; 2]| s[0][1] + (s[1][1] - s[0][1]) * (x - s[0][0]) / (s[1][0] - s[0][0]).max(1e-9);
    let cuts = [-0.06, 0., 0.06].into_iter().flat_map(|k| built.across(d + k, |m| m == wanted));
    let here = cuts.filter(|[a, b]| a[0] < x && x < b[0]).map(|s| level(&s) - top);
    here.filter(|y| (-0.5..0.).contains(y)).fold(f64::NEG_INFINITY, f64::max)
}
/// 다른 선로의 레일이 겹치는 자리에서 제 레일 `q`의 머리. `rails`는 겹친 두 머리를 하나로 읽고 높은 쪽의 높이를 준다. 천안의 상행에서는
/// 저마다 제 캔트로 기운 두 선로가 엇갈려, 대피선의 바깥 레일이 제 안쪽 레일보다 3 cm쯤 높다. 제 선로는 가운데를 축으로 기우므로
/// 반대쪽 레일의 높이를 뒤집은 데에 그려진 머리를 찾는다. 거기에 없으면 읽은 그대로 돌려주어 시험이 걸리게 둔다.
fn own_head(built: &Stretch, d: f64, q: f64, heads: &[[f64; 2]], read: [f64; 2]) -> [f64; 2] {
    /// 머리의 높이가 같다고 보는 차. 겹친 두 머리는 이보다 크게 다르다.
    const SAME: f64 = 0.01;
    let Some(other) = heads.iter().find(|r| (r[0] + q).abs() < 0.03) else { return read };
    let level = -other[1];
    if read[1] <= level + SAME {
        return read;
    }
    let cuts = built.across(d, |m| m == Mat::CHROME);
    let tops = cuts.iter().flatten().filter(|p| (p[0] - q).abs() < 0.04 && (p[1] - level).abs() < SAME).map(|p| p[1]);
    tops.reduce(f64::max).map_or(read, |y| [q, y])
}
/// 건넘선 때문에 침목을 낮춰도 열차가 달리는 선로에서는 이웃한 두 침목의 높이가 1 cm 넘게 다르지 않고, 두 레일 밑의 받침은 빈틈 없이
/// 닿는다. 건넘선에서 떨어진 침목은 낮아지지 않는다. 침목의 면을 레일마다 맞추던 고침은 한 칸 사이에 끝을 4~15 cm 뒤집었다.
#[test]
fn ties_under_the_ridden_road_step_down_gently_beside_crossovers() {
    use seoul_port::geom::Matrix4;
    const PITCH: f64 = 0.625;
    /// 이웃한 두 침목의 끝에서 높이의 차.
    const STEP: f64 = 0.01;
    /// 레일 머리에서 받침의 윗면까지와 보통 침목의 윗면까지, 그 오차.
    const FOOT: f64 = 0.149;
    const TOP: f64 = 0.161;
    const SLACK: f64 = 0.005;
    /// 건넘선을 받치는 침목이 낮아지는 깊이. 지금 표로 셈한 가장 깊은 데가 약 5 cm다.
    const DEEPEST: f64 = 0.06;
    /// 건넘선의 끝에서 낮춤이 이어질 수 있는 거리.
    const REACH: f64 = 10.5;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let last = FILES.net.iter().find(|l| l.code == "K1S").unwrap().stops.len() - 1;
    let (mut pairs, mut seats, mut deepest, mut bad) = (0, 0, 0_f64, vec![]);
    for (dir, start) in [(1., 0), (-1., last)] {
        let (plan, tracks) = departure(&db(), "K1S", start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        for (code, ends) in CROSSED_TIES {
            let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
            let [p, q] = ends.map(|t| st.d + t * dir);
            let (lo, hi) = (p.min(q) - 20., p.max(q) + 20.);
            // 제 선로를 받치는 침목마다 달리는 거리, 두 끝의 자리와 높이.
            let mut row: Vec<(f64, [[f64; 2]; 2])> = vec![];
            for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
                let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                let model = track_section(&c, &kit, a, z).model;
                let sleepers = model.draws.iter().filter(|d| d.material == Mat::SLEEPER);
                for (node, instance) in sleepers.flat_map(|d| d.instances.iter().map(move |i| (d.node, i))) {
                    let e = Matrix4::new().multiply_matrices(model.world(node), instance.matrix()).elements;
                    let mut d = (a + z) / 2.;
                    for _ in 0..8 {
                        let p = c.frame(d);
                        d += (e[12] - p.x) * p.dx + (e[14] - p.z) * p.dz;
                    }
                    let p = c.frame(d);
                    // 옆으로 간 거리와, 침목을 따라 끝까지 갈 때의 옆 거리와 높이.
                    let [middle, half] = [[e[12] - p.x, e[14] - p.z], [e[0] / 2., e[2] / 2.]].map(|[x, z]| z * p.dx - x * p.dz);
                    if !(lo..=hi).contains(&d) || !(a - 0.01..z - 0.01).contains(&d) || half.abs() < 1. || middle.abs() + 1. > half.abs() + 0.3 {
                        continue;
                    }
                    let end = |s: f64| [middle + s * half, e[13] - p.y + s * e[1] / 2.];
                    row.push((d, if half > 0. { [end(-1.), end(1.)] } else { [end(1.), end(-1.)] }));
                }
                let built = Stretch::new(&model, &c, a, z);
                let ties = tie_places(&c, &model, [a, z]);
                bad.extend(wide_gaps(&ties, [lo, hi], PITCH).into_iter().map(|d| format!("{dir:+} {} {:+.1} m: 다음 침목이 없음", st.stop.name, (d - st.d) * dir)));
                for d in ties.into_iter().filter(|d| (lo..=hi).contains(d)) {
                    let apart = (-2..=2).all(|k| crossovers(&c, d + REACH * f64::from(k) / 2.).iter().all(Option::is_none));
                    let heads = built.rails(d);
                    let across: Vec<f64> = crossovers(&c, d).into_iter().flatten().flat_map(|y| [y - 0.751, y + 0.751]).collect();
                    let beside = [gap_at(&c, d), siding_at(&c, d), far_siding_at(&c, d)].map(|y| [y - 0.751, y + 0.751]);
                    for q in [-0.751, 0.751] {
                        // 건넘선이 아직 제 선로에 붙은 데서는 기울지 않은 레일이 겹쳐, 그 높은 머리로 읽힌다.
                        if across.iter().any(|x| (x - q).abs() < 0.1) {
                            continue;
                        }
                        // 분기기의 레일이 붙은 데는 받침이 여러 레일의 것이라 뺀다.
                        let near: Vec<_> = heads.iter().filter(|r| (r[0] - q).abs() < 0.25).collect();
                        let [head] = near[..] else { continue };
                        if (head[0] - q).abs() > 0.03 {
                            continue;
                        }
                        let crossed = beside.iter().flatten().any(|x| (x - q).abs() < 0.1);
                        let head = if crossed { own_head(&built, d, q, &heads, *head) } else { *head };
                        seats += 1;
                        let (tie, pad) = (seat_under(&built, d, &head, Mat::SLEEPER), seat_under(&built, d, &head, Mat::RUBBER));
                        let low = -TOP - tie;
                        deepest = deepest.max(low);
                        if (pad + FOOT).abs() > SLACK || low < -SLACK || low > if apart { SLACK } else { DEEPEST } {
                            bad.push(format!("{dir:+} {} {:+.1} m: 제 레일 {q:+.2}, 침목 {tie:+.3}, 받침 {pad:+.3}", st.stop.name, (d - st.d) * dir));
                        }
                    }
                }
            }
            row.sort_by(|p, q| p.0.total_cmp(&q.0));
            for w in row.windows(2) {
                let [(d, p), (e, q)] = [w[0], w[1]];
                if (e - d - PITCH).abs() > 0.1 {
                    continue;
                }
                pairs += 1;
                let at = |t: [[f64; 2]; 2], x: f64| t[0][1] + (t[1][1] - t[0][1]) * (x - t[0][0]) / (t[1][0] - t[0][0]);
                for x in [p[0][0].max(q[0][0]), p[1][0].min(q[1][0])] {
                    let step = at(q, x) - at(p, x);
                    if step.abs() > STEP {
                        bad.push(format!("{dir:+} {} {:+.1} m: 옆 {x:+.2} m에서 침목이 {:+.1} mm 다름", st.stop.name, (e - st.d) * dir, step * 1000.));
                    }
                }
            }
        }
    }
    println!("침목 {pairs}쌍, 제 레일 {seats}곳, 가장 낮춘 깊이 {:.1} mm", deepest * 1000.);
    assert!(pairs > 1000 && seats > 1000, "{pairs} {seats}");
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}

/// 줄기의 선로가 다른 선로에 모이거나 갈라지는 곳. 역에서 하행으로 잰 두 끝이다.
const SHARED_TIES: [(&str, [f64; 2]); 10] = [
    ("P169", [-515., -374.]),
    ("P169", [180., 351.]),
    ("P150", [-287., -200.]),
    ("P150", [285., 352.]),
    ("P155", [-743., -653.]),
    ("P155", [-585., -532.]),
    ("P155", [-402., -290.]),
    ("P155", [-245., -207.]),
    ("P155", [538., 618.]),
    ("P155", [948., 1038.]),
];
/// 천안의 건넘선을 받치는 긴 침목은 옆 선로의 침목에 닿으면 멈추고, 대피선이 본선에 모이는 곳과 군포, 수원에서 선로가 갈라지는 곳에서는
/// 긴 침목 하나가 가까운 선로들을 함께 받친다. 같은 높이의 두 침목이 2.4 m까지 겹쳐 있었다.
#[test]
fn long_ties_at_cheonan_stop_at_the_next_road() {
    let (ties, bad) = overlapping_ties("K1S", &SHARED_TIES);
    println!("침목 {ties}개");
    assert!(ties > 200, "{ties}");
    assert!(bad.is_empty(), "{bad:#?}");
}
/// 다른 노선의 선로가 줄기에서 갈라지는 곳: 병점의 서동탄 가지와 금천구청의 광명셔틀.
const LINES_PART: [(&str, [f64; 2]); 2] = [("P157", [130., 285.]), ("P144", [125., 515.])];
/// 거기서도 가까운 선로들은 긴 침목 하나에 놓인다. 옆 노선의 선로가 저마다 온전한 침목을 놓아 2.4 m까지 겹쳤다. 광명셔틀은 병점을 지나지 않는다.
#[test]
fn roads_of_other_lines_share_the_ties_where_they_part() {
    let mut bad = vec![];
    for (key, places) in [("K1S", &LINES_PART[..]), ("K1D", &LINES_PART[..]), ("K1G", &LINES_PART[1..])] {
        let (ties, found) = overlapping_ties(key, places);
        println!("{key}: 침목 {ties}개, 겹침 {}", found.len());
        assert!(ties > 200, "{key}: {ties}");
        bad.extend(found);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
/// 영등포 남쪽의 연결 선로와 두 측선, 광명셔틀이 본선과 급행 선로에 붙는 곳과, 구로 남쪽에서 셔틀이 신창 하행에 붙는 곳에서도 침목은
/// 하나다. 연결 선로와 측선이 묶음에 없어 셔틀의 침목과 2.4 m까지 겹쳤다.
#[test]
fn roads_south_of_yeongdeungpo_and_guro_share_their_ties() {
    let mut bad = vec![];
    for (key, places) in [("K1", &[("139", [480., 770.])][..]), ("K1S", &[("139", [480., 770.]), ("141", [1540., 1640.])][..])] {
        let (ties, found) = overlapping_ties(key, places);
        println!("{key}: 침목 {ties}개, 겹침 {}", found.len());
        assert!(ties > 200, "{key}: {ties}");
        bad.extend(found);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
/// 겹친 침목을 나누면서 빠뜨린 것이 없다: 그려진 레일마다 그 밑에 침목이 있다.
#[test]
fn every_rail_has_a_tie_where_other_lines_part() {
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let (mut seen, mut bad) = (0, vec![]);
    for (key, places) in [("K1S", &LINES_PART[..]), ("K1D", &LINES_PART[..]), ("K1G", &LINES_PART[1..])] {
        let last = FILES.net.iter().find(|l| l.code == key).unwrap().stops.len() - 1;
        for (dir, start) in [(1., 0), (-1., last)] {
            let (plan, tracks) = departure(&db(), key, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for (code, ends) in places {
                let st = c.stations.iter().find(|s| s.stop.code == *code).unwrap();
                let [p, q] = ends.map(|t| st.d + t * dir);
                let (lo, hi) = (p.min(q), p.max(q));
                for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
                    let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                    let built = Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z);
                    for d in (0..).map(|j| a + 1.5 + f64::from(j)).take_while(|d| *d < z - 1.).filter(|d| (lo..=hi).contains(d)) {
                        // 침목은 0.625 m마다 있다.
                        let ties: Vec<_> = (-4..=4).flat_map(|k| built.across(d + f64::from(k) / 10., |m| m == Mat::SLEEPER)).collect();
                        for [x, top] in built.rails(d).into_iter().filter(|r| r[0].abs() < 32.) {
                            seen += 1;
                            if !ties.iter().any(|[a, b]| a[0] - 0.05 < x && b[0] + 0.05 > x && (top - 0.6..top).contains(&a[1])) {
                                bad.push(format!("{key} {dir:+} {} {:+.1} m: 레일 {x:+.2}", st.stop.name, (d - st.d) * dir));
                            }
                        }
                    }
                }
            }
        }
    }
    println!("레일 {seen}곳");
    assert!(seen > 10_000, "{seen}");
    assert!(bad.is_empty(), "{bad:#?}");
}
/// `key`의 두 방향의 장면에서 `places`에 놓인 침목의 수와, 같은 높이로 겹친 자리.
fn overlapping_ties(key: &str, places: &[(&str, [f64; 2])]) -> (usize, Vec<String>) {
    use seoul_port::geom::Matrix4;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let last = FILES.net.iter().find(|l| l.code == key).unwrap().stops.len() - 1;
    let (mut ties, mut bad) = (0, vec![]);
    for (dir, start) in [(1., 0), (-1., last)] {
        let (plan, tracks) = departure(&db(), key, start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        for (code, ends) in places {
            let st = c.stations.iter().find(|s| s.stop.code == *code).unwrap();
            let [p, q] = ends.map(|t| st.d + t * dir);
            let (lo, hi) = (p.min(q), p.max(q));
            for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
                let (a, end) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                let model = track_section(&c, &kit, a, end).model;
                // 침목마다 달리는 거리, 옆 거리, 높이, 길이의 반.
                let mut row: Vec<[f64; 4]> = vec![];
                let sleepers = model.draws.iter().filter(|d| d.material == Mat::SLEEPER);
                for (node, instance) in sleepers.flat_map(|d| d.instances.iter().map(move |i| (d.node, i))) {
                    let e = Matrix4::new().multiply_matrices(model.world(node), instance.matrix()).elements;
                    let (x, y, z) = (e[12], e[13], e[14]);
                    let mut d = (a + end) / 2.;
                    for _ in 0..8 {
                        let p = c.frame(d);
                        d += (x - p.x) * p.dx + (z - p.z) * p.dz;
                    }
                    let p = c.frame(d);
                    let (across, half) = ((z - p.z) * p.dx - (x - p.x) * p.dz, e[0].hypot(e[1]).hypot(e[2]) / 2.);
                    if (lo..=hi).contains(&d) && (a..end).contains(&d) && half > 1. && across.abs() < 32. {
                        row.push([d, across, y, half]);
                    }
                }
                ties += row.len();
                for (n, s) in row.iter().enumerate() {
                    for r in &row[n + 1..] {
                        let over = s[3] + r[3] - (s[1] - r[1]).abs();
                        if (s[0] - r[0]).abs() < 0.2 && (s[2] - r[2]).abs() < 0.1 && over > 0.1 {
                            bad.push(format!("{key} {dir:+} {} {:+.1} m: 옆 {:+.1} m에서 {over:.2} m", st.stop.name, (s[0] - st.d) * dir, s[1]));
                        }
                    }
                }
            }
        }
    }
    (ties, bad)
}

/// 삼각형을 자르는 셈의 오차.
const TIE_SLACK: f64 = 0.002;
/// 침목 하나: 달리는 거리, 옆 거리, 옆으로 잰 길이의 반, 1 m 옆으로 가며 앞으로 나가는 거리.
type Laid = [f64; 4];
/// 행렬 `e`로 놓인 침목. `d`는 그 가운데의 거리다.
fn laid_tie(c: &Course, d: f64, e: &[f64; 16]) -> Laid {
    let (p, sign) = (c.frame(d), c.layout_sign(d));
    let across = p.flat((e[14] - p.z) * p.dx - (e[12] - p.x) * p.dz) * sign;
    let (side, ahead) = ((e[2] * p.dx - e[0] * p.dz) * sign, e[0] * p.dx + e[2] * p.dz);
    [d, across, side.abs() / 2., if side.abs() > 1e-6 { ahead / side } else { 0. }]
}
/// `stone`이 이 침목의 윗면보다 가장 높이 솟은 만큼과 그 자리, 견준 자리의 수.
///
/// 비스듬한 침목은 끝으로 갈수록 앞이나 뒤에 있다. 두정의 건넘선에서는 끝이 0.22 m 앞이라, 가운데의 앞뒤 0.1 m만 보면 끝에서 윗면 대신
/// 낮은 옆면을 읽어 멀쩡한 자갈이 솟은 것으로 나왔다. 자리마다 침목의 중심선에서 0.1 m 안을 본다.
fn stone_over_tie(built: &Stretch, [d, across, half, lean]: Laid, stone: Mat) -> ([f64; 2], usize) {
    /// 침목의 윗면을 찾는 앞뒤 거리.
    const NEAR: f64 = 0.1;
    /// 다른 높이에 놓인 선로의 것은 견주지 않는다.
    const APART: f64 = 0.1;
    let top = |cuts: &[[[f64; 2]; 2]], x: f64| {
        let here = cuts.iter().filter(|[p, q]| p[0] < x && x < q[0]);
        here.map(|[p, q]| p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0])).fold(f64::NEG_INFINITY, f64::max)
    };
    let step = NEAR.max(half * lean.abs()) / 2.;
    let ties = [-2., -1., 0., 1., 2.].map(|k| (k * step, built.across(d + k * step, |m| m == Mat::SLEEPER)));
    let stone = built.across(d, |m| m == stone);
    let (mut worst, mut seen) = ([0., 0.], 0);
    // 끝의 비스듬한 옆면은 뺀다.
    let reach = half - 0.03;
    for x in (0..).map(|k| across - reach + f64::from(k) * 0.05).take_while(|x| *x < across + reach) {
        let near = ties.iter().filter(|(k, _)| (k - (x - across) * lean).abs() < NEAR + 1e-9);
        let tie = near.map(|(_, cuts)| top(cuts, x)).fold(f64::NEG_INFINITY, f64::max);
        let over = top(&stone, x) - tie;
        if over.abs() < APART {
            seen += 1;
            if over > worst[0] {
                worst = [over, x];
            }
        }
    }
    (worst, seen)
}

/// `stone_over_tie`가 곧은 침목과 비스듬한 침목에서 모두, 침목보다 낮은 자갈은 그냥 두고 솟은 자갈은 어느 끝에서나 잡는다.
#[test]
fn stones_over_a_leaning_tie_are_still_found() {
    use seoul_port::geom::Matrix4;
    use seoul_port::scene::ballast::leaning_sleeper;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let (plan, tracks) = departure(&db(), "K1S", 0, 1., None, None);
    let c = Arc::new(Course::new(&plan.line, 1., &tracks));
    // 캔트가 없고 배치대로 놓인 자리.
    let plain = |d: &f64| {
        let p = c.frame(*d);
        p.roll.abs() < 1e-6 && [-2., 2.].iter().all(|x| (p.onto(*x) - x).abs() < 1e-6)
    };
    let d = (100..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).find(plain).expect("곧은 자리가 없다");
    for lean in [0., 0.18, -0.18] {
        for side in [-1., 1.] {
            // 침목의 끝 0.4 m에 놓인 자갈의 윗면. 거기서 침목의 윗면은 -0.161~-0.179 m다.
            for (level, risen) in [(-0.184, false), (-0.150, true)] {
                let b = Batch::new(&c, &kit, "");
                leaning_sleeper(&b, d, 0., 0., 0.751, lean, &|q| q);
                b.box_(Mat::STONE, d, side * 1.1, level - 0.1, 0.4, 0.2, 1., 0xffffff);
                let model = b.finish();
                let sleepers = model.draws.iter().filter(|d| d.material == Mat::SLEEPER);
                let ties: Vec<Laid> = sleepers
                    .flat_map(|s| s.instances.iter().map(move |i| (s.node, i)))
                    .map(|(node, i)| laid_tie(&c, d, &Matrix4::new().multiply_matrices(model.world(node), i.matrix()).elements))
                    .collect();
                assert_eq!(ties.len(), 1);
                assert!((ties[0][3].abs() - f64::abs(lean)).abs() < 1e-3, "{:?}", ties[0]);
                let ([over, x], seen) = stone_over_tie(&Stretch::new(&model, &c, d - 5., d + 5.), ties[0], Mat::STONE);
                assert!(seen > 4, "{lean} {side}: {seen}");
                assert_eq!(over > TIE_SLACK, risen, "기울기 {lean}, 쪽 {side}, 윗면 {level}: {x:.2} m에서 {:.1} mm", over * 1000.);
            }
        }
    }
}

/// 선로가 갈라지고 건넘선이 지나는 곳에서, 옆 선로의 자갈이 침목 위로 솟지 않는다. 수원 북쪽에서 두 선로가 0.8~1.6 m 벌어지는 동안
/// 자갈이 침목의 낮은 가운데를 1.1 cm 덮어, 침목을 끊는 밝은 줄이 두 가닥 보였다. 천안과 두정의 건넘선 옆에는 그 뒤에도 남아 있었다.
#[test]
fn ballast_stays_below_the_ties_where_roads_part() {
    use seoul_port::geom::Matrix4;
    use seoul_port::material::mat;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let crossed = [("P168", [-985., -805.]), ("P168", [-645., -540.]), ("P157", [-155., -110.]), ("P157", [130., 208.])];
    let last = FILES.net.iter().find(|l| l.code == "K1S").unwrap().stops.len() - 1;
    let (mut seen, mut bad) = (0, vec![]);
    for (dir, start) in [(1., 0), (-1., last)] {
        let (plan, tracks) = departure(&db(), "K1S", start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        for (code, ends) in SHARED_TIES.iter().chain(&crossed) {
            let st = c.stations.iter().find(|s| s.stop.code == *code).unwrap();
            let [p, q] = ends.map(|t| st.d + t * dir);
            let (lo, hi) = (p.min(q), p.max(q));
            for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
                let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                let model = track_section(&c, &kit, a, z).model;
                let mut rows: Vec<Laid> = vec![];
                let sleepers = model.draws.iter().filter(|d| d.material == Mat::SLEEPER);
                for (node, instance) in sleepers.flat_map(|d| d.instances.iter().map(move |i| (d.node, i))) {
                    let e = Matrix4::new().multiply_matrices(model.world(node), instance.matrix()).elements;
                    let mut d = (a + z) / 2.;
                    for _ in 0..8 {
                        let p = c.frame(d);
                        d += (e[12] - p.x) * p.dx + (e[14] - p.z) * p.dz;
                    }
                    let tie = laid_tie(&c, d, &e);
                    if (lo..=hi).contains(&d) && (a + 0.5..z - 0.5).contains(&d) && tie[2] > 1. && tie[1].abs() < 32. {
                        rows.push(tie);
                    }
                }
                let built = Stretch::new(&model, &c, a, z);
                for tie in rows {
                    let ([over, x], compared) = stone_over_tie(&built, tie, mat("track-ballast"));
                    seen += compared;
                    if over > TIE_SLACK {
                        bad.push(format!("{dir:+} {} {:+.1} m: 옆 {x:+.1} m에서 {:.1} mm", st.stop.name, (tie[0] - st.d) * dir, over * 1000.));
                    }
                }
            }
        }
    }
    println!("견준 자리 {seen}, 솟은 침목 {}", bad.len());
    assert!(seen > 20_000, "{seen}");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// `lo`에서 `hi`까지에 걸친 토막의 본선 자갈을 땅에서 잰 삼각형. 옮김을 거치지 않은 자리로 견준다.
fn ballast_faces(c: &Arc<Course>, lo: f64, hi: f64) -> Vec<[[f64; 3]; 3]> {
    use seoul_port::geom::Matrix4;
    use seoul_port::material::mat;
    use seoul_port::model::Shape;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let mut faces: Vec<[[f64; 3]; 3]> = vec![];
    for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
        let model = track_section(c, &kit, i as f64 * SECTION, (i + 1) as f64 * SECTION).model;
        for draw in model.draws.iter().filter(|d| d.material == mat("track-ballast") && d.instances.is_empty()) {
            let Shape::Standard(g) = &draw.shape else { continue };
            let world: Matrix4 = model.world(draw.node);
            let points: Vec<[f64; 3]> = g
                .vertices
                .iter()
                .map(|v| {
                    let mut p = v.p();
                    p.apply_matrix4(world);
                    [p.x, p.y, p.z]
                })
                .collect();
            faces.extend(g.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| points[i as usize])));
        }
    }
    faces
}
/// 땅의 한 점 `[x, z]` 위에서 가장 높은 면의 높이. 면이 없으면 음의 무한대다.
fn highest(faces: &[[[f64; 3]; 3]], at: [f64; 2]) -> f64 {
    let top = faces.iter().filter_map(|[a, b, c]| {
        let area = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        let [u, v, w] = [a, b, c].map(|p| [p[0], p[2]]);
        let whole = area(u, v, w);
        let k = [area(at, v, w), area(u, at, w), area(u, v, at)].map(|k| k / whole);
        (whole.abs() > 1e-9 && k.iter().all(|k| *k >= 0.)).then(|| k[0] * a[1] + k[1] * b[1] + k[2] * c[1])
    });
    top.fold(f64::NEG_INFINITY, f64::max)
}

/// 구일의 고가에서 승강장 끝을 지날 때, 밑을 비껴 지나는 급행 때문에 자갈 어깨가 눕거나 끌려가 콘크리트가 드러나지 않는다.
/// 침목 끝에서 0.3 m 밖의 마루는 양쪽 모두 레일보다 0.08 m 낮다(ballast/section.rs의 `HEAP_PROFILE`).
#[test]
fn the_shoulders_at_guil_go_on_over_the_express_road() {
    const CREST: [f64; 2] = [1.54, -0.08];
    let (plan, tracks) = departure(&db(), "K1", 0, 1., None, None);
    let c = Arc::new(Course::new(&plan.line, 1., &tracks));
    let at = c.stations.iter().find(|s| s.stop.code == "142").unwrap().d;
    let (lo, hi) = (at - 115., at - 60.);
    let faces = ballast_faces(&c, lo, hi);
    let mut bad = vec![];
    for d in (0..).map(|i| lo + f64::from(i) * 0.25).take_while(|d| *d < hi) {
        let p = c.frame(d);
        for x in [-CREST[0], CREST[0]] {
            let top = highest(&faces, [p.x - p.dz * x, p.z + p.dx * x]) - p.y - x * p.roll.sin();
            if (top - CREST[1]).abs() > 0.02 {
                bad.push(format!("{:+.2} m, 옆 {x:+.2} m: 마루의 높이 {top:+.3}", d - at));
            }
        }
    }
    assert!(!faces.is_empty());
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 구일의 구로 쪽에서 급행 하행은 8.8 m 위의 완행 하행 밑을 비껴 지난다. 높이가 다른 두 선로는 분기기의 긴 침목을 함께 쓰지 않는다.
/// 급행 장면에서 침목이 고가의 선로 쪽으로 뻗어 자갈 밖으로 나오고, 그 선로의 받침이 급행의 두 레일 사이에 놓였다.
#[test]
fn ties_at_guil_do_not_reach_for_the_road_overhead() {
    use seoul_port::geom::Matrix4;
    /// 역에서 하행으로 잰 두 끝. 급행이 완행에서 2.47 m 안에 있는 구간은 약 -201~-107 m다(셈).
    const CROSSING: [f64; 2] = [-230., -60.];
    /// 보통 침목의 길이와, 받침의 너비.
    const TIE: f64 = 2.47;
    const PAD: f64 = 0.169;
    const RAIL: f64 = 0.751;
    /// 굽은 곳에서 선로가 기울어 침목과 받침이 옆으로 가는 몫.
    const SLACK: f64 = 0.06;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let all = trains("K1");
    let mut bad = vec![];
    for dir in [1., -1.] {
        let express = |t: &&Train| t.dir == dir && t.booking.as_ref().is_some_and(|b| b.run.type_ == "급행");
        let local = all.iter().find(|t| t.dir == dir && t.booking.is_none()).unwrap();
        for train in [local, all.iter().find(express).unwrap()] {
            let (plan, tracks) = departure(&db(), "K1", train.index, dir, train.booking.as_ref(), None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let at = c.stations.iter().find(|s| s.stop.code == "142").unwrap().d;
            let [p, q] = CROSSING.map(|t| at + t * dir);
            let (lo, hi) = (p.min(q), p.max(q));
            let (mut ties, mut pads) = (0, 0);
            for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
                let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                let model = track_section(&c, &kit, a, z).model;
                let parts = model.draws.iter().filter(|d| d.material == Mat::SLEEPER || d.material == Mat::RUBBER);
                for (draw, instance) in parts.flat_map(|d| d.instances.iter().map(move |i| (d, i))) {
                    let e = Matrix4::new().multiply_matrices(model.world(draw.node), instance.matrix()).elements;
                    let wide = e[0].hypot(e[1]).hypot(e[2]);
                    let mut d = (a + z) / 2.;
                    for _ in 0..8 {
                        let p = c.frame(d);
                        d += (e[12] - p.x) * p.dx + (e[14] - p.z) * p.dz;
                    }
                    let p = c.frame(d);
                    let (across, y) = ((e[14] - p.z) * p.dx - (e[12] - p.x) * p.dz, e[13] - p.y);
                    if !(lo..=hi).contains(&d) || across.abs() > 32. {
                        continue;
                    }
                    let place = || format!("{} {:+.1} m: 옆 {across:+.2} m, 높이 {y:+.2} m, 너비 {wide:.2} m", train.name, (d - at) * dir);
                    if draw.material == Mat::SLEEPER && wide > 2. {
                        ties += 1;
                        if wide > TIE + 0.01 {
                            bad.push(format!("긴 침목 {}", place()));
                        }
                    }
                    // 달리는 선로의 받침.
                    if draw.material == Mat::RUBBER && (wide - PAD).abs() < 0.002 && across.abs() < 2.4 && (-0.4..0.).contains(&y) {
                        pads += 1;
                        if (across.abs() - RAIL).abs() > SLACK {
                            bad.push(format!("레일 밖의 받침 {}", place()));
                        }
                    }
                }
            }
            println!("{}: 침목 {ties}개, 달리는 선로의 받침 {pads}개", train.name);
            // 상행 급행의 장면은 하행 급행의 것이고, 거기서 상행의 선로는 받침 없는 조각이다(`beside::piece`).
            assert!(ties > 200 && (dir < 0. || pads > 200), "{}: {ties} {pads}", train.name);
        }
    }
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}

/// 수원의 북쪽 끝에서 8번의 자갈은 제 선로의 폭 안에 있다. 배치에서 7번이 가까워 침목 끝 밖의 자갈이 그쪽으로 2.7 m까지 끌려가,
/// 땅에서 4~4.6 m 떨어진 7번의 침목을 덮었다. 마루는 구일과 같이 두 쪽 모두 침목 끝에서 0.3 m 밖에 있다.
#[test]
fn the_ballast_at_suwon_stays_beside_its_own_road() {
    const CREST: [f64; 2] = [1.54, -0.08];
    /// 단면의 끝은 2.04 m다. 그 밖에서 7번의 가운데까지 1호선이 까는 자갈은 없다.
    const BARE: [f64; 5] = [2.2, 2.6, 3., 3.5, 4.];
    let (plan, tracks) = departure(&db(), "K1S", 0, 1., None, None);
    let c = Arc::new(Course::new(&plan.line, 1., &tracks));
    let at = c.stations.iter().find(|s| s.stop.code == "P155").unwrap().d;
    let (lo, hi) = (at - 150., at - 30.);
    let faces = ballast_faces(&c, lo, hi);
    let mut bad = vec![];
    for d in (0..).map(|i| lo + f64::from(i) * 0.5).take_while(|d| *d < hi) {
        let (p, sign) = (c.frame(d), c.layout_sign(d));
        // 상행이 서는 8번의 땅 위의 자리. 7번은 그 왼쪽에 있다.
        let road = p.onto(gap_at(&c, d) * sign) * sign;
        let top = |x: f64| {
            let across = (road + x) * sign;
            highest(&faces, [p.x - p.dz * across, p.z + p.dx * across]) - p.y - c.beside(d)
        };
        for x in [-CREST[0], CREST[0]] {
            let here = top(x) - x * sign * p.roll.sin();
            if (here - CREST[1]).abs() > 0.02 {
                bad.push(format!("{:+.1} m, 8번에서 {x:+.2} m: 마루의 높이 {here:+.3}", d - at));
            }
        }
        for x in BARE {
            let here = top(-x);
            if here.is_finite() {
                bad.push(format!("{:+.1} m, 8번에서 {:+.2} m: 7번 쪽으로 나간 자갈의 높이 {here:+.3}", d - at, -x));
            }
        }
    }
    assert!(!faces.is_empty());
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}

/// 검사에 걸렸던 자리만 다시 본다: 계통, 열차의 번호(비면 방향의 기본 열차), 방향, 역, 거기서 잰 두 끝.
const ONCE_BARE: [(&str, &str, f64, &str, [f64; 2]); 17] = [
    ("K1", "", 1., "구일", [-112., -98.]),
    // 대피선에서 떠나는 완행이다. 본선에 붙는 목에서 제 레일이 8 m 빈 것으로 나왔다.
    ("Kc", "K5015", 1., "국수", [315., 337.]),
    ("Kf", "K8056", -1., "평내호평", [250., 275.]),
    ("K1S", "K1902", -1., "대방", [60., 220.]),
    ("K1S", "K1945", 1., "대방", [-220., -40.]),
    ("K1S", "K1945", 1., "대방", [20., 220.]),
    // 한강 구내의 배치가 끝나고 열린 구간의 본선이 시작하는 자리. 한쪽 레일이 4.5 m까지 빈 것으로 세던 것은
    // 시험이 비스듬한 선로의 옆 거리를 0.07 m까지 잘못 읽은 탓이었다(clearance.rs의 `Stretch::local`).
    ("K1S", "K1902", -1., "노량진", [-520., -450.]),
    ("K1S", "K1945", 1., "노량진", [450., 520.]),
    // 신길 앞
    ("K1S", "K1945", 1., "신길", [-230., -10.]),
    // 영등포와 신도림 사이. 5번으로 가는 선로가 본선에서 1.3 m 안에 있는 동안 두 선로가 침목을 함께 쓴다. 본선에 보통 침목만
    // 놓여 5번 선로의 바깥 레일 밑이 8~9 m 비어 있었다. 세 줄은 같은 자리를 세 열차에서 본 것이다.
    ("K1G", "K7001", 1., "영등포", [600., 720.]),
    ("K1G", "K7002", -1., "신도림", [890., 1000.]),
    ("K1S", "K1902", -1., "신도림", [890., 1000.]),
    // 서울 급행이 완행과 비스듬히 엇갈리는 나머지. 침목이 206 m와 339 m까지 빈 것으로 세던 것은 시험이 완행에 직각으로 읽은 탓으로
    // 보았으나, 시험을 고친 뒤에 다시 잰 적이 없었다. 수원은 8번의 북쪽 끝이고, 남영은 X자 건넘선의 바로 남쪽이다.
    ("K1S", "K1902", -1., "대방", [220., 870.]),
    ("K1S", "K1945", 1., "노량진", [620., 1280.]),
    ("K1S", "K1902", -1., "수원", [55., 115.]),
    ("K1S", "K1902", -1., "남영", [870., 930.]),
    // 강동에서 마천으로 갈라진 뒤.
    ("K5M", "", 1., "강동", [295., 330.]),
];
/// 달리는 선로의 레일이 `STEP`마다 한 곳도 비지 않아야 하는 역. 5.5~8 m가 비었던 곳이라, `SHORT`까지 봐주면 절반쯤 되돌아가도
/// 모른다. 뒤의 값은 옆에 나란한 선로의 레일도 보는가이다. 구일의 옆 선로는 8.8 m 아래의 급행이라 보지 않는다.
const WHOLE: [(&str, bool); 3] = [("국수", true), ("평내호평", true), ("구일", false)];
/// `siding_at`의 선로에 두 레일이 다 있는가.
fn beside_there(c: &Course, built: &Stretch, d: f64) -> bool {
    let (x, half) = (siding_at(c, d), (c.line.train.gauge + 0.067) / 2.);
    let heads = built.across(d, |m| m == Mat::CHROME);
    let head = |x: f64| heads.iter().any(|s| s[0][0] - 0.05 < x && s[1][0] + 0.05 > x && s[0][1].max(s[1][1]).abs() < CANT);
    x.abs() > half && head(x - half) && head(x + half)
}
/// 레일이나 침목이 `SHORT`보다 길게 비지 않고, 국수, 구일, 평내호평에서는 체결구가 놓이는 자리가 땅에서도 레일 밑이다.
/// 온 노선을 재는 위의 시험은 30분이 넘게 걸린다.
#[test]
fn places_once_bare_have_rails_and_ties() {
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let mut bad = vec![];
    for (key, number, dir, name, [from, to]) in ONCE_BARE {
        let booking = (!number.is_empty()).then(|| {
            let found = [0., 1.].into_iter().find_map(|day| {
                let file = seoul_port::seoul::city::read(&format!("data/{}", runs_file(key, day))).unwrap();
                let runs = read_runs(&file, key).unwrap();
                let run = runs.iter().find(|r| r.number == number)?.clone();
                Some(Booking { run, day, at: 0, runs })
            });
            found.unwrap_or_else(|| panic!("{number} 열차가 시각표에 없음"))
        });
        let index = booking.as_ref().map_or(0, |b| b.run.calls[0].station as usize);
        let (plan, tracks) = departure(&db(), key, index, dir, booking.as_ref(), None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let what = format!("{key} {number} {name} {from:+}~{to:+} m");
        let st = c.stations.iter().find(|s| s.stop.name == name).unwrap_or_else(|| panic!("{what}: 역이 없음"));
        let (at, before) = (st.d, bad.len());
        let (lo, hi) = ((at + from).max(0.), (at + to).min(c.length));
        let mut gaps = Gaps::default();
        let whole = WHOLE.iter().find(|w| w.0 == name);
        let mut seen = 0;
        for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
            let build = |i: usize| track_section(&c, &kit, i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION)).model;
            let around = [build(i.saturating_sub(1)), build(i + 1)];
            let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
            let built = Stretch::beside(&build(i), &[&around[0], &around[1]], &c, a, z);
            for d in (0..).map(|j| a + STEP / 2. + f64::from(j) * STEP).take_while(|d| *d < z).filter(|d| (lo..=hi).contains(d)) {
                let [rail, tie, _] = there(&c, &built, d);
                if let Some((_, both)) = whole {
                    seen += 1;
                    if !rail {
                        bad.push(format!("{what}: {:+.1} m에 제 레일이 없음", d - at));
                    }
                    if *both && !beside_there(&c, &built, d) {
                        bad.push(format!("{what}: {:+.1} m에 옆 선로({:+.2} m)의 레일이 없음", d - at, siding_at(&c, d)));
                    }
                }
                gaps.note(&c, &what, [rail, tie, true], d, &mut bad);
            }
        }
        for k in 0..NAMES.len() {
            gaps.flush(&c, &what, k, &mut bad);
        }
        assert!(whole.is_none() || seen >= 13, "{what}: {seen}곳만 봄");
        // 경부 본선은 옮김의 목록에 없고 체결구를 땅에서 재어 놓으므로(askew.rs) 여기서 보지 않는다. 강동은 침목만 묻는다.
        if matches!(key, "K1S" | "K1G" | "K5M") {
            eprintln!("{what}: 걸린 곳 {}", bad.len() - before);
            continue;
        }
        // 침목은 0.625 m마다 있다(way.rs).
        let (rail, mut worst) = ((c.line.train.gauge + 0.067) / 2., 0f64);
        for d in ((lo / 0.625).ceil() as i64..=(hi / 0.625) as i64).map(|i| i as f64 * 0.625) {
            let p = c.frame(d);
            for x in [-rail, rail] {
                let off = (p.onto(x) - x).abs();
                worst = worst.max(off);
                if off > 0.01 {
                    bad.push(format!("{what}: {:+.2} m의 체결구가 레일에서 {off:.3} m", d - at));
                }
            }
        }
        eprintln!("{what}: 걸린 곳 {}, 체결구의 가장 큰 어긋남 {worst:.3} m", bad.len() - before);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 한강 구내의 배치가 끝나는 노량진 +460 m의 앞뒤에서 침목은 저마다 제 선로에 직각이고, 0.6 m 남짓마다 한 벌씩 있다. 완행과 15도로
/// 갈라지는 경부 본선의 침목이 완행에 직각이었고, 본선 하행의 것은 같은 자리에 두 벌이었다. 어느 열차에서나 같은 장면이다.
#[test]
fn ties_south_of_noryangjin_lie_square_to_their_own_road() {
    use seoul_port::geom::Matrix4;
    /// 급행과 본선에 붙는 두 측선이 끝난 뒤(셈으로 +326 m)부터 배치가 끝난 뒤까지.
    const PLACE: [f64; 2] = [385., 485.];
    /// `askew::sleeper`가 다 돌리는 기울기(0.16)보다 넉넉히 비스듬한 선로만 각을 잰다.
    const SLANT: f64 = 0.2;
    /// 침목의 축과 선로가 직각에서 벗어나는 각(라디안). 고치기 전에는 0.26이었다.
    const OFF: f64 = 0.01;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let mut bad = vec![];
    for key in ["K1", "K1S"] {
        let all = trains(key);
        for dir in [1., -1.] {
            let plain = all.iter().find(|t| t.dir == dir && t.booking.is_none());
            let limited = if dir > 0. { "K1945" } else { "K1902" };
            let quick = all.iter().find(|t| {
                t.dir == dir && t.booking.as_ref().is_some_and(|b| if key == "K1S" { b.run.number == limited } else { b.run.type_ == "급행" })
            });
            for train in [plain, quick] {
                let train = train.unwrap_or_else(|| panic!("{key} {dir:+}: 열차가 없음"));
                let (plan, tracks) = departure(&db(), key, train.index, dir, train.booking.as_ref(), None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let at = c.stations.iter().find(|s| s.stop.name == "노량진").unwrap().d;
                let [p, q] = PLACE.map(|t| at + t * dir);
                let (lo, hi) = (p.min(q), p.max(q));
                // 침목의 달리는 거리, 가운데 `[x, z]`, 긴 축의 방향.
                let mut ties: Vec<(f64, [f64; 2], [f64; 2])> = vec![];
                for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
                    let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                    let model = track_section(&c, &kit, a, z).model;
                    let sleepers = model.draws.iter().filter(|d| d.material == Mat::SLEEPER);
                    for (node, instance) in sleepers.flat_map(|d| d.instances.iter().map(move |i| (d.node, i))) {
                        let e = Matrix4::new().multiply_matrices(model.world(node), instance.matrix()).elements;
                        let wide = e[0].hypot(e[1]).hypot(e[2]);
                        let mut d = (a + z) / 2.;
                        for _ in 0..8 {
                            let p = c.frame(d);
                            d += (e[12] - p.x) * p.dx + (e[14] - p.z) * p.dz;
                        }
                        if wide > 2. && (lo - 1. ..hi + 1.).contains(&d) {
                            ties.push((d, [e[12], e[14]], [e[0] / wide, e[2] / wide]));
                        }
                    }
                }
                let (mut seen, mut slanted, mut worst) = (0, 0, 0f64);
                for (n, (d, [x, z], axis)) in ties.iter().enumerate().filter(|(_, t)| (lo..hi).contains(&t.0)) {
                    seen += 1;
                    let place = || format!("{} {:+.1} m", train.name, (d - at) * dir);
                    let others = ties.iter().enumerate().filter(|(m, _)| *m != n).map(|(_, t)| [t.1[0] - x, t.1[1] - z]);
                    // 옆 선로는 3 m 넘게 떨어져 있어, 1 m 안의 것은 제 선로의 앞뒤 침목이다.
                    let near: Vec<[f64; 2]> = others.filter(|v| v[0].hypot(v[1]) < 1.).collect();
                    if near.len() != 2 || near.iter().any(|v| v[0].hypot(v[1]) < 0.5) {
                        let far: Vec<f64> = near.iter().map(|v| v[0].hypot(v[1])).collect();
                        bad.push(format!("{}: 앞뒤 침목까지 {far:.2?}", place()));
                        continue;
                    }
                    // 앞 침목에서 뒤 침목으로 가는 것이 선로의 방향이다.
                    let way = [near[1][0] - near[0][0], near[1][1] - near[0][1]];
                    let long = way[0].hypot(way[1]);
                    let p = c.frame(*d);
                    if ((way[1] * p.dx - way[0] * p.dz) / (way[0] * p.dx + way[1] * p.dz)).abs() < SLANT {
                        continue;
                    }
                    slanted += 1;
                    let off = ((way[0] * axis[0] + way[1] * axis[1]) / long).abs();
                    worst = worst.max(off);
                    if off > OFF {
                        bad.push(format!("{}: 직각에서 {off:.3}", place()));
                    }
                }
                println!("{}: 침목 {seen}개, 비스듬한 선로의 것 {slanted}개, 직각에서 {worst:.4}", train.name);
                // 여섯 선로에 0.625 m마다 있고, 셈으로는 그 가운데 본선 둘의 60 m 남짓이 비스듬하다.
                assert!(seen > 800 && slanted > 120, "{}: {seen} {slanted}", train.name);
            }
        }
    }
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}
