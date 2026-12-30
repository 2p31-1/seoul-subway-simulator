//! 능곡 통과 직전의 맞은편 열차를 장면에 넘길 때까지 추적한다.
//! Stage에는 실제 카메라 절두체, 깊이 가림과 GPU 명령 기록이 없다.
use super::{Consist, OtherTrains, Surfaces, Traffic, TrainView, Vector3, v3};
use crate::model::{Model, Shape};
use crate::scene::traffic::free_timetable;
use crate::scene::train_contact::Bounds;
use crate::scene::world::stage::Stage;
use crate::seoul::network::{Database, departure_course, seoul_network};
use crate::seoul::service::{read_runs, runs_file};

const MONDAY: f64 = 1_798_383_600.0;

fn data(name: &str) -> Option<Vec<u8>> {
    crate::seoul::city::read(&format!("data/{name}")).ok()
}

// Same centre criterion as traffic::continuity. The box and sphere observations
// below use the same cone, not the renderer's actual minimum projected radius.
struct Eye {
    position: Vector3,
    dx: f64,
    dz: f64,
}

impl Eye {
    fn near(&self, point: Vector3) -> bool {
        let d = point.distance_to(self.position);
        let ahead = (point.x - self.position.x) * self.dx + (point.z - self.position.z) * self.dz;
        d <= 120.0 && ahead > d * 30_f64.to_radians().cos()
    }

    // Intersection with a conservative horizontal wedge. A negative answer
    // rejects a sphere, a positive answer alone cannot prove line of sight.
    fn overlaps(&self, p: Vector3, radius: f64) -> bool {
        let x = p.x - self.position.x;
        let z = p.z - self.position.z;
        let a = 30_f64.to_radians();
        (x * self.dz - z * self.dx).abs() * a.cos() <= (x * self.dx + z * self.dz) * a.sin() + radius
    }
}

fn owner(model: &Model, mut node: usize) -> Option<usize> {
    loop {
        match model.nodes[node].parent? {
            0 => return node.checked_sub(1),
            next => node = next,
        }
    }
}

