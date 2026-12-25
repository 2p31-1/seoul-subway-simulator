//! 모든 계통의 두 방향에서 역과 선로 칸, 차량을 지어 한 줄씩 적는다. 두 커밋의 것을 견주면 모양이
//! 바뀐 곳이 나온다. 달라졌다고 실패하지 않는다. 맞는지는 그 자리의 그림을 사진과 놓고 본다.
//! 한 줄은 노선, 방향, 자리, 삼각형 수, 상자, 재질마다의 삼각형 수와 지문, 출구다. 재질의 색과 거칠기,
//! 그림 파일의 이름이 지문에 든다. '장면' 줄은 한 방향으로 달리며 역마다 하늘에서 본 장면 전체이고, 땅과
//! 건물, 길, 오가는 차와 사람이 들어 있다. 직접 그린 그림(글자와 표지의 내용)은 보지 않는다.
//! `ONLY=K3,Kc OUT=뒤.txt cargo test --release -p seoul-port --test shape_digest -- --ignored`
#![cfg(feature = "oracle")]
use seoul_port::course::Course;
use seoul_port::geom::{Box3, v3};
use seoul_port::lines::{Line, Network};
use seoul_port::material::{Material, Surfaces};
use seoul_port::model::{CoachGeometry, Model, Shape, Topology};
use seoul_port::scene::clearance::Clearance;
use seoul_port::scene::land::Surface;
use seoul_port::scene::platform_access::platform_exits;
use seoul_port::scene::seoul_land::{LandData, SeoulLand};
use seoul_port::scene::station::Station;
use seoul_port::scene::way::track_section;
use seoul_port::scene::world::RailWorld;
use seoul_port::scene::world::stage::Stage;
use seoul_port::scene::world::view::Mode;
use seoul_port::seoul::environment::{Preferences, Quality, environmental_start};
use seoul_port::seoul::network::{Database, departure, seoul_network};
use seoul_port::simulation::{self, Simulation};
use seoul_port::texture::Image;
use seoul_port::train::index::{Role, build_coach};
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// 재질마다 삼각형 수와 지문. 지문은 더해서 그리는 차례가 바뀐 것은 세지 않는다.
#[derive(Default)]
struct Sum {
    parts: BTreeMap<String, (usize, u64)>,
    bounds: Box3,
}
impl Sum {
    fn add(&mut self, name: String, count: usize, hash: u64) {
        let part = self.parts.entry(name).or_default();
        *part = (part.0 + count, part.1.wrapping_add(hash));
    }
    fn row(&self) -> String {
        let total: usize = self.parts.values().map(|p| p.0).sum();
        let (a, b) = (&self.bounds.min, &self.bounds.max);
        let bounds = if total == 0 { "-".into() } else { format!("{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}", a.x, a.y, a.z, b.x, b.y, b.z) };
        let parts: Vec<_> = self.parts.iter().map(|(name, (n, hash))| format!("{name}={n}:{:08x}", *hash as u32)).collect();
        format!("{total}\t{bounds}\t{}", parts.join(";"))
    }
}
fn look(m: &Material) -> String {
    let file = [&m.map, &m.normal_map, &m.roughness_map, &m.emissive_map].map(|t| match t.as_ref().map(|t| &t.image) {
        Some(Image::File(name)) => name.clone(),
        Some(_) => "그림".into(),
        None => String::new(),
    });
    format!("{:?} {:?} {} {} {} {} {file:?}", m.color, m.emissive, m.emissive_intensity, m.roughness, m.metalness, m.opacity)
}
fn digest<'a>(models: impl IntoIterator<Item = &'a Model>, kit: &Surfaces) -> String {
    let mut sum = Sum::default();
    for model in models {
        for draw in &model.draws {
            // 땅이나 건물이 만드는 재질은 여기에 없고, 그 열쇠는 켤 때마다 다를 수 있어 한데 모은다.
            let known = kit.has(draw.material).then(|| kit.material(draw.material));
            let name = known.as_ref().map_or_else(|| "이름 없음".to_string(), |m| m.name.to_string());
            let mut hash = DefaultHasher::new();
            let world = model.world(draw.node);
            let text = format!(
                "{} {world:?} {:?} {:?} {:?} {} {} {} {:?} {}",
                known.as_ref().map(|m| look(m)).unwrap_or_default(),
                draw.group, draw.topology, draw.vertex_colors, draw.cast_shadow, draw.receive_shadow, draw.order, draw.range, draw.visible
            );
            hash.write(text.as_bytes());
            hash.write(bytemuck::cast_slice(&draw.instances));
            let corners = match &draw.shape {
                Shape::Standard(g) => {
                    hash.write(bytemuck::cast_slice(&g.vertices));
                    hash.write(bytemuck::cast_slice(&g.indices));
                    if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() }
                }
                Shape::Coach(g) => {
                    hash.write(bytemuck::cast_slice(&g.vertices));
                    g.indices.len()
                }
            };
            let each = if draw.topology == Topology::Triangles { corners / 3 } else { corners };
            sum.add(name.replace(['\t', '\n', ';'], " "), each * draw.instances.len().max(1), hash.finish());
            let own = draw.shape.bounding_box();
            if draw.instances.is_empty() {
                for i in 0..8 {
                    let pick = |bit: usize, a: f64, b: f64| if i >> bit & 1 == 0 { a } else { b };
                    let mut p = v3(pick(0, own.min.x, own.max.x), pick(1, own.min.y, own.max.y), pick(2, own.min.z, own.max.z));
                    sum.bounds.expand_by_point(*p.apply_matrix4(world));
                }
            } else {
                // 되풀이해 놓은 물건은 저마다의 가운데만 본다.
                let middle = v3((own.min.x + own.max.x) / 2., (own.min.y + own.max.y) / 2., (own.min.z + own.max.z) / 2.);
                for i in &draw.instances {
                    sum.bounds.expand_by_point(*middle.clone().apply_matrix4(i.matrix()).apply_matrix4(world));
                }
            }
        }
    }
    sum.row()
}
fn coach(parts: [CoachGeometry; 4]) -> String {
    let mut sum = Sum::default();
    for (name, g) in ["차체", "유리", "표지", "화면"].into_iter().zip(&parts) {
        let mut hash = DefaultHasher::new();
        hash.write(bytemuck::cast_slice(&g.vertices));
        hash.write(bytemuck::cast_slice(&g.indices));
        sum.add(name.into(), g.indices.len() / 3, hash.finish());
        for v in &g.vertices {
            sum.bounds.expand_by_point(v3(v.position[0].into(), v.position[1].into(), v.position[2].into()));
        }
    }
    sum.row()
}

