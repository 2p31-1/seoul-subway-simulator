//! 상행 열차가 보는 역과 하행 열차가 보는 역을 견준다. 같은 역을 두 `Course`로 지어, 만든
//! 모형의 점(직접 만든 면은 꼭짓점, 되풀이해 놓은 물건은 저마다의 중심)이 세계 좌표에서
//! 같은 곳에 있는지 본다. 승강장, 지붕, 벽, 기둥, 계단, 스크린도어, 의자, 표지가 모두 든다.
//! 화면에 적힌 글과 색은 견주지 않는다.
//! 지금 다른 역은 station_models.tsv에 다른 점의 몫과 까닭을 적어 둔다. 거기 없는 역이 다르거나,
//! 적힌 역이 더 달라지면 실패한다. `KEEP=까닭`을 주면 지금 결과로 목록을 고친다. 새로 넣는 줄에만
//! 그 까닭을 적고, 같아진 역은 뺀다. 모든 역이 다른 노선은 역 자리에 `*`를 적은 한 줄로 두고
//! 견주지 않는다. 노선을 한 지도로 옮기면 그 줄을 지우고 남은 역만 적는다.
//! `ONLY=K3 STOPS=교대 OUT=차이.tsv cargo test --release -p seoul-port --test station_models -- --ignored --nocapture`
use seoul_port::course::{Course, Platform};
use seoul_port::geom::{Vector3, v3};
use seoul_port::material::{Material, Surfaces};
use seoul_port::model::{Draw, Model, Shape};
use seoul_port::scene::other_lines::{PARTNERS, apart};
use seoul_port::scene::station::Station;
use seoul_port::scene::way::gap_at;
use seoul_port::seoul::network::{Database, departure, seoul_network};
use seoul_port::seoul::service::{Booking, available, corridor, read_runs, runs_file};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const NEAR: f64 = 0.05;
/// 이보다 적게 다르면 같은 역으로 본다(%).
const SAME: f64 = 0.1;
/// 목록에 적힌 역이 이만큼 더 달라지면 새로 생긴 차이로 본다(%).
const MORE: f64 = 1.;
const LIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/station_models.tsv");

/// 노선과 역마다 다른 점의 몫(%)과 까닭.
type Known = BTreeMap<(String, String), (f64, String)>;
fn known() -> Known {
    let text = std::fs::read_to_string(LIST).unwrap_or_default();
    let row = |line: &str| {
        let v: Vec<_> = line.splitn(4, '\t').map(String::from).collect();
        let [key, stop, share, why] = v.try_into().unwrap_or_else(|_| panic!("station_models.tsv: {line}"));
        assert!(!why.trim().is_empty(), "station_models.tsv: {key} {stop}의 까닭이 없습니다");
        ((key, stop), (share.parse().unwrap(), why))
    };
    text.lines().map(row).collect()
}
/// 목록에 없던 차이와, 목록에서 뺄 수 있는 역.
fn judge(known: &Known, now: &BTreeMap<(String, String), f64>) -> (Vec<String>, Vec<String>) {
    let (mut new, mut gone) = (vec![], vec![]);
    for (at, share) in now {
        if known.contains_key(&(at.0.clone(), "*".into())) {
            if *share < SAME {
                gone.push(format!("{} {}(노선 전체로 적혀 있음)", at.0, at.1));
            }
            continue;
        }
        let name = format!("{} {}", at.0, at.1);
        match known.get(at) {
            None if *share >= SAME => new.push(format!("{name}: {share:.2}%, 목록에 없음")),
            Some((old, _)) if *share > old + MORE => new.push(format!("{name}: {old:.2}%에서 {share:.2}%로 늘어남")),
            Some(_) if *share < SAME => gone.push(name),
            _ => {}
        }
    }
    (new, gone)
}
#[test]
fn only_new_differences_count() {
    let at = |s: &str| ("K1".to_string(), s.to_string());
    let old: Known = [("가", 5.), ("나", 5.), ("다", 5.)].map(|(s, share)| (at(s), (share, "까닭".to_string()))).into();
    let now = [("가", 5.9), ("나", 6.1), ("다", 0.), ("라", 0.05), ("마", 0.1)].map(|(s, share)| (at(s), share)).into();
    let (new, gone) = judge(&old, &now);
    assert_eq!(new, ["K1 나: 5.00%에서 6.10%로 늘어남", "K1 마: 0.10%, 목록에 없음"]);
    assert_eq!(gone, ["K1 다"]);
    // 노선 전체로 적힌 노선은 견주지 않되, 같아진 역은 알린다. 다른 노선에는 미치지 않는다.
    let whole: Known = [(at("*"), (100., "까닭".to_string()))].into();
    let now = [(at("가"), 99.), (at("나"), 0.), (("K2".to_string(), "가".to_string()), 9.)].into();
    let (new, gone) = judge(&whole, &now);
    assert_eq!(new, ["K2 가: 9.00%, 목록에 없음"]);
    assert_eq!(gone, ["K1 나(노선 전체로 적혀 있음)"]);
    known();
}
type Point = (String, Vector3);
/// 벽과 바닥처럼 이어진 면의 꼭짓점은 이름 앞에 이것을 붙여, 낱개로 놓은 물건과 가른다.
const FACE: &str = "면 ";