#[test]
fn neunggok_consist_reaches_stage() {
    let db = Database::read(&data("seoul.json").unwrap()).unwrap();
    let network = seoul_network(&db);
    let end = db.route("Kc").stops.iter().position(|s| s.code == "K321").unwrap();
    let runs = read_runs(&data(&runs_file("Kc", 0.)).unwrap(), "KcS").unwrap();
    let train = runs.iter().find(|r| r.key == "KcS" && r.number == "K2505").unwrap();
    let index = train.calls.iter().position(|s| s.station == end as f64).unwrap();
    let pass = train.calls[index].dep;
    assert!(train.calls[index].arr == 0. && train.calls[index + 1].arr > pass);
    let (plan, course) = departure_course(&db, "Kc", end + 1, -1., None, None);
    let station = course.stations.iter().find(|s| s.stop.code == "K321").unwrap();
    let player = station.meets - 2. * course.half_train - 20.;
    let point = course.frame(course.shift(player, course.half_train - 1.5));
    let eye = Eye { position: v3(point.x, point.y + 3.1, point.z), dx: point.dx, dz: point.dz };
    let table = free_timetable(&plan, &course, &network, data).unwrap();
    let mut traffic = Traffic::new(&course, player, 0., Some(table));
    let kit = Surfaces::open();
    let mut stage = Stage::default();
    let mut other = Consist::new(OtherTrains::assemble(&course, &kit), &mut stage);
    // 비교 대상은 양쪽 판본의 공통 차체다. 분리된 대차는 중경으로 고정한다.
    // 그리기 항목 수가 달라질 수 있어 차량마다 불투명 차체 자체를 대조한다.
    let view = TrainView { eye: eye.position, detailed: false };
    let count = other.cars.len();
    assert!(count > 0 && count == other.train.spec.count as usize);
    let mut last = vec![false; count];
    let (mut lost, mut stale, mut blocked) = (0usize, 0usize, 0usize);
    eprintln!("V55 K321 player={player:.4} pass={pass:.3} eye={:?} along={:.6},{:.6} detailed=false", eye.position, eye.dx, eye.dz);

    for tick in -2..=2 {
        let elapsed = f64::from(tick + 2) * 0.1;
        let now = pass + f64::from(tick) * 0.1;
        traffic.update(&course, None, player, elapsed, Some(MONDAY + now), None);
        let listed = traffic.scene_runs().any(|(n, rev, ..)| n == Some("K2505") && rev);
        let active = traffic
            .scene_runs()
            .filter(|(_, rev, d, ..)| *rev && ((d - player).abs() - traffic.distance).abs() < 0.001)
            .min_by(|a, b| {
                let delta = |speed: f64| (speed * 3.6 - traffic.other.motion.speed).abs();
                delta(a.3).total_cmp(&delta(b.3))
            })
            .and_then(|r| r.0);
        let target = active == Some("K2505") && !traffic.other.cars.is_empty();
        other.update(&kit, &mut stage, &traffic.other, elapsed, view);
        // One distant consist only. Its root is merged at zero by Stage::whole.
        let model = stage.whole();
        let mut close = 0usize;
        for (car, previous) in last.iter_mut().enumerate() {
            let seen = traffic.other.cars.iter().find(|p| p.car == car);
            let body = &other.cars[car];
            let mut draws = model.draws.iter().filter(|d| owner(&model, d.node) == Some(car));
            let mut staged = 0usize;
            let mut instances = 0usize;
            let mut large = 0usize;
            let mut batch_bounds = 0usize;
            for d in draws.clone() {
                staged += 1;
                instances += d.instances.len();
                large += usize::from(d.instances.len() >= 16);
                batch_bounds += usize::from(!d.instances.is_empty() && d.sphere.is_some());
            }
            if body.visible != seen.is_some() || (seen.is_none() && staged != 0) {
                stale += 1;
            }
            let Some(pose) = seen.filter(|_| target) else {
                lost += usize::from(*previous);
                *previous = false;
                continue;
            };
            let [x, y, z] = pose.position;
            *previous = eye.near(v3(x, y, z));
            close += usize::from(*previous);
            // 대차도 차체와 같은 재질을 쓴다. 대차만 남은 경우는 차체로 세지 않는다.
            let shell = draws.find(|d| {
                if d.material != other.train.coatings.keys[0] {
                    return false;
                }
                let b = d.shape.bounding_box();
                Bounds { min: b.min, max: b.max }.is_shell(other.train.spec.length)
            });
            let Some((d, bounds)) = shell.zip(body.shell) else {
                blocked += usize::from(*previous);
                eprintln!("V55 t={now:.1} car={car} near={previous} shell={} box={} gpu=na", shell.is_some(), body.shell.is_some());
                continue;
            };
            let world = model.world(d.node);
            let mut sphere = d.sphere.unwrap_or_else(|| match &d.shape {
                Shape::Coach(g) => g.sphere,
                Shape::Standard(g) => g.sphere.unwrap_or_else(|| g.bounding_sphere()),
            });
            sphere.apply_matrix4(world);
            let mut corners = 0;
            for x in [bounds.min.x, bounds.max.x] {
                for y in [bounds.min.y, bounds.max.y] {
                    for z in [bounds.min.z, bounds.max.z] {
                        corners += usize::from(eye.near(*v3(x, y, z).apply_matrix4(body.body)));
                    }
                }
            }
            let hit = eye.overlaps(sphere.center, sphere.radius);
            let same = world.elements.iter().zip(body.body.elements).all(|(a, b)| (a - b).abs() < 1e-5);
            if *previous && (!same || (d.culled && !hit && corners > 0)) {
                blocked += 1;
            }
            eprintln!(
                "V55 t={now:.1} car={car} xyz={:.3?} near={previous} corners={corners} box={bounds:.3?} sphere={sphere:.3?} wedge={hit} same={same} staged={staged} instances={instances} groups16={large} batch_bounds={batch_bounds} gpu=na",
                pose.position
            );
        }
        eprintln!(
            "V55 t={now:.1} run=K2505 listed={listed} active={active:?} placed={} near={close} staged_slot={} box={} lost={lost} blocked={blocked} stale={stale} frustum=na encoded=na",
            if target { traffic.other.cars.len() } else { 0 }, model.draws.len(), if target { "checked" } else { "na" }
        );
        if tick == -1 {
            assert!(target && close > 0, "precondition: K2505 must be near before the branch");
            assert_eq!((traffic.other.cars.len(), close), (8, 3), "K2505 placement before the branch");
        }
    }
    assert_eq!((lost, blocked, stale), (0, 0, 0), "K2505 placement loss / stage or bounds issue / stale model");
}

