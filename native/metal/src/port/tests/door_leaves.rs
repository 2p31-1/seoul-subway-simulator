//! 승강장 안전문의 문짝이 열릴 때 거기 붙은 유리, 스티커, 광고가 모두 문짝과 함께 선로를 따라
//! 움직이는지 본다. 하나라도 옆으로 가면 객차 안에 유리판이 떠 있게 된다.
//! 보통은 역 형태마다 몇 곳만 짓고, `ALL=1`이면 모든 역을 짓는다.
use seoul_port::course::{Course, Platform};
use seoul_port::material::{Material, Surfaces};
use seoul_port::scene::station::{Sliding, Station};
use seoul_port::seoul::network::{Database, departure, seoul_network};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// 지하 상대식과 섬식, 지상, 고가, 급행 통과선이 있는 역.
const SOME: [(&str, &str); 16] = [
    ("K1", "종각"), ("K2", "강남"), ("K2", "성수"), ("K2", "한양대"), ("K2", "시청"), ("K3", "안국"), ("K3", "옥수"), ("K4", "충무로"),
    ("K5", "광화문"), ("K6", "이태원"), ("K7", "건대입구"), ("K8", "잠실"), ("K9", "동작"), ("K9", "가양"), ("Kb", "야탑"), ("Kg", "강남"),
];

/// 원점에서 64 km를 넘으면 32비트 좌표의 눈금이 8 mm다. 문짝의 상자도 그만큼 어긋난다.
const NEAR: f64 = 0.02;

fn places(s: &Sliding) -> Vec<(usize, [f64; 3])> {
    s.instances().flat_map(|(n, list)| list.iter().map(move |i| (n, i.columns[3].map(f64::from)))).collect()
}
/// 선로의 방향. 문짝에서 가장 가까운 자리에서 잰다.
fn way(c: &Course, st: &Platform, p: &[f64; 3]) -> [f64; 2] {
    let far = |d: f64| {
        let f = c.frame(d);
        (f.x - p[0]).hypot(f.z - p[2])
    };
    let near = |middle: f64, step: f64| (-160..=160).map(|k| middle + f64::from(k) * step).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap();
    let f = c.frame(near(near(st.d, 1.), 0.01));
    [f.dx, f.dz]
}
/// 어긋난 조각마다 한 줄.
fn strays(c: &Arc<Course>, kit: &Arc<Surfaces>, st: &Platform, net: &seoul_port::lines::Network) -> (usize, Vec<String>) {
    let mut station = Station::new(c, kit, st, net);
    let shut = [places(&station.slide_a), places(&station.slide_b)];
    let ways = [&shut[0], &shut[1]].map(|l| l.iter().map(|(_, p)| way(c, st, p)).collect::<Vec<_>>());
    let mut out = vec![];
    for open in [0.5, 1., 0.] {
        station.update(open, 0.);
        for (group, (from, to)) in shut.iter().zip([places(&station.slide_a), places(&station.slide_b)]).enumerate() {
            let mut first = None;
            for (((n, a), (_, b)), w) in from.iter().zip(&to).zip(&ways[group]) {
                let (x, z) = (b[0] - a[0], b[2] - a[2]);
                let (along, across) = (x * w[0] + z * w[1], x * w[1] - z * w[0]);
                let all = *first.get_or_insert(along);
                if across.abs() > NEAR || (along - all).abs() > NEAR || (all.abs() > 0.1) != (open > 0.) {
                    let model = if group == 0 { &station.slide_a.model } else { &station.slide_b.model };
                    let name = &kit.material(model.draws[*n].material).name;
                    out.push(format!("{} {} {open} {name}: 선로 방향 {along:.3}(문짝 {all:.3}), 옆으로 {across:.3}", c.line.code, st.stop.name));
                }
            }
        }
    }
    (shut[0].len() + shut[1].len(), out)
}

#[test]
fn everything_on_a_leaf_goes_along_the_track() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let all = std::env::var("ALL").is_ok();
    let mut jobs = vec![];
    for line in net.iter().filter(|l| l.code != "K9X" && (all || SOME.iter().any(|s| s.0 == &*l.code))) {
        for (dir, from) in [(1., 0), (-1., line.stops.len() - 1)] {
            let (plan, tracks) = departure(&db, &line.code, from, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for i in 0..c.stations.len() {
                if all || SOME.contains(&(&*line.code, &*c.stations[i].stop.name)) {
                    jobs.push((c.clone(), i));
                }
            }
        }
    }
    assert!(jobs.len() >= 2 * SOME.len(), "역 이름이 바뀌었습니다: {}", jobs.len());
    let (next, parts, wrong) = (AtomicUsize::new(0), AtomicUsize::new(0), std::sync::Mutex::new(vec![]));
    let work = || {
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        while let Some((c, i)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let (n, bad) = strays(c, &kit, &c.stations[*i], &net);
            parts.fetch_add(n, Ordering::Relaxed);
            wrong.lock().unwrap().extend(bad);
        }
    };
    std::thread::scope(|s| (0..4).for_each(|_| drop(s.spawn(work))));
    let (wrong, parts) = (wrong.into_inner().unwrap(), parts.into_inner());
    println!("역 {}곳, 문짝의 조각 {parts}개", jobs.len());
    assert!(parts > 1000, "문짝을 찾지 못했습니다");
    assert!(wrong.is_empty(), "{}개가 문짝에서 떨어짐\n{}", wrong.len(), wrong.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
