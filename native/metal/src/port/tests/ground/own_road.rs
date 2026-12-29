//! 모든 계통의 모든 종별이 달리는 자리에 선로가 그려져 있는지 1 m마다 본다. 레일, 침목(콘크리트 받침
//! 포함), 전차선을 따로 센다. 그림은 그리지 않고 `track_section`이 지은 삼각형만 읽는다.
//! `cargo test --release -p seoul-port --test ground own_road -- --nocapture`
//! PLACES=K9,Kd처럼 적으면 그 계통만 본다.
use super::clearance::Stretch;
use super::{FILES, db, lines};
use seoul_port::course::Course;
use seoul_port::material::{Mat, Surfaces};
use seoul_port::model::Model;
use seoul_port::scene::way::{far_siding_at, gap_at, laid, siding_at, track_section};
use seoul_port::seoul::map::l1::{crossovers, road_kind, south_turn};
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

/// `d`에서 레일, 침목, 전차선이 있는가. 재지 않는 것은 있다고 한다.
fn there(c: &Course, built: &Stretch, d: f64) -> [bool; 3] {
    let train = &c.line.train;
    // 고무바퀴와 자기부상에는 레일이 없다.
    let rails = !["Kj", "Kn", "Kp"].contains(&train.code.as_str());
    let half = (train.gauge + 0.067) / 2.;
    let covers = |s: &[[f64; 2]; 2], x: f64| s[0][0] - 0.05 < x && s[1][0] + 0.05 > x;
    // 줄기의 옆 선로를 달리는 열차의 단면은 제 선로가 아니라 줄기에 직각이다. 대방의 서울 급행은 완행과 15도로 엇갈려,
    // 제 선로에 직각인 침목의 양 끝이 단면에서 0.4 m 앞뒤에 있다. 레일마다 그만큼 옮겨 본다.
    let (p, side) = (c.frame(d), c.layout_sign(d));
    let (q, r) = (c.frame(d - 1.), c.frame(d + 1.));
    let (u, v) = (r.x - q.x, r.z - q.z);
    let lean = (v * p.dx - u * p.dz) / (u * p.dx + v * p.dz) * side;
    // 두 레일이 땅에 있어야 할 자리를 `Stretch`의 좌표로.
    let roads = [-half, half].map(|x| (x, p.flat(x * side) * side));
    // `x`에서의 높이.
    let level = |s: &[[f64; 2]; 2], x: f64| {
        let [[p, y], [q, v]] = *s;
        let t = if q - p > 1e-6 { ((x - p) / (q - p)).clamp(0., 1.) } else { 1. };
        y + (v - y) * t
    };
    let (mut rail, mut tie) = (true, true);
    if rails {
        let heads = built.across(d, |m| m == Mat::CHROME);
        rail = roads.iter().all(|&(_, x)| {
            heads
                .iter()
                .any(|s| covers(s, x) && s[0][1].max(s[1][1]).abs() < CANT)
        });
        tie = (0..=(TIE * 8.) as usize).any(|i| {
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
        });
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
    for i in (lo / SECTION) as usize..=((hi / SECTION) as usize).min(last) {
        let (a, z) = span(i);
        if !seen.insert(signature(&c, &train.kind, a, z)) {
            continue;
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
        let built = Stretch::beside(&models[&i], &around, &c, a, z);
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
        for train in &trains {
            if catch_unwind(AssertUnwindSafe(|| {
                ride(&key, train, &kit, &mut seen, &mut out)
            }))
            .is_err()
            {
                out.push(format!("{} | 짓다가 멈춤", train.name));
            }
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

/// 두정과 천안의 건넘선 여섯, 두정의 두 갈래에서 두 레일 밑에는 어디에나 침목이 있다. 본선의 침목 끝에서 0.8 m까지 벗어난 채
/// 7~20 m씩 비어 있었다.
#[test]
fn crossovers_rest_on_ties() {
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let places = [("P168", [-985., -805.]), ("P168", [-645., -500.]), ("P168", [155., 192.]), ("P169", [-445., -374.]), ("P169", [265., 351.])];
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
        assert_eq!(seen.len(), 8, "{dir:+}: {seen:?}");
    }
    assert!(bad.is_empty(), "{bad:#?}");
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

/// 검사에 걸렸던 자리만 다시 본다: 계통, 열차의 번호(비면 방향의 기본 열차), 방향, 역, 거기서 잰 두 끝.
const ONCE_BARE: [(&str, &str, f64, &str, [f64; 2]); 8] = [
    ("K1", "", 1., "구일", [-112., -98.]),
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
];
/// 레일이나 침목이 `SHORT`보다 길게 비지 않고, 구일과 평내호평에서는 체결구가 놓이는 자리가 땅에서도 레일 밑이다. 온 노선을 재는 위의 시험은
/// 30분이 넘게 걸린다.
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
        for i in (lo / SECTION) as usize..=(hi / SECTION) as usize {
            let build = |i: usize| track_section(&c, &kit, i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION)).model;
            let around = [build(i.saturating_sub(1)), build(i + 1)];
            let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
            let built = Stretch::beside(&build(i), &[&around[0], &around[1]], &c, a, z);
            for d in (0..).map(|j| a + STEP / 2. + f64::from(j) * STEP).take_while(|d| *d < z).filter(|d| (lo..=hi).contains(d)) {
                let [rail, tie, _] = there(&c, &built, d);
                gaps.note(&c, &what, [rail, tie, true], d, &mut bad);
            }
        }
        for k in 0..NAMES.len() {
            gaps.flush(&c, &what, k, &mut bad);
        }
        // 경부 본선은 옮김의 목록에 없고 체결구를 땅에서 재어 놓으므로(askew.rs) 여기서 보지 않는다.
        if key == "K1S" {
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