fn points(model: &Model, kit: &Surfaces, out: &mut Vec<Point>) {
    for draw in &model.draws {
        let Draw { shape, material, instances, node, .. } = draw;
        let Shape::Standard(shape) = shape else { continue };
        let (name, world) = (kit.material(*material).name.to_string(), model.world(*node));
        if instances.is_empty() {
            let at = |p: &[f32; 3]| *v3(p[0] as f64, p[1] as f64, p[2] as f64).apply_matrix4(world);
            out.extend(shape.vertices.iter().map(|v| (format!("{FACE}{name}"), at(&v.position))));
            continue;
        }
        let middle = shape.bounding_box();
        let middle = v3((middle.min.x + middle.max.x) / 2., (middle.min.y + middle.max.y) / 2., (middle.min.z + middle.max.z) / 2.);
        for i in instances {
            out.push((name.clone(), *middle.clone().apply_matrix4(i.matrix()).apply_matrix4(world)));
        }
    }
}
/// 점들과, 타는 승강장 위에 놓인 것.
fn built(c: &Arc<Course>, kit: &Arc<Surfaces>, i: usize, net: &seoul_port::lines::Network) -> (Vec<Point>, Fixtures) {
    let s = Station::new(c, kit, &c.stations[i], net);
    let mut out = vec![];
    for model in s.shaft.iter().chain([&s.model, &s.slide_a.model, &s.slide_b.model, &s.steps.model]) {
        points(model, kit, &mut out);
    }
    let own = on_platform(c, &c.stations[i], &out);
    (out, own)
}
/// 타는 승강장 위에 놓인 것을 재질마다 센 수.
type Fixtures = BTreeMap<String, usize>;
/// 표지의 재질 이름은 `822_18_led`, 차선에서는 `822_5_lane_led`처럼 역과 차례가 앞에 붙는다.
/// 방향마다 달라지는 앞부분을 떼고, 건너편 승강장의 표지도 같은 표지로 센다.
fn plain(name: &str) -> &str {
    let Some((_, rest)) = name.split_once('_') else { return name };
    let Some((index, rest)) = rest.split_once('_') else { return name };
    if index.parse::<u32>().is_err() {
        return name;
    }
    match rest.strip_prefix("lane_").unwrap_or(rest) {
        "farHeader" => "header",
        "farPole" => "pole",
        "farPlatform" => "platform",
        "reverse" => "name",
        "hub-near-1" | "hub-near1" | "hub-far-1" | "hub-far1" => "hub",
        rest => rest.trim_end_matches("-back"),
    }
}
fn on_platform(c: &Course, st: &Platform, points: &[Point]) -> Fixtures {
    // 섬식 승강장은 가운데까지, 상대식은 벽까지.
    // 한가운데 선 기둥과 등은 양쪽에서 모두 센다.
    let width = if st.side > 0. { (gap_at(c, st.d) / 2. - st.edge).max(2.5) + 0.1 } else { 5. };
    // 끝에서 0.5 m, 끝선에서 0.36 m 떨어진 기둥이 곡선에서 들락거리지 않게 조금 넓게 잡는다.
    let along: Vec<_> = (0..=(st.half * 2.) as usize + 2)
        .map(|k| {
            let d = st.d - st.half - 1. + k as f64;
            (c.frame(d), st.side * c.layout_sign(d))
        })
        .collect();
    let mut out = Fixtures::new();
    if let Ok(file) = std::env::var("AROUND") {
        // 세는 범위에 들지 않아도 승강장 둘레의 것을 역에서 본 자리(거리, 좌우, 높이)로 모두 적는다.
        use std::io::Write;
        let rows = points.iter().filter_map(|(name, p)| {
            let mut d = st.d;
            for _ in 0..6 {
                let q = c.frame(d);
                d += (p.x - q.x) * q.dx + (p.z - q.z) * q.dz;
            }
            let q = c.frame(d);
            let across = ((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * st.side * c.layout_sign(d);
            let near = (d - st.d).abs() < st.half + 8. && across > 0. && across < width + 6.;
            near.then(|| format!("{}\t{}\t{}\t{:.3}\t{across:.3}\t{:.3}\n", st.stop.name, c.dir, plain(name), d - st.d, p.y - q.y))
        });
        let text: String = rows.collect();
        std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap().write_all(text.as_bytes()).unwrap();
    }
    for (name, p) in points {
        let on = along.iter().any(|(q, side)| {
            let (x, z) = (p.x - q.x, p.z - q.z);
            let across = (z * q.dx - x * q.dz) * side;
            (x * q.dx + z * q.dz).abs() <= 0.5 && across > st.edge + 0.2 && across < st.edge + width && (1.0..6.).contains(&(p.y - q.y))
        });
        if on {
            if std::env::var("SHOW").is_ok_and(|show| show == plain(name)) {
                println!("{} {} {name} {:.1} {:.2} {:.1}", st.stop.name, c.dir, p.x, p.y, p.z);
            }
            let (face, name) = name.strip_prefix(FACE).map_or(("", &**name), |n| (FACE, n));
            *out.entry(format!("{face}{}", plain(name))).or_default() += 1;
        }
    }
    out
}
fn cell(p: Vector3) -> [i64; 3] {
    [p.x, p.y, p.z].map(|v| (v / 0.25).floor() as i64)
}
/// `a` 가운데 `b`에 짝이 없는 것을 재질마다 센다.
fn alone(a: &[Point], b: &[Point]) -> BTreeMap<String, (usize, Vector3)> {
    farther(a, b, NEAR)
}
/// `near`는 격자의 칸(0.25 m)을 넘지 않아야 한다.
fn farther(a: &[Point], b: &[Point], near: f64) -> BTreeMap<String, (usize, Vector3)> {
    let mut grid: HashMap<[i64; 3], Vec<Vector3>> = HashMap::new();
    b.iter().for_each(|(_, p)| grid.entry(cell(*p)).or_default().push(*p));
    let mut out: BTreeMap<String, (usize, Vector3)> = BTreeMap::new();
    for (name, p) in a {
        let [i, j, k] = cell(*p);
        let mut around = (0..27).map(|n| [i + n % 3 - 1, j + n / 3 % 3 - 1, k + n / 9 - 1]);
        if !around.any(|c| grid.get(&c).is_some_and(|l| l.iter().any(|q| q.distance_to(*p) < near))) {
            out.entry(name.clone()).or_insert((0, *p)).0 += 1;
        }
    }
    out
}

/// `SHOW=재질`은 센 것의 자리를 모두 적는다.
/// 두 방향이 같아도 한쪽 승강장에 있던 것이 함께 빠질 수 있다. `FIXTURES=파일`은 승강장마다
/// 놓인 것의 수를 적고, `BEFORE=파일`은 그 수와 견줘 줄어든 것이 있으면 실패한다.
fn nothing_lost(now: &BTreeMap<String, usize>) {
    if let Ok(file) = std::env::var("FIXTURES") {
        std::fs::write(file, now.iter().map(|(at, n)| format!("{at}\t{n}\n")).collect::<String>()).unwrap();
    }
    let Ok(file) = std::env::var("BEFORE") else { return };
    let text = std::fs::read_to_string(file).unwrap();
    let before: BTreeMap<&str, usize> = text.lines().map(|l| l.rsplit_once('\t').unwrap()).map(|(at, n)| (at, n.parse().unwrap())).collect();
    let stop = |at: &str| at.splitn(3, '\t').take(2).collect::<Vec<_>>().join("\t");
    let built: std::collections::BTreeSet<_> = now.keys().map(|at| stop(at)).collect();
    let before: Vec<_> = before.into_iter().filter(|(at, _)| built.contains(&stop(at))).collect();
    assert!(!before.is_empty(), "견준 승강장이 없습니다");
    let lost = lost(&before, now);
    println!("승강장에 놓인 것 {}가지를 견줌, 줄어든 것 {}\n{}", before.len(), lost.len(), lost.join("\n"));
    assert!(lost.is_empty(), "승강장에서 줄어든 것이 있습니다");
}
/// 일부러 줄인 것: `노선<탭>역<탭>방향<탭>재질`과 까닭.
const MEANT: &[(&str, &str)] = &[];
/// 하나라도 줄어든 물건과, 5% 넘게 줄어든 면.
fn lost(before: &[(&str, usize)], now: &BTreeMap<String, usize>) -> Vec<String> {
    let left = |at: &str| now.get(at).copied().unwrap_or(0);
    let least = |at: &str, n: usize| if at.contains(FACE) { n as f64 * 0.95 } else { n as f64 };
    let gone = before.iter().filter(|(at, n)| (left(at) as f64) < least(at, *n) && MEANT.iter().all(|m| m.0 != *at));
    gone.map(|(at, n)| format!("{at}\t{n} → {}", left(at))).collect()
}
#[test]
fn a_missing_board_is_found() {
    let at = |name: &str| format!("K8\t가\t상행\t{name}");
    let now = BTreeMap::from([(at("steel"), 39), (at("면 tile"), 97), (at("면 floor"), 90)]);
    let before = [("led", 4), ("steel", 40), ("면 tile", 100), ("면 floor", 100)].map(|(name, n)| (at(name), n));
    let before: Vec<_> = before.iter().map(|(at, n)| (at.as_str(), *n)).collect();
    assert_eq!(lost(&before, &now), ["led\t4 → 0", "steel\t40 → 39", "면 floor\t100 → 90"].map(at));
    assert_eq!(["822_18_led", "822_5_lane_farHeader", "post-tile", "wall_brick_2"].map(plain), ["led", "header", "post-tile", "wall_brick_2"]);
}
/// 나란한 두 노선이 저마다의 역을 함께 짓는 곳(`other_lines::PARTNERS`)에서, 두 노선의 장면에 선
/// 승강장, 지붕, 역사가 같은 자리와 길이인지 본다. 두 노선이 모두 켜져 있을 때만 견준다.
/// `ONLY=Kc`는 그 노선이 든 짝만, `STOPS=상봉`은 그 역만 본다. 다른 점은 재질마다
/// 모두 적고, 0.1%를 넘으면 실패한다.
#[test]
#[ignore = "builds the stations two lines share"]
fn both_lines_see_the_same_station() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let list = |name: &str| std::env::var(name).ok().map(|v| v.split(',').map(String::from).collect::<Vec<_>>());
    let (only, stops) = (list("ONLY"), list("STOPS"));
    let kit = Surfaces::open();
    kit.set("Seoul foliage", Material::standard());
    let (mut seen, mut wrong) = (0, vec![]);
    for (pair, names) in PARTNERS {
        if only.as_ref().is_some_and(|o| !pair.iter().any(|key| o.iter().any(|o| o == key))) {
            continue;
        }
        let courses = pair.map(|key| {
            let (plan, tracks) = departure(&db, key, 0, 1., None, None);
            Arc::new(Course::new(&plan.line, 1., &tracks))
        });
        for name in names.iter().filter(|name| courses.iter().all(|c| apart(c, pair[0], pair[1], name)) && stops.as_ref().is_none_or(|s| s.iter().any(|s| s == *name))) {
            let [a, b] = [0, 1].map(|i| {
                let c = &courses[i];
                let at = c.stations.iter().position(|s| s.stop.name == **name).expect("the station of both lines");
                built(c, &kit, at, &net).0
            });
            let (p, q) = (alone(&a, &b), alone(&b, &a));
            let count = |m: &BTreeMap<String, (usize, Vector3)>| m.values().map(|v| v.0).sum::<usize>();
            let share = (count(&p) + count(&q)) as f64 / (a.len() + b.len()) as f64 * 100.;
            let text = format!("{}·{} {name}: 점 {}과 {}, 다른 점 {share:.2}%", pair[0], pair[1], a.len(), b.len());
            println!("{text}");
            if share >= SAME {
                // 몇 cm 어긋난 것인지, 아예 다른 것인지.
                let left = [0.1, 0.15, 0.25].map(|near| {
                    let n = count(&farther(&a, &b, near)) + count(&farther(&b, &a, near));
                    format!("{near} m 넘게 {:.2}%", n as f64 / (a.len() + b.len()) as f64 * 100.)
                });
                println!("  {}", left.join(", "));
            }
            for (key, m) in pair.iter().zip([p, q]) {
                let mut m: Vec<_> = m.into_iter().collect();
                m.sort_by_key(|v| std::cmp::Reverse(v.1.0));
                m.iter().take(12).for_each(|(name, (n, p))| println!("  {key}에만 {name} {n}({:.1},{:.1},{:.1})", p.x, p.y, p.z));
            }
            seen += 1;
            if share >= SAME {
                wrong.push(text);
            }
        }
    }
    println!("견준 역 {seen}");
    assert!(wrong.is_empty(), "두 노선에서 다른 역 {}곳\n{}", wrong.len(), wrong.join("\n"));
}
#[test]
#[ignore = "builds every station twice"]
fn both_directions_see_the_same_station() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let list = |name: &str| std::env::var(name).ok().map(|v| v.split(',').map(String::from).collect::<Vec<_>>());
    let (only, stops) = (list("ONLY"), list("STOPS"));
    let mut jobs = vec![];
    for line in net.iter().filter(|l| l.code != "K9X" && only.as_ref().is_none_or(|o| o.contains(&l.code))) {
        let n = line.stops.len();
        let [down, up] = [(1., 0), (-1., n - 1)].map(|(dir, from)| {
            let (plan, tracks) = departure(&db, &line.code, from, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        });
        for i in (0..down.stations.len()).filter(|&i| stops.as_ref().is_none_or(|s| s.contains(&down.stations[i].stop.name))) {
            jobs.push((line.code.clone(), down.clone(), up.clone(), i));
        }
    }
    let next = AtomicUsize::new(0);
    let shares = std::sync::Mutex::new(BTreeMap::new());
    let broken = std::sync::Mutex::new(vec![]);
    let fixtures = std::sync::Mutex::new(BTreeMap::new());
    let work = || {
        let kit = Surfaces::open();
        // 앱에서는 도시가 먼저 만든다.
        kit.set("Seoul foliage", Material::standard());
        let mut out = vec![];
        while let Some((key, down, up, i)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let s = &down.stations[*i];
            // 응암순환은 역 차례가 뒤집힌 노선으로 달린다.
            let Some(j) = up.stations.iter().rposition(|t| t.stop.code == s.stop.code && t.i == s.i) else { continue };
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| [built(down, &kit, *i, &net), built(up, &kit, j, &net)]));
            let Ok([(a, on_down), (b, on_up)]) = made else {
                broken.lock().unwrap().push(format!("{key} {}", s.stop.name));
                out.push((1., format!("{key}\t{}\t짓지 못함", s.stop.name)));
                continue;
            };
            let (p, q) = (alone(&a, &b), alone(&b, &a));
            let count = |m: &BTreeMap<String, (usize, Vector3)>| m.values().map(|v| v.0).sum::<usize>();
            let share = (count(&p) + count(&q)) as f64 / (a.len() + b.len()) as f64;
            // 한 노선에 같은 이름이 두 번 나오면 더 다른 쪽을 적는다.
            let mut all = shares.lock().unwrap();
            let worst: &mut f64 = all.entry((key.clone(), s.stop.name.to_string())).or_default();
            *worst = worst.max(share * 100.);
            drop(all);
            let most = |m: BTreeMap<String, (usize, Vector3)>| {
                let mut m: Vec<_> = m.into_iter().collect();
                m.sort_by_key(|v| std::cmp::Reverse(v.1.0));
                m.truncate(5);
                m.iter().map(|(name, (n, p))| format!("{name} {n}({:.1},{:.1},{:.1})", p.x, p.y, p.z)).collect::<Vec<_>>().join(" ")
            };
            let mut all = fixtures.lock().unwrap();
            for (dir, own) in [("하행", on_down), ("상행", on_up)] {
                for (material, n) in own {
                    // 순환선에는 같은 역이 두 번 나온다.
                    *all.entry(format!("{key}\t{}\t{dir}\t{material}", s.stop.name)).or_insert(0usize) += n;
                }
            }
            drop(all);
            out.push((share, format!("{key}\t{}\t하행 {}점\t상행 {}점\t하행에만 {}\t상행에만 {}", s.stop.name, a.len(), b.len(), most(p), most(q))));
        }
        out
    };
    let mut rows: Vec<(f64, String)> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(!rows.is_empty(), "견준 역이 없습니다");
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    let part = |f: fn(f64) -> bool| rows.iter().filter(|r| f(r.0)).count();
    println!("역 {}: 다른 점이 0.1% 아래 {}, 5% 아래 {}, 그 밖 {}", rows.len(), part(|s| s < 0.001), part(|s| (0.001..0.05).contains(&s)), part(|s| s >= 0.05));
    let text: String = rows.iter().map(|(share, row)| format!("{:.2}%\t{row}\n", share * 100.)).collect();
    match std::env::var("OUT") {
        Ok(file) => std::fs::write(file, text).unwrap(),
        Err(_) => print!("{text}"),
    }
    let (now, broken) = (shares.into_inner().unwrap(), broken.into_inner().unwrap());
    assert!(broken.is_empty(), "짓지 못한 역 {}곳: {}", broken.len(), broken.join(", "));
    nothing_lost(&fixtures.into_inner().unwrap());
    let mut known = known();
    if let Ok(why) = std::env::var("KEEP") {
        let lines: std::collections::BTreeSet<_> = now.keys().map(|at| at.0.clone()).collect();
        // 일부 역만 본 때는 노선 전체로 적지 않는다.
        for key in lines.into_iter().filter(|_| stops.is_none()) {
            if now.iter().filter(|(at, _)| at.0 == key).all(|(_, share)| *share >= SAME) {
                let old = known.get(&(key.clone(), "*".to_string())).map_or(why.clone(), |k| k.1.clone());
                known.retain(|at, _| at.0 != key);
                known.insert((key, "*".into()), (100., old));
            } else {
                known.remove(&(key, "*".to_string()));
            }
        }
        for (at, share) in now {
            if known.contains_key(&(at.0.clone(), "*".to_string())) {
                continue;
            }
            if share < SAME {
                known.remove(&at);
            } else {
                known.entry(at).or_insert((0., why.clone())).0 = share;
            }
        }
        let text: String = known.iter().map(|((key, stop), (share, why))| format!("{key}\t{stop}\t{share:.2}\t{why}\n")).collect();
        return std::fs::write(LIST, text).unwrap();
    }
    let (new, gone) = judge(&known, &now);
    let whole: Vec<_> = known.keys().filter(|at| at.1 == "*").map(|at| at.0.as_str()).collect();
    println!("견주지 않은 노선 {}: {}", whole.len(), whole.join(", "));
    println!("목록에서 뺄 수 있는 역 {}: {}", gone.len(), gone.join(", "));
    assert!(new.is_empty(), "상·하행이 새로 달라진 역 {}곳\n{}", new.len(), new.join("\n"));
}

