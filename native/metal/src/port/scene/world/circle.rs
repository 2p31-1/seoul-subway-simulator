//! 2호선 열차가 한 바퀴를 넘는 프레임에 둘레가 빠짐없이 있는지. docs/line-2-circle.md
use super::{RailWorld, stage::Stage, view::Mode};
use crate::course::Course;
use crate::seoul::city::read;
use crate::seoul::environment::Preferences;
use crate::seoul::network::{Database, departure, seoul_network};
use crate::simulation::{self, Simulation};
use std::sync::Arc;

#[test]
fn nothing_is_missing_when_the_train_comes_round() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let stops = &net.iter().find(|l| l.code == "K2").unwrap().stops;
    for (name, dir) in [("성수", 1.), ("성수", -1.), ("강남", 1.), ("잠실나루", -1.)] {
        let at = format!("{name} {dir}");
        let from = stops.iter().position(|s| s.name == name).unwrap();
        let (plan, tracks) = departure(&db, "K2", from, dir, None, None);
        let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let mut sim = Simulation::new(course.clone(), Arc::new(plan), simulation::Mode::Ride).unwrap_or_else(|_| panic!("{at}: terminal"));
        sim.auto_doors = true;
        while sim.position < course.length - 900. {
            sim.step(1.);
        }
        let prefs = Preferences { shake: false, ..Preferences::default() };
        let mut stage = Stage::default();
        let mut world = RailWorld::open(&sim, &net, Mode::Cab, 402. / 874., &mut stage).unwrap_or_else(|e| panic!("{at}: {e}"));
        let mut now = 1e6;
        let mut passed = false;
        for _ in 0..600 {
            let before = sim.position;
            let ready = world.seam.expects().is_some();
            // 만드는 동안의 시간을 준다. 실제 운행에서는 40초가 넘는다.
            world.render(&sim, &prefs, now, 0., before < course.length - 300., &mut stage);
            sim.step(1.);
            now += 1000.;
            if sim.position < before - 1000. {
                assert!(ready, "{at}: 미리 만들지 않음");
                let old = world.view.eye.position;
                let lamps = world.lighting.dots.clone();
                world.render(&sim, &prefs, now, 0., false, &mut stage);
                assert!(world.view.eye.position.distance_to(old) < 5., "{at}: 눈이 {} m 뜀", world.view.eye.position.distance_to(old));
                // 가까운 등은 제자리에 있다.
                for lamp in lamps.iter().filter(|l| l.intensity > 3.) {
                    let near = world.lighting.dots.iter().map(|l| l.position.distance_to(lamp.position)).fold(f64::INFINITY, f64::min);
                    assert!(near < 0.5, "{at}: 등이 {near} m 뜀");
                }
                for i in world.stream.sections() {
                    assert!(world.track.contains_key(&i), "{at}: 선로 {i}이 없음");
                }
                assert!(world.stream.stations().contains(&0), "{at}");
                for i in world.stream.stations() {
                    assert!(world.stations.contains_key(i), "{at}: 역 {i}이 없음");
                }
                assert!(world.track.len() == world.stream.sections().count(), "{at}: 지난 선로가 남음");
                assert!(world.seam.expects().is_none(), "{at}");
                passed = true;
                break;
            }
        }
        assert!(passed, "{at}: 한 바퀴를 넘지 못함");
    }
}
