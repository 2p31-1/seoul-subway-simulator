//! 상행 열차가 보는 역과 하행 열차가 보는 역을 견준다. 같은 역을 두 `Course`로 지어, 만든
//! 모형의 점(직접 만든 면은 꼭짓점, 되풀이해 놓은 물건은 저마다의 중심)이 세계 좌표에서
//! 같은 곳에 있는지 본다. 승강장, 지붕, 벽, 기둥, 계단, 스크린도어, 의자, 표지가 모두 든다.
//! 화면에 적힌 글과 색은 견주지 않는다.
//! 지금 다른 역은 station_models.tsv에 다른 점의 몫과 까닭을 적어 둔다. 거기 없는 역이 다르거나,
//! 적힌 역이 더 달라지면 실패한다. `KEEP=까닭`을 주면 지금 결과로 목록을 고친다. 새로 넣는 줄에만
//! 그 까닭을 적고, 같아진 역은 뺀다. 모든 역이 다른 노선은 역 자리에 `*`를 적은 한 줄로 두고
//! 견주지 않는다. 노선을 한 지도로 옮기면 그 줄을 지우고 남은 역만 적는다.
//! `ONLY=K3 STOPS=교대 OUT=차이.tsv cargo test --release -p seoul-port --test station_models -- --ignored --nocapture`
use seoul_port::course::Course;
use seoul_port::geom::{Vector3, v3};
use seoul_port::material::{Material, Surfaces};
use seoul_port::model::{Draw, Model, Shape};
use seoul_port::scene::station::Station;
use seoul_port::seoul::network::{Database, departure, seoul_network};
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

fn points(model: &Model, kit: &Surfaces, out: &mut Vec<Point>) {
    for draw in &model.draws {
        let Draw { shape, material, instances, node, .. } = draw;
        let Shape::Standard(shape) = shape else { continue };
        let (name, world) = (kit.material(*material).name.to_string(), model.world(*node));
        if instances.is_empty() {
            let at = |p: &[f32; 3]| *v3(p[0] as f64, p[1] as f64, p[2] as f64).apply_matrix4(world);
            out.extend(shape.vertices.iter().map(|v| (name.clone(), at(&v.position))));
            continue;
        }
        let middle = shape.bounding_box();
        let middle = v3((middle.min.x + middle.max.x) / 2., (middle.min.y + middle.max.y) / 2., (middle.min.z + middle.max.z) / 2.);
        for i in instances {
            out.push((name.clone(), *middle.clone().apply_matrix4(i.matrix()).apply_matrix4(world)));
        }
    }
}
/// 점들과, 전광판이 걸려 있는지.
fn built(c: &Arc<Course>, kit: &Arc<Surfaces>, i: usize, net: &seoul_port::lines::Network) -> (Vec<Point>, bool) {
    let s = Station::new(c, kit, &c.stations[i], net);
    let mut out = vec![];
    for model in s.shaft.iter().chain([&s.model, &s.slide_a.model, &s.slide_b.model, &s.steps.model]) {
        points(model, kit, &mut out);
    }
    (out, s.model.draws.iter().any(|d| d.material == s.labels.led))
}
fn cell(p: Vector3) -> [i64; 3] {
    [p.x, p.y, p.z].map(|v| (v / 0.25).floor() as i64)
}
/// `a` 가운데 `b`에 짝이 없는 것을 재질마다 센다.
fn alone(a: &[Point], b: &[Point]) -> BTreeMap<String, (usize, Vector3)> {
    let mut grid: HashMap<[i64; 3], Vec<Vector3>> = HashMap::new();
    b.iter().for_each(|(_, p)| grid.entry(cell(*p)).or_default().push(*p));
    let mut out: BTreeMap<String, (usize, Vector3)> = BTreeMap::new();
    for (name, p) in a {
        let [i, j, k] = cell(*p);
        let mut around = (0..27).map(|n| [i + n % 3 - 1, j + n / 3 % 3 - 1, k + n / 9 - 1]);
        if !around.any(|c| grid.get(&c).is_some_and(|l| l.iter().any(|q| q.distance_to(*p) < NEAR))) {
            out.entry(name.clone()).or_insert((0, *p)).0 += 1;
        }
    }
    out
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
            let Ok([(a, down_led), (b, up_led)]) = made else {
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
            let led = if down_led == up_led { "" } else if down_led { "\t상행에 전광판 없음" } else { "\t하행에 전광판 없음" };
            out.push((share, format!("{key}\t{}\t하행 {}점\t상행 {}점\t하행에만 {}\t상행에만 {}{led}", s.stop.name, a.len(), b.len(), most(p), most(q))));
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
