//! 엇갈려 지나는 다른 노선의 고가가, 건너는 토막이 없는 동안에도 가까이 있으면 보이는지.
use super::{RailWorld, stage::Stage, stream::SECTION, view::Mode};
use crate::course::Course;
use crate::material::WEB_LOOK;
use crate::seoul::city::read;
use crate::seoul::environment::Preferences;
use crate::seoul::network::{Database, departure, seoul_network};
use crate::simulation::{self, Simulation};
use std::sync::Arc;

/// 경전철은 의정부역 옆에서 1호선 고가의 남쪽 끝을 지난 뒤 2.2 km를 돌아 그 위를 건넌다. 건너는 토막에 고가가 매여 있을 때는 그 앞에서도,
/// 건넌 뒤에도 고가가 없어 땅의 두 선로가 허공에서 끊겼다.
#[test]
fn the_viaduct_of_line_one_stays_beside_the_light_rail() {
    /// 두 노선이 만나는 자리.
    const MEETS: [f64; 2] = [5964.75, -19705.5];
    if WEB_LOOK {
        return;
    }
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let stops = &net.iter().find(|l| l.code == "Kj").unwrap().stops;
    let from = stops.iter().position(|s| s.name == "경전철의정부").unwrap();
    let (plan, tracks) = departure(&db, "Kj", from, 1., None, None);
    let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
    let away = |d: f64| {
        let p = course.frame(d);
        (p.x - MEETS[0]).hypot(p.z - MEETS[1])
    };
    let meets = (0..course.length as i32).map(f64::from).min_by(|a, b| away(*a).total_cmp(&away(*b))).unwrap();
    let mut sim = Simulation::new(course.clone(), Arc::new(plan), simulation::Mode::Ride).unwrap_or_else(|_| panic!("terminal"));
    sim.auto_doors = true;
    let prefs = Preferences { shake: false, ..Preferences::default() };
    let mut stage = Stage::default();
    let mut world = RailWorld::open(&sim, &net, Mode::Cab, 402. / 874., &mut stage).unwrap();
    let mut now = 1e6;
    // 의정부역의 승강장과, 건넌 뒤 300 m.
    for at in [sim.position, meets + 300.] {
        for _ in 0..3600 {
            if sim.position >= at {
                break;
            }
            sim.step(1.);
        }
        assert!(sim.position >= at, "{at:.0} m에 닿지 못함");
        now += 1000.;
        world.render(&sim, &prefs, now, 0., true, &mut stage);
        let section = (meets / SECTION).floor() as i64;
        assert!(!world.stream.sections().contains(&section), "{:.0}: 건너는 토막이 있어 가리지 못함", sim.position);
        assert!(world.viaduct.as_ref().is_some_and(Option::is_some), "{:.0}: 고가가 없음", sim.position);
    }
    world.dispose(&mut stage);
}
