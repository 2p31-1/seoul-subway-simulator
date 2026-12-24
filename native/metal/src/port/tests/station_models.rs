//! 상행 열차가 보는 역과 하행 열차가 보는 역을 견준다. 같은 역을 두 `Course`로 지어, 만든
//! 모형의 점(직접 만든 면은 꼭짓점, 되풀이해 놓은 물건은 저마다의 중심)이 세계 좌표에서
//! 같은 곳에 있는지 본다. 승강장, 지붕, 벽, 기둥, 계단, 스크린도어, 의자, 표지가 모두 든다.
//! 화면에 적힌 글과 색은 견주지 않는다.
//! `ONLY=K3 STOPS=교대 OUT=차이.tsv cargo test --release -p seoul-port --test station_models -- --ignored --nocapture`
use seoul_port::course::Course;
use seoul_port::geom::{Vector3, v3};
use seoul_port::material::Surfaces;
use seoul_port::model::{Draw, Model, Shape};
use seoul_port::scene::station::Station;
use seoul_port::seoul::network::{Database, departure, seoul_network};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const NEAR: f64 = 0.05;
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
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public");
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
    let work = || {
        let kit = Surfaces::open();
        let mut out = vec![];
        while let Some((key, down, up, i)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let s = &down.stations[*i];
            // 응암순환은 역 차례가 뒤집힌 노선으로 달린다.
            let Some(j) = up.stations.iter().rposition(|t| t.stop.code == s.stop.code && t.i == s.i) else { continue };
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| [built(down, &kit, *i, &net), built(up, &kit, j, &net)]));
            let Ok([(a, down_led), (b, up_led)]) = made else {
                out.push((1., format!("{key}\t{}\t짓지 못함", s.stop.name)));
                continue;
            };
            let (p, q) = (alone(&a, &b), alone(&b, &a));
            let count = |m: &BTreeMap<String, (usize, Vector3)>| m.values().map(|v| v.0).sum::<usize>();
            let share = (count(&p) + count(&q)) as f64 / (a.len() + b.len()) as f64;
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
}
