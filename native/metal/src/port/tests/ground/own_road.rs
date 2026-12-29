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
use seoul_port::seoul::map::l1::{road_kind, south_turn};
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

/// `d`에서 레일, 침목, 전차선이 있는가. 재지 않는 것은 있다고 한다.
fn there(c: &Course, built: &Stretch, d: f64) -> [bool; 3] {
    let train = &c.line.train;
    // 고무바퀴와 자기부상에는 레일이 없다.
    let rails = !["Kj", "Kn", "Kp"].contains(&train.code.as_str());
    let half = (train.gauge + 0.067) / 2.;
    let covers = |s: &[[f64; 2]; 2], x: f64| s[0][0] - 0.05 < x && s[1][0] + 0.05 > x;
    // `x`에서의 높이.
    let level = |s: &[[f64; 2]; 2], x: f64| {
        let [[p, y], [q, v]] = *s;
        let t = if q - p > 1e-6 { ((x - p) / (q - p)).clamp(0., 1.) } else { 1. };
        y + (v - y) * t
    };
    let (mut rail, mut tie) = (true, true);
    if rails {
        let heads = built.across(d, |m| m == Mat::CHROME);
        rail = [-half, half].iter().all(|&x| {
            heads
                .iter()
                .any(|s| covers(s, x) && s[0][1].max(s[1][1]).abs() < CANT)
        });
        tie = (0..=(TIE * 8.) as usize).any(|i| {
            let beds = built.across(d - TIE + i as f64 / 4., |m| {
                m == Mat::SLEEPER || m == Mat::CEMENT
            });
            // 캔트가 있는 곳에서는 바닥이 레일과 함께 기운다. 두 레일의 머리를 잇는 선에서 잰다.
            [-half, half].iter().all(|&x| {
                let head = heads.iter().filter(|s| covers(s, x)).map(|s| level(s, x));
                let head = head.filter(|y| y.abs() < CANT).fold(f64::NAN, f64::max);
                let head = if head.is_nan() { 0. } else { head };
                beds.iter()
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
