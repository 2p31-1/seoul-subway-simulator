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
