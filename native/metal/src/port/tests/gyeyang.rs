//! 인천 1호선의 새 운전. iOS의 첫 장면과 같이 가까운 거리부터 만들고,
//! 뒤늦게 도착하는 건물도 기다린다. GPU 및 운영체제의 종료 사유는 이 시험으로 알 수 없다.
#![cfg(feature = "oracle")]

use seoul_port::game::{Game, Stage as Phase};
use seoul_port::geom::{ExtraData, Matrix4, Vertex};
use seoul_port::material::{Mat, mat};
use seoul_port::model::{CoachVertex, Instance, Model, ModelId, SceneSink, Shape};
use seoul_port::scene::world::{RailWorld, controls::Stagehand, stage::Stage, view::Mode as View};
use seoul_port::seoul::{city, environment::Preferences};
use seoul_port::session::{Pick, Railway};
use seoul_port::simulation::Mode;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::mem::size_of_val;
use std::sync::{Arc, Mutex};
use std::time::Instant;

// 같은 시험 실행 파일에서 여러 역의 장면을 동시에 붙잡지 않는다.
static OPEN: Mutex<()> = Mutex::new(());

// Stage::whole로 장면을 다시 복제하지 않고, 숨은 물건까지 삽입 시점에 검사한다.
#[derive(Default)]
struct Probe {
    stage: Stage,
    coaches: usize,
    rails: usize,
    draws: usize,
    largest: usize,
    phase: &'static str,
    unused_group_errors: usize,
    gyeyang_tile: bool,
}