/// 한 방향으로 달리며 역마다 하늘에서 본 장면. 앞 역에서 이어 가므로 멀리 있는 것도 남아 있을 수 있다.
fn scenes(db: &Arc<Database>, net: &Arc<Network>, line: &Line) -> Vec<String> {
    let key = &*line.code;
    // 끝 역이 타는 곳이 아닌 노선은 다음 역에서 떠난다.
    let begin = |i| {
        let (plan, tracks) = departure(db, key, i, 1., None, None);
        Simulation::new(Arc::new(Course::new(&plan.line, 1., &tracks)), Arc::new(plan), simulation::Mode::Drive).ok()
    };
    let begin = |i| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| begin(i))).ok().flatten();
    let prefs = Preferences { quality: Quality::High, shake: false, ..Preferences::default() };
    let Some(mut sim) = (0..line.stops.len()).find_map(begin) else { return vec![format!("{key}\t1\t떠날 수 없음")] };
    sim.environment_start = environmental_start(&prefs, 0., 1_790_000_000_000., None);
    let course = sim.course.clone();
    let (mut kept, mut now, mut out) = (None, 1e6, vec![]);
    for (i, st) in course.stations.iter().enumerate() {
        sim.position = st.d.clamp(0., course.length);
        sim.current = i;
        sim.elapsed += 3.;
        now += 250.;
        let made = attempt(|| {
            let (mut world, mut stage) = kept.take().unwrap_or_else(|| {
                let mut stage = Stage::default();
                (RailWorld::open(&sim, net, Mode::Drone, 16. / 9., &mut stage).unwrap(), stage)
            });
            world.switch_to(&sim, Mode::Drone, &mut stage);
            world.render(&sim, &prefs, now, 0., true, &mut stage);
            let row = digest([&stage.whole()], &world.kit);
            kept = Some((world, stage));
            row
        });
        out.push(format!("{key}\t1\t장면 {} {}\t{made}", st.stop.code, st.stop.name));
    }
    out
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
    let trains = net.iter().filter(|l| only.as_ref().is_none_or(|o| o.split(',').any(|o| o == l.code))).flat_map(|line| {
        [Role::Lead, Role::Coach, Role::Rear].map(|role| {
            let made = attempt(|| coach(build_coach(&line.train, role, true, false).parts()));
            format!("{}\t0\t차량 {} {role:?}\t{made}", line.code, line.train.number)
        })
    });
    let trains: Vec<String> = trains.collect();
    let sky = |l: &&Arc<Line>| only.as_ref().is_none_or(|o| o.split(',').any(|o| o == l.code));
    let around: Vec<String> = net.iter().filter(sky).flat_map(|l| scenes(&db, &net, l)).collect();
    let mut rows: Vec<String> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(!rows.is_empty(), "견줄 노선이 없습니다");
    rows.extend(trains);
    rows.extend(around);
    rows.sort();
    let text = rows.join("\n") + "\n";
    match std::env::var("OUT") {
        Ok(file) => std::fs::write(file, text).unwrap(),
        Err(_) => print!("{text}"),
    }
    let broken: Vec<_> = rows.iter().filter(|r| r.contains("\t짓지 못함") || r.ends_with("\t떠날 수 없음")).map(String::as_str).collect();
    assert!(broken.is_empty(), "{}곳을 짓지 못했습니다\n{}", broken.len(), broken.join("\n"));
}