// Compare the actual visible opaque shell draws after Stage::whole merges the
// models. The furnished player cab replaces the hidden lead exterior, so its
// new root index is not its car number. The rear cab turns below its anchor.
fn seoul_shells(
    run: &str,
    now: f64,
    stage: &Stage,
    key: crate::material::Mat,
    length: f64,
    cars: &[crate::scene::train_contact::Coach],
    positions: &[Vector3],
    parts: Option<&[[std::sync::Arc<crate::model::CoachGeometry>; 3]]>,
) -> [f64; 2] {
    let model = stage.whole();
    let mut bodies = vec![];
    let mut counts = vec![[0usize; 3]; cars.len()];
    let mut large = 0;
    if let Some(parts) = parts {
        assert_eq!(parts.len(), cars.len());
    }
    for d in &model.draws {
        if d.material != key {
            continue;
        }
        let b = d.shape.bounding_box();
        let shell_size = Bounds { min: b.min, max: b.max }.is_shell(length);
        large += usize::from(shell_size);
        if let Some(parts) = parts {
            // Stage::whole filters hidden nodes and draws. Gear is a separate
            // active draw spanning both the bogies and the roof. It can pass
            // the same size test with exactly the same coating and transform.
            let car = owner(&model, d.node).expect("no opposing car root");
            let kind = match &d.shape {
                Shape::Coach(g) => parts[car].iter().position(|p| std::sync::Arc::ptr_eq(g, p)),
                Shape::Standard(_) => None,
            };
            let Some(kind) = kind else {
                assert!(!shell_size, "{run} t={now} car={car} unaccounted large opaque draw");
                continue;
            };
            counts[car][kind] += 1;
            assert!(d.visible && d.layers & 1 != 0 && d.range.is_none() && d.instances.is_empty());
            assert_eq!(d.topology, crate::model::Topology::Triangles);
            let aligned = model.world(d.node).elements.iter().zip(cars[car].body.elements).all(|(a, b)| (a - b).abs() < 1e-5);
            eprintln!(
                "V55_PART run={run} t={now:.1} car={car} node={} part={} min={:.3?} max={:.3?} large={shell_size} aligned={aligned}",
                d.node, ["body", "simple", "detailed"][kind], b.min, b.max
            );
            assert!(aligned, "{run} t={now} car={car} displaced component");
            if kind != 0 {
                continue;
            }
            assert!(shell_size, "{run} t={now} car={car} undersized shell");
        }
        if shell_size {
            bodies.push(d);
        }
    }
    if parts.is_some() {
        for (car, active) in counts.iter().enumerate() {
            // TrainView::detailed=false requires one middle equipment draw.
            assert_eq!(*active, [1, 1, 0], "{run} t={now} car={car} body/simple/detailed");
        }
    }
    eprintln!("V55_SEOUL run={run} t={now:.1} poses={} cars={} opaque_shells={} large={large} gpu=na", positions.len(), cars.len(), bodies.len());
    assert_eq!((positions.len(), cars.len(), bodies.len()), (10, 10, 10), "{run} t={now} missing or duplicate body");
    let mut used = std::collections::BTreeSet::new();
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    let same = |a: crate::geom::Matrix4, b: crate::geom::Matrix4| {
        a.elements.iter().zip(b.elements).all(|(x, y)| (x - y).abs() < 1e-5)
    };
    for (car, (pose, slot)) in positions.iter().zip(cars).enumerate() {
        assert!(slot.visible && slot.shell.is_some(), "{run} t={now} car={car} hidden");
        let mut matched = bodies.iter().filter(|d| same(model.world(d.node), slot.body));
        let draw = matched.next().unwrap_or_else(|| panic!("{run} t={now} car={car} missing"));
        assert!(matched.next().is_none(), "{run} t={now} car={car} duplicate");
        let root = owner(&model, draw.node).expect("body has no car node") + 1;
        assert!(used.insert(root) && same(model.world(root), slot.anchor), "{run} t={now} car={car} stale root");
        let [x, y, z] = [12, 13, 14].map(|i| model.world(root).elements[i]);
        let delta = v3(x, y, z).distance_to(*pose);
        assert!(delta < 1e-5 && positions[..car].iter().all(|p| p.distance_to(*pose) > 0.1));
        let world = model.world(draw.node);
        let xyz = [12, 13, 14].map(|i| world.elements[i]);
        let mut b = draw.shape.bounding_box();
        if let Some(parts) = parts {
            // Count equipment in the occupied height, never as a second car.
            b.union(Shape::Coach(parts[car][1].clone()).bounding_box());
            assert_eq!(slot.shell, Some(Bounds { min: b.min, max: b.max }));
        }
        let (mut bottom, mut top) = (f64::INFINITY, f64::NEG_INFINITY);
        for u in [b.min.x, b.max.x] {
            for v in [b.min.y, b.max.y] {
                for w in [b.min.z, b.max.z] {
                    let height = v3(u, v, w).apply_matrix4(world).y;
                    bottom = bottom.min(height);
                    top = top.max(height);
                }
            }
        }
        low = low.min(bottom);
        high = high.max(top);
        eprintln!(
            "V55_BODY run={run} t={now:.1} car={car} root={root} rail=[{x:.4},{y:.4},{z:.4}] body={xyz:.4?} shell_y=[{bottom:.4},{top:.4}] delta={delta:.6}"
        );
    }
    [low, high]
}