// 정점과 인덱스의 내용은 보관하지 않는다. 같은 Arc는 첫 재질에만 산입하며,
// 각기 다른 Arc의 상주 배열은 빌린 바이트를 직접 대조한다. 지연 생성분은
// 이미 반납했으므로 중복 판정에서 빼고 삽입 때 센 전개 크기만 따로 밝힌다.
fn describe(model: &Model, phase: &str, serial: usize, bytes: usize, sizes: &[Option<usize>]) -> bool {
    let mut materials = BTreeMap::new();
    let mut resident = BTreeSet::new();
    let mut largest = Vec::new();
    let (mut lazy, mut repeated, mut instances) = (0, 0, 0);
    for (id, draw) in model.draws.iter().enumerate() {
        let placed = size_of_val(draw.instances.as_slice());
        instances += placed;
        let amount = placed + sizes[id].unwrap_or(0);
        *materials.entry(draw.material).or_insert(0) += amount;
        largest.push((amount, id));
        let Some(size) = sizes[id] else { continue };
        let key: (bool, &[u8], &[u32]) = match &draw.shape {
            Shape::Standard(g) if g.later.is_some() => {
                lazy += size;
                continue;
            }
            Shape::Standard(g) => (false, bytemuck::cast_slice(&g.vertices), &g.indices),
            Shape::Coach(g) => (true, bytemuck::cast_slice(&g.vertices), &g.indices),
        };
        if !resident.insert(key) {
            repeated += size;
        }
    }
    let mut totals: Vec<_> = materials.into_iter().collect();
    totals.sort_unstable_by_key(|&(_, n)| std::cmp::Reverse(n));
    totals.truncate(5);
    let shared = sizes.iter().filter(|s| s.is_none()).count();
    let support = model.draws.iter().position(|d| d.material == mat("Seoul ground support"));
    let cell = support.map(|k| {
        let e = model.world(model.draws[k].node).elements;
        [e[12], e[14]].map(|x| (x / 4096.).floor() as i32)
    });
    let stabled = model.draws.iter().any(|d| d.material == mat("Stabled trains"));
    eprintln!(
        "model {serial} {phase} draws={} shared={shared} bytes={bytes} instances={instances} lazy={lazy} repeated_v_i={repeated} support={support:?} terrain_cell={cell:?} stabled={stabled} top_material_bytes={totals:?}",
        sizes.len()
    );
    largest.sort_unstable_by_key(|&(n, _)| std::cmp::Reverse(n));
    let gyeyang = cell == Some([-6, 0]);
    let mut checked = false;
    for (amount, id) in largest.into_iter().take(if gyeyang { model.draws.len() } else { 3 }) {
        let d = &model.draws[id];
        let world = model.world(d.node);
        let sphere = d
            .sphere
            .or_else(|| match &d.shape {
                Shape::Standard(g) => g.sphere,
                Shape::Coach(g) => Some(g.sphere),
            })
            .map(|mut s| *s.apply_matrix4(world));
        eprintln!(
            " draw {id} first_bytes={amount} material={:?} instances={} origin={:?} sphere={sphere:?}",
            d.material,
            d.instances.len(),
            &world.elements[12..15]
        );
        if let Shape::Standard(g) = &d.shape
            && g.later.is_none()
            && sizes[id].is_some()
        {
            let frame = g.extra.iter().find(|e| e.name == "tunnelFrame").map(|e| e.bytes().len());
            let same = support.is_some_and(|k| matches!(&model.draws[k].shape, Shape::Standard(other) if Arc::ptr_eq(other, g)));
            // 참조하지 않는 이전 절단 정점까지 구분한다. 이 형상 한 개에만 정점당 한 비트.
            let mut used = vec![0u64; g.vertices.len().div_ceil(64)];
            for &i in &g.indices {
                used[i as usize / 64] |= 1u64 << (i % 64);
            }
            let used = if g.indices.is_empty() { g.vertices.len() } else { used.iter().map(|n| n.count_ones() as usize).sum() };
            if same {
                let mask = g.extra.iter().find(|e| e.name == "tunnelFrame").expect("terrain mask");
                let ExtraData::F32(values) = &mask.data else { panic!("terrain mask format") };
                let strict = size_of_val(g.vertices.as_slice()) + size_of_val(g.indices.as_slice());
                let capacity = g.vertices.capacity() * size_of::<Vertex>() + g.indices.capacity() * size_of::<u32>();
                let mask_capacity = values.capacity() * size_of::<f32>();
                let total = capacity + mask_capacity;
                eprintln!(" terrain_strict_B={strict} capacity_B={capacity} mask_capacity_B={mask_capacity} total_capacity_B={total}");
                assert_eq!((mask.size, values.len()), (3, g.vertices.len() * 3));
                assert!(values.iter().all(|x| x.is_finite()), "terrain {cell:?}");
                assert_eq!(used, g.vertices.len(), "terrain {cell:?}: unreferenced vertices");
                if gyeyang {
                    assert!(
                        model.draws.iter().enumerate().any(|(k, d)| {
                            Some(k) != support
                                && d.material != mat("Seoul ground support")
                                && matches!(&d.shape, Shape::Standard(tile) if Arc::ptr_eq(tile, g))
                        }),
                        "terrain and support must share the tile"
                    );
                    assert_eq!(g.indices.len(), 2_619_192, "triangle count near Gyeyang");
                    assert!(strict <= 100_000_000 && total <= 120_000_000, "terrain {cell:?}: {strict} / {total}");
                    checked = true;
                }
            }
            eprintln!(
                " vertices={}/{} indices={}/{} used={used} max_index={:?} tunnelFrame={frame:?} support_arc={same}",
                g.vertices.len(),
                g.vertices.capacity(),
                g.indices.len(),
                g.indices.capacity(),
                g.indices.iter().max()
            );
        }
    }
    assert!(!gyeyang || checked, "missing resident Gyeyang terrain");
    checked
}