/// 급행이 보는 역과 각역 열차가 보는 역을 견준다. 서는 역도, 지나치는 역도 같은 모형이어야
/// 한다. 지도로 옮긴 노선에서 0.1% 넘게 다른 역이 있으면 실패하고, 옮기지 않은 노선은 적기만 한다.
/// `ONLY=K9,K9X STOPS=가양 OUT=차이.tsv cargo test --release -p seoul-port --test station_models -- --ignored --nocapture expresses`
#[test]
#[ignore = "builds every station of the expresses twice"]
fn expresses_see_the_same_station() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    let read = |name: &str| std::fs::read(format!("{root}/data/{name}")).unwrap();
    let db = Database::read(&read("seoul.json")).unwrap();
    let net = Arc::new(seoul_network(&db));
    let list = |name: &str| std::env::var(name).ok().map(|v| v.split(',').map(String::from).collect::<Vec<_>>());
    let (only, stops) = (list("ONLY"), list("STOPS"));
    let mut jobs = vec![];
    for line in net.iter().filter(|l| available(&l.code) && only.as_ref().is_none_or(|o| o.contains(&l.code))) {
        let key = line.code.as_str();
        // 9호선의 김포공항 착발 급행은 개화가 없는 노선으로 적혀 있다.
        let (base, shift) = if key == "K9X" { ("K9", 1) } else { (key, 0) };
        let last = net.iter().find(|l| l.code == base).unwrap().stops.len() - 1;
        for (dir, way) in [(1., "하행"), (-1., "상행")] {
            let course = |key: &str, from: usize, booking: Option<&Booking>| {
                let (plan, tracks) = departure(&db, key, from, dir, booking, None);
                Arc::new(Course::new(&plan.line, dir, &tracks))
            };
            let mut found: BTreeMap<String, Booking> = BTreeMap::new();
            for day in [0., 1.] {
                let runs = read_runs(&read(&runs_file(key, day)), key).unwrap();
                for run in runs.iter().filter(|r| r.dir == dir && r.key == corridor(key) && r.type_ != "일반") {
                    if found.get(&run.type_).is_none_or(|old| run.calls.len() > old.run.calls.len()) {
                        found.insert(run.type_.clone(), Booking { run: run.clone(), day, at: 0, runs: runs.clone() });
                    }
                }
            }
            if found.is_empty() {
                continue;
            }
            let local = course(base, if dir > 0. { 0 } else { last }, None);
            for (kind, booking) in found {
                let fast = course(key, booking.run.calls[0].station as usize - shift, Some(&booking));
                for s in fast.stations.iter().filter(|s| stops.as_ref().is_none_or(|o| o.contains(&s.stop.name))) {
                    if let Some(t) = local.stations.iter().find(|t| t.stop.code == s.stop.code) {
                        jobs.push((format!("{key} {way} {kind}\t{}", s.stop.name), fast.clone(), s.index, local.clone(), t.index));
                    }
                }
            }
        }
    }
    assert!(!jobs.is_empty(), "견준 역이 없습니다");
    let next = AtomicUsize::new(0);
    let work = || {
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        let mut out = vec![];
        while let Some((name, fast, i, local, j)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let moved = fast.track.lane.is_some() || fast.track.facing.is_some();
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| [built(fast, &kit, *i, &net).0, built(local, &kit, *j, &net).0]));
            let Ok([a, b]) = made else {
                out.push((100., moved, format!("{name}\t짓지 못함")));
                continue;
            };
            let sides = [alone(&a, &b), alone(&b, &a)];
            let count: usize = sides.iter().flat_map(|m| m.values()).map(|v| v.0).sum();
            let [p, q] = sides.map(|m| {
                let mut m: Vec<_> = m.into_iter().collect();
                m.sort_by_key(|v| std::cmp::Reverse(v.1.0));
                m.truncate(8);
                m.iter().map(|(name, (n, p))| format!("{name} {n}({:.1},{:.1},{:.1})", p.x, p.y, p.z)).collect::<Vec<_>>().join(" ")
            });
            let share = count as f64 * 100. / (a.len() + b.len()) as f64;
            out.push((share, moved, format!("{name}\t급행 {}점\t각역 {}점\t급행에만 {p}\t각역에만 {q}", a.len(), b.len())));
        }
        out
    };
    let mut rows: Vec<(f64, bool, String)> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    let text: String = rows.iter().map(|(share, _, row)| format!("{share:.2}%\t{row}\n")).collect();
    match std::env::var("OUT") {
        Ok(file) => std::fs::write(file, &text).unwrap(),
        Err(_) => print!("{text}"),
    }
    let bad: Vec<_> = rows.iter().filter(|r| r.1 && r.0 >= SAME).map(|r| r.2.split('\t').take(2).collect::<Vec<_>>().join(" ")).collect();
    println!("견준 역 {}, 지도로 옮긴 노선에서 다른 역 {}", rows.len(), bad.len());
    assert!(bad.is_empty(), "급행이 보는 역이 다릅니다: {}", bad.join(", "));
}
