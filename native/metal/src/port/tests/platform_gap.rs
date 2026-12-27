//! 모든 노선의 모든 역에서, 문이 열리는 쪽의 승강장이 서 있는 차체에 닿아 있는지 본다.
//! 승강장의 끝(`edge`)만 견주면 그 값이 커졌을 때 승강장, 안전문, 사람이 함께 물러나
//! 어느 시험도 걸리지 않으므로, 차체에서 승강장 끝까지와 지어진 안전문 문짝까지를 직접 잰다.
use seoul_port::course::{Course, Platform};
use seoul_port::material::{Material, Surfaces};
use seoul_port::scene::station::Station;
use seoul_port::seoul::network::{Database, departure, seoul_network};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// 차체와 승강장 끝 사이. 곡선 승강장에서는 가장 넓은 자리에 맞춘 끝이 가운데에서 벌어진다.
const EDGE: f64 = 0.6;
/// 차체와 안전문 문짝 사이. 문짝은 승강장 끝에서 조금 들어가 선다.
const LEAF: f64 = 1.0;

/// `p`가 `d` 언저리의 선로에서 문이 열리는 쪽으로 떨어진 거리와 선로를 따라 벗어난 거리.
fn off(c: &Course, st: &Platform, p: &[f64; 3]) -> [f64; 2] {
    let far = |d: f64| {
        let f = c.frame(d);
        (f.x - p[0]).hypot(f.z - p[2])
    };
    let near = |middle: f64, step: f64| (-200..=200).map(|k| middle + f64::from(k) * step).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap();
    let d = near(near(st.d, 1.), 0.01);
    let (a, b) = (c.place(d, 0., 0.), c.place(d, c.door_side(st), 0.));
    [(p[0] - a.x) * (b.x - a.x) + (p[2] - a.z) * (b.z - a.z), d - st.d]
}

#[test]
fn the_platform_on_the_side_of_the_doors_reaches_the_train() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    // 선로와 역의 그림을 쥔 채로 모든 노선을 지으면 20 GB를 넘는다. 실마다 한 노선의 한 방향을
    // 짓고, 그 역을 다 재면 버린다. 역이 많은 노선부터 한다.
    let mut jobs: Vec<_> = net.iter().filter(|l| l.code != "K9X").flat_map(|line| [(line, 1., 0), (line, -1., line.stops.len() - 1)]).collect();
    jobs.sort_by_key(|(line, ..)| std::cmp::Reverse(line.stops.len()));
    let stations = AtomicUsize::new(0);
    let (next, leaves, wrong) = (AtomicUsize::new(0), AtomicUsize::new(0), std::sync::Mutex::new(vec![]));
    let work = || {
        while let Some(&(line, dir, from)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let kit = Surfaces::open();
            kit.set("Seoul foliage", Material::standard());
            let (plan, tracks) = departure(&db, &line.code, from, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for st in c.stations.iter().filter(|st| !st.absent) {
                stations.fetch_add(1, Ordering::Relaxed);
                let body = c.body_edge(st.d, 0., st.side, None);
                let edge = st.edge - body;
                let station = Station::new(&c, &kit, st, &net);
                let nearest = station
                    .slide_a
                    .instances()
                    .chain(station.slide_b.instances())
                    .flat_map(|(_, list)| list.iter())
                    .map(|i| off(&c, st, &std::array::from_fn(|k| f64::from(i.columns[3][k]))))
                    .filter(|[across, along]| (0. ..12.).contains(across) && along.abs() < st.half)
                    .map(|[across, _]| across)
                    .min_by(f64::total_cmp);
                let leaf = nearest.map(|x| x - body);
                leaves.fetch_add(leaf.is_some() as usize, Ordering::Relaxed);
                let told = format!(
                    "{} {:+} {} {}: 끝 {edge:.2} 문짝 {leaf:?} (edge {:.2} side {} 열림 {} {:?} {:?} width {:?})",
                    c.line.code, c.dir, st.stop.code, st.stop.name, st.edge, st.side, c.door_side(st), st.layout, st.siding, st.width
                );
                // 응암순환의 다섯 역과 응암은 맞아도 적고, 끝값을 키운 표본의 자리도 적는다.
                if c.line.code == "K6" && matches!(&*st.stop.code, "610" | "611" | "612" | "613" | "614" | "615") {
                    let extent = c.line.train.length * 0.5;
                    let mut most = [0., 0., 0.];
                    let mut centre = st.d - st.half - extent;
                    while centre <= st.d + st.half + extent {
                        let mut z = -extent;
                        while z <= extent {
                            let x = c.body_edge(centre, z, st.side, None);
                            if (centre - z - st.d).abs() <= st.half + 0.5 && x > most[0] {
                                most = [x, centre - st.d, z];
                            }
                            z += 1.;
                        }
                        centre += 1.;
                    }
                    println!("{told}\n    d {:.1} 가장 큰 표본 {:.2} (차 가운데 {:+.1}, 차 안 {:+.1})", st.d, most[0], most[1], most[2]);
                }
                if !(0. ..=EDGE).contains(&edge) || leaf.is_some_and(|x| !(0. ..=LEAF).contains(&x)) {
                    wrong.lock().unwrap().push(told);
                }
            }
        }
    };
    std::thread::scope(|s| (0..4).for_each(|_| drop(s.spawn(work))));
    let (mut wrong, leaves) = (wrong.into_inner().unwrap(), leaves.into_inner());
    let stations = stations.into_inner();
    println!("역 {stations}곳, 안전문을 잰 곳 {leaves}곳");
    assert!(stations > 1900, "역을 빠뜨렸습니다");
    assert!(leaves > 200, "안전문을 찾지 못했습니다");
    wrong.sort();
    assert!(wrong.is_empty(), "{}곳이 떨어짐\n{}", wrong.len(), wrong.join("\n"));
}