impl SceneSink for Probe {
    fn insert(&mut self, model: Model) -> ModelId {
        for (id, node) in model.nodes.iter().enumerate() {
            assert!(node.parent.is_none_or(|p| p < id), "node {id}: {:?}", node.parent);
            assert!(node.local.elements.iter().all(|v| v.is_finite()), "node {id}");
        }
        // 한 모형에서 공유하는 형상은 한 번만 센다. 가장 큰 삽입 한 건의
        // 정점·인덱스·배치 배열 크기이며 텍스처나 앱 전체의 메모리는 아니다.
        let mut shapes = HashSet::new();
        let mut bytes = 0;
        let mut sizes = vec![None; model.draws.len()];
        self.draws += model.draws.len();
        for (id, d) in model.draws.iter().enumerate() {
            assert!(d.node < model.nodes.len(), "draw {id} node {}", d.node);
            self.rails += usize::from(d.material == Mat::RAIL_WEB);
            bytes += size_of_val(d.instances.as_slice());
            assert!(finite(&d.instances), "draw {id} instances");
            match &d.shape {
                Shape::Coach(g) => {
                    assert!(d.group.is_none(), "draw {id}: coach has no material groups");
                    self.coaches += 1;
                    if shapes.insert(Arc::as_ptr(g).cast::<()>()) {
                        let n = buffers(&g.vertices, &g.indices, |v| v.position);
                        sizes[id] = Some(n);
                        bytes += n;
                    }
                }
                Shape::Standard(g) => {
                    let first = shapes.insert(Arc::as_ptr(g).cast::<()>());
                    if first || d.group.is_some() {
                        let data = g.whole();
                        let len = if data.indices.is_empty() { data.vertices.len() } else { data.indices.len() };
                        // 같은 형상을 공유해도 실제로 그릴 범위는 draw마다 다르다.
                        if let Some(k) = d.group {
                            let group = g.groups.get(k).unwrap_or_else(|| panic!("draw {id}: missing group {k}"));
                            assert!(group.start <= len && group.count <= len - group.start, "draw {id}: {group:?} of {len}");
                        }
                        if first {
                            let n = buffers(&data.vertices, &data.indices, |v| v.position);
                            sizes[id] = Some(n);
                            bytes += n;
                            // 선택하지 않은 범위의 오류도 실패로 센다. 뒤늦게 도착하는 모형까지 살핀 뒤 판정한다.
                            for (k, group) in data.groups.iter().enumerate() {
                                if group.start > len || group.count > len - group.start {
                                    self.unused_group_errors += 1;
                                    if self.unused_group_errors <= 8 {
                                        eprintln!("model {} draw {id} group {k}: {group:?} of {len}", self.stage.calls.inserted);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if bytes > 100_000_000 || model.draws.iter().any(|d| d.material == mat("Seoul ground support")) {
            self.gyeyang_tile |= describe(&model, self.phase, self.stage.calls.inserted, bytes, &sizes);
        }
        self.largest = self.largest.max(bytes);
        self.stage.insert(model)
    }

    fn remove(&mut self, id: ModelId) {
        self.stage.remove(id);
    }
    fn set_transform(&mut self, id: ModelId, node: usize, local: &Matrix4) {
        assert!(local.elements.iter().all(|v| v.is_finite()), "{id:?} node {node}");
        self.stage.set_transform(id, node, local);
    }
    fn set_node_visible(&mut self, id: ModelId, node: usize, visible: bool) {
        self.stage.set_node_visible(id, node, visible);
    }
    fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool) {
        self.stage.set_draw_visible(id, draw, visible);
    }
    fn set_draw_shadow(&mut self, id: ModelId, draw: usize, cast: bool, receive: bool) {
        self.stage.set_draw_shadow(id, draw, cast, receive);
    }
    fn write_vertices(&mut self, id: ModelId, draw: usize, first: usize, vertices: &[CoachVertex]) {
        assert!(vertices.iter().all(|v| v.position.into_iter().all(f32::is_finite)));
        self.stage.write_vertices(id, draw, first, vertices);
    }
    fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
        assert!(finite(instances), "{id:?} draw {draw} instances");
        self.stage.write_instances(id, draw, first, instances);
    }
    fn set_instance_count(&mut self, id: ModelId, draw: usize, count: usize) {
        self.stage.set_instance_count(id, draw, count);
    }
    fn write_morph_weights(&mut self, id: ModelId, draw: usize, weights: &[f32]) {
        self.stage.write_morph_weights(id, draw, weights);
    }
    fn write_poses(&mut self, id: ModelId, draw: usize, poses: &[[f32; 4]]) {
        self.stage.write_poses(id, draw, poses);
    }
    fn write_texture(&mut self, texture: u64, rect: [u32; 4], pixels: &[u8]) {
        self.stage.write_texture(texture, rect, pixels);
    }
}

fn buffers<T>(vertices: &[T], indices: &[u32], position: impl Fn(&T) -> [f32; 3]) -> usize {
    assert!(vertices.iter().all(|v| position(v).into_iter().all(f32::is_finite)), "non-finite vertex");
    assert!(indices.iter().all(|&i| (i as usize) < vertices.len()), "index outside {} vertices", vertices.len());
    size_of_val(vertices) + size_of_val(indices)
}

fn finite(instances: &[Instance]) -> bool {
    instances.iter().all(|i| i.columns.iter().flatten().all(|v| v.is_finite()))
}

fn start(code: &str, dir: f64) {
    let _guard = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets"));
    let then = Instant::now();
    let railway = Railway::open().unwrap();
    let line = railway.line("Ka").unwrap();
    let index = line.stops.iter().position(|s| s.code == code).unwrap();
    let at = format!("Ka {code} {dir:+}");
    let pick = Pick { key: "Ka".into(), index, dir, booking: None, vehicle: "312025".into() };
    // 2026-12-29 04:04:32 한국 시각. 출발표 없는 새 운전이다.
    let prefs = Preferences { muted: true, ..Preferences::default() };
    let mut game = railway.depart(&pick, Mode::Drive, prefs, 1_798_484_672_000., None).unwrap_or_else(|_| panic!("{at}: terminal"));
    let sim = &game.sim;
    let station = sim.current_platform();
    assert_eq!(station.stop.code, code, "{at}");
    assert_eq!(sim.course.line.code, "Ka");
    assert_eq!(sim.course.dir, dir);
    assert!(sim.position.is_finite() && (sim.position - station.berth).abs() < 0.01, "{at}");
    eprintln!("{at} departure {:?} d={:.2} m", then.elapsed(), sim.position);

    let mut probe = Probe { phase: "open", ..Probe::default() };
    let mut world = RailWorld::open(sim, &railway.network, Game::first_view(Mode::Drive), 932. / 430., &mut probe).unwrap();
    eprintln!("{at} open {:?} models={}", then.elapsed(), probe.stage.calls.inserted);
    // sim/native.rs Job::open의 첫 render는 Street까지 기다리고 나머지는 예약한다.
    probe.phase = "first";
    world.render(sim, &game.preferences, 1e6, 0., false, &mut probe);
    if matches!(code, "I110" | "I111") {
        assert!(probe.gyeyang_tile, "{at}: missing Gyeyang terrain in the first scene");
    }
    let eye = world.view.eye.position;
    assert!([eye.x, eye.y, eye.z].into_iter().all(f64::is_finite), "{at}");
    assert!(!probe.stage.is_empty() && probe.coaches > 0);
    eprintln!("{at} first {:?} models={} pending={} eye={eye:?}", then.elapsed(), probe.stage.calls.inserted, world.pending());
    probe.phase = "begin";
    game.begin(&mut Stagehand { world: &mut world, sink: &mut probe, complete: true }, 1e6 + 16.);
    assert_eq!(game.stage, Phase::On);
    assert_eq!(game.sim.mode, Mode::Drive);
    assert_eq!(world.view.mode, View::Cab);
    assert_eq!(game.sim.current_platform().stop.code, code);
    eprintln!(
        "{at} complete {:?} models={} draws={} coaches={} rail_web={} max_model_bytes={}",
        then.elapsed(),
        probe.stage.calls.inserted,
        probe.draws,
        probe.coaches,
        probe.rails,
        probe.largest
    );
    world.dispose(&mut probe);
    assert_eq!(probe.unused_group_errors, 0, "{at}: unused material groups outside geometry");
}

#[test]
fn gyeyang_towards_gyulhyeon() {
    start("I110", 1.);
}
#[test]
fn gyeyang_towards_ara() {
    start("I110", -1.);
}
#[test]
fn gyulhyeon_towards_bakchon() {
    start("I111", 1.);
}
#[test]
fn arts_center_underground() {
    start("I125", 1.);
}

#[test]
fn gyulhyeon_towards_gyeyang() {
    start("I111", -1.);
}
#[test]
fn bakchon_towards_gyulhyeon() {
    start("I112", -1.);
}
#[test]
fn ara_towards_gyeyang() {
    start("I109", 1.);
}