#[test]
fn seoul_two_levels_reach_stage() {
    use crate::scene::world::{player::Player, state, view::{Mode as Camera, View}};
    use crate::seoul::{map::l1::seoul_bay, service::Booking};
    use crate::simulation::{Mode, Phase, Simulation};
    use std::sync::Arc;

    // The fixed front view does not use a walking surface to place coaches.
    struct Flat;
    impl crate::scene::person::Terrain for Flat {
        fn ground(&self, _: f64, _: f64) -> f64 { 0. }
        fn open(&self, _: f64, _: f64) -> bool { false }
        fn ready(&self, _: f64, _: f64, _: f64) -> bool { true }
        fn stamp(&self) -> u64 { 0 }
        fn shells(&self, _: f64, _: f64, _: f64, _: &mut dyn FnMut(&crate::scene::solids::Shell)) {}
    }

    let db = Database::read(&data("seoul.json").unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let runs = read_runs(&data(&runs_file("K1S", 0.)).unwrap(), "K1S").unwrap();
    let run = runs.iter().find(|r| r.key == "K1S" && r.number == "K1904").unwrap();
    let arrival = run.calls.last().unwrap().arr;
    assert!(arrival == 29340. && run.next.is_none() && run.dir < 0.);
    let booking = Booking { run: run.clone(), runs: runs.clone(), day: 0., at: 0 };
    let (plan, c) = departure_course(&db, "K1S", run.calls[0].station as usize, -1., Some(&booking), None);
    let bay = seoul_bay(&c).unwrap();
    assert!(!c.tunnel(bay.berth));
    let previous = &run.calls[run.calls.len() - 2];
    let speed = (bay.berth - c.stations[c.travel_index(previous.station as usize)].d) / (arrival - previous.dep);
    let mut surface = [[0.; 2]; 5];
    {
        let mut sim = Simulation::new(c.clone(), Arc::new(plan), Mode::Drive).ok().unwrap();
        assert_eq!(sim.plan.train.as_ref().unwrap().number, "K1904");
        assert_eq!(sim.last, bay.index);
        let kit = Surfaces::open();
        let mut stage = Stage::default();
        let mut own = Player::new(Player::assemble(&c, &kit, &sim, &net), &kit, &mut stage, None);
        let mut view = View::new(&c, Camera::Front, 16. / 9.);
        let start = sim.service_time() - sim.elapsed;
        sim.target = bay.index;
        sim.doors = 0.;
        for tick in -2..=2 {
            // Matched input to traffic::continuity, not a simulation of braking.
            let offset = f64::from(tick) * 0.1;
            let now = arrival + offset;
            sim.position = bay.berth + speed * offset.min(0.);
            sim.elapsed = now - start;
            sim.speed = if tick < 0 { speed } else { 0. };
            sim.phase = if tick < 0 { Phase::Driving } else { Phase::Stopped };
            sim.current = if tick < 0 { sim.calls[sim.calls.len() - 2] } else { sim.last };
            view.locate(&c, &Flat, &own.body, &state::motion(&sim), false, |_, _| (0., 0.));
            own.place(&kit, &mut stage, &sim, &view, [1., 0.]);
            let moving = own.moving();
            let positions: Vec<_> = (0..10).map(|i| {
                let d = c.car(sim.position, f64::from(i));
                assert!(!c.tunnel(d), "surface car={i} t={now} in tunnel");
                let p = c.coach(d);
                v3(p.x, p.y, p.z)
            }).collect();
            eprintln!("V55_SURFACE run=K1904 t={now:.1} d={:.4} elapsed={:.3} speed={:.3}", sim.position, sim.elapsed, sim.speed);
            surface[(tick + 2) as usize] = seoul_shells("K1904", now, &stage, own.coatings().keys[0], moving.length, moving.cars, &positions, None);
        }
        own.dispose(&kit, &mut stage);
    }

    let (plan, c) = departure_course(&db, "K1", 0, 1., None, None);
    let stop = c.stations.iter().find(|s| s.stop.code == "133").unwrap();
    assert!(c.tunnel(stop.d) && seoul_bay(&c).is_none());
    for side in [1., -1.] {
        let d = stop.d - side * (2. * c.half_train + 32.);
        let bore = [-1., 0., 1.].map(|k| c.tunnel(d + k * c.half_train));
        let observer: Vec<_> = (0..10).map(|i| c.tunnel(c.car(d, f64::from(i)))).collect();
        let point = c.frame(c.shift(d, side * (c.half_train - 1.5)));
        let view = TrainView { eye: v3(point.x, point.y + 3.1, point.z), detailed: false };
        eprintln!("V55_OBSERVER side={side} d={d:.4} ends_center={bore:?} car_centers={observer:?} eye={:?}", view.eye);
        let table = free_timetable(&plan, &c, &net, data).unwrap();
        let mut traffic = Traffic::new(&c, d, 0., Some(table));
        let kit = Surfaces::open();
        let mut stage = Stage::default();
        let train = OtherTrains::assemble(&c, &kit);
        let parts = train.other_opaque_parts();
        let mut other = Consist::new(train, &mut stage);
        for tick in -2..=2 {
            let elapsed = f64::from(tick + 2) * 0.1;
            let now = arrival + f64::from(tick) * 0.1;
            traffic.update(&c, None, d, elapsed, Some(MONDAY + now), None);
            let count = |name| traffic.scene_runs().filter(|r| r.0 == Some(name)).count();
            assert_eq!((count("K1904"), count("S28")), (0, 1), "underground list at {now}");
            let (id, _, at, _, interval) = traffic.scene_runs()
                .filter(|(_, rev, at, ..)| *rev && ((at - d).abs() - traffic.distance).abs() < 0.001)
                .min_by(|a, b| {
                    let diff = |v: f64| (v * 3.6 - traffic.other.motion.speed).abs();
                    diff(a.3).total_cmp(&diff(b.3))
                }).unwrap();
            assert!(id == Some("S28") && !interval);
            other.update(&kit, &mut stage, &traffic.other, elapsed, view);
            let length = other.train.spec.length;
            assert_eq!(traffic.other.cars.len(), 10, "S28 placements t={now} side={side}");
            let positions: Vec<_> = (0..10).map(|i| {
                let p = traffic.other.cars.iter().find(|p| p.car == i).expect("S28 missing car");
                let [x, y, z] = p.position;
                let center = at - c.half_train + length * (i as f64 + 0.5);
                assert!(c.tunnel(center), "S28 car={i} t={now} outside subway");
                let extra = traffic.passing.cars.iter().chain(traffic.same.iter().flat_map(|(_, s)| &s.cars));
                for q in extra {
                    let [a, b, h] = q.position;
                    assert!(v3(a, b, h).distance_to(v3(x, y, z)) > 0.1, "S28 duplicate car={i}");
                }
                v3(x, y, z)
            }).collect();
            let below = seoul_shells("S28", now, &stage, other.train.coatings.keys[0], length, &other.cars, &positions, Some(&parts));
            let above = surface[(tick + 2) as usize];
            let gap = above[0] - below[1];
            eprintln!("V55_LEVELS side={side} t={now:.1} surface_y={above:.3?} subway_y={below:.3?} clear_y={gap:.3} K1904=0 S28=1 gpu=na");
            assert!(gap > 0., "opaque train bodies overlap in height");
        }
        other.dispose(&kit, &mut stage);
    }
}
