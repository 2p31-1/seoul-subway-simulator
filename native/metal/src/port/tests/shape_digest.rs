//! 역과 선로 칸의 모양을 한 줄씩 지문으로 적는다. 여러 노선이 함께 쓰는 코드를 고친 뒤,
//! 고치기 전 커밋에서 적은 것과 `diff`로 견주면 모양이 바뀐 역과 자리가 나온다.
//! 꼭짓점, 배치, 색, 재질 이름, 계단의 자리를 본다. 땅과 건물, 재질에 그린 그림은 보지 않는다.
//! `ONLY=K3,Kc OUT=뒤.txt cargo test --release -p seoul-port --test shape_digest -- --ignored`
use seoul_port::course::Course;
use seoul_port::material::{Material, Surfaces};
use seoul_port::model::{Model, Shape};
use seoul_port::scene::clearance::Clearance;
use seoul_port::scene::land::Surface;
use seoul_port::scene::platform_access::platform_exits;
use seoul_port::scene::seoul_land::{LandData, SeoulLand};
use seoul_port::scene::station::Station;
use seoul_port::scene::way::track_section;
use seoul_port::seoul::network::{Database, departure, seoul_network};
use std::hash::{DefaultHasher, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

fn digest<'a>(models: impl IntoIterator<Item = &'a Model>, kit: &Surfaces) -> String {
    let (mut hash, mut size) = (DefaultHasher::new(), 0);
    for model in models {
        for draw in &model.draws {
            // 땅이나 건물이 만드는 재질은 여기에 없다.
            let name = if kit.has(draw.material) { kit.material(draw.material).name.to_string() } else { format!("{:?}", draw.material) };
            let text = format!(
                "{name} {:?} {:?} {:?} {} {} {} {} {:?} {}",
                model.world(draw.node), draw.group, draw.topology, draw.vertex_colors,
                draw.cast_shadow, draw.receive_shadow, draw.order, draw.range, draw.visible
            );
            hash.write(text.as_bytes());
            hash.write(bytemuck::cast_slice(&draw.instances));
            match &draw.shape {
                Shape::Standard(g) => {
                    hash.write(bytemuck::cast_slice(&g.vertices));
                    hash.write(bytemuck::cast_slice(&g.indices));
                    size += g.vertices.len();
                }
                Shape::Coach(g) => {
                    hash.write(bytemuck::cast_slice(&g.vertices));
                    size += g.vertices.len();
                }
            }
            size += draw.instances.len();
        }
    }
    format!("{size}\t{:016x}", hash.finish())
}

/// 짓다가 멈춘 곳도 줄로 남기고, 다 적은 뒤에 시험을 실패로 끝낸다.
fn attempt(build: impl FnOnce() -> String) -> String {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(build)).unwrap_or_else(|_| "짓지 못함".into())
}

#[test]
#[ignore = "builds every station and every cell of track"]
fn digest_of_every_shape() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let only = std::env::var("ONLY").ok();
    let mut jobs = vec![];
    for line in net.iter().filter(|l| only.as_ref().is_none_or(|o| o.split(',').any(|o| o == l.code))) {
        for (dir, from) in [(1., 0), (-1., line.stops.len() - 1)] {
            jobs.push((line.code.clone(), dir, from));
        }
    }
    let files = LandData::load().unwrap();
    let next = AtomicUsize::new(0);
    let work = || {
        let mut out = vec![];
        while let Some((key, dir, from)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            // 재질 이름이 만든 차례를 따르므로 방향마다 새 재질표를 쓴다.
            let kit = Surfaces::open();
            // 앱에서는 도시가 먼저 만든다.
            kit.set("Seoul foliage", Material::standard());
            let Ok((plan, tracks)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| departure(&db, key, *from, *dir, None, None))) else {
                out.push(format!("{key}\t{dir}\t떠날 수 없음"));
                continue;
            };
            let c = Arc::new(Course::new(&plan.line, *dir, &tracks));
            // 대합실의 밑동이 땅에 닿는다. 땅 자체는 견주지 않는다.
            let land = SeoulLand::new(&c, &files, &Arc::new(Clearance::new(&c)));
            for st in &c.stations {
                let made = attempt(|| {
                    let s = Station::new(&c, &kit, st, &net);
                    let hall = s.upstairs.as_ref().map(|u| u.build(&c, &kit, &|x, z| land.ground(x, z)));
                    digest(s.shaft.iter().chain([&s.model, &s.slide_a.model, &s.slide_b.model, &s.steps.model]).chain(&hall), &kit)
                });
                out.push(format!("{key}\t{dir}\t역 {} {}\t{made}\t{:?}", st.stop.code, st.stop.name, platform_exits(&c, st)));
            }
            let mut a = 0.;
            while a < c.length {
                out.push(format!("{key}\t{dir}\t칸 {a}\t{}", attempt(|| digest([&track_section(&c, &kit, a, a + 60.).model], &kit))));
                a += 60.;
            }
        }
        out
    };
    let mut rows: Vec<String> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(!rows.is_empty(), "견줄 노선이 없습니다");
    rows.sort();
    let text = rows.join("\n") + "\n";
    match std::env::var("OUT") {
        Ok(file) => std::fs::write(file, text).unwrap(),
        Err(_) => print!("{text}"),
    }
    let broken: Vec<_> = rows.iter().filter(|r| r.contains("\t짓지 못함") || r.ends_with("\t떠날 수 없음")).map(String::as_str).collect();
    assert!(broken.is_empty(), "{}곳을 짓지 못했습니다\n{}", broken.len(), broken.join("\n"));
}
