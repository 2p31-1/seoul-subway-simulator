//! The expresses which set out from Dongincheon open and come into motion on
//! both timetables, with every train of Line 1.
use super::{RailWorld, stage::Stage, view::Mode};
use crate::course::Course;
use crate::seoul::city::read;
use crate::seoul::environment::{Preferences, environmental_start};
use crate::seoul::network::{Database, departure, seoul_network};
use crate::seoul::service::{departures, local, read_runs, runs_file};
use crate::simulation::{self, Phase, Simulation};
use std::sync::Arc;

#[test]
fn the_yongsan_express_sets_out() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let line = net.iter().find(|l| l.code == "K1").unwrap();
    let stop = |name: &str| line.stops.iter().position(|s| s.name == name).unwrap();
    let (from, to) = (stop("동인천"), stop("용산") as f64);
    let cars = ["312025", "311047", "5111", "312014"];
    for day in [0., 1.] {
        let runs = read_runs(&read(&format!("data/{}", runs_file("K1", day))).unwrap(), "K1").unwrap();
        let mut all = departures(&runs, "K1", from, -1., day);
        all.retain(|b| !local(&b.run) && b.run.calls.last().unwrap().station == to);
        assert!(all.len() > 60, "{day}: {}", all.len());
        for (i, booking) in all.iter().step_by(11).enumerate() {
            let at = format!("{day} {}", booking.run.number);
            let (plan, tracks) = departure(&db, "K1", from, -1., Some(booking), Some(cars[i % 4]));
            let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            let mode = if i % 2 == 0 { simulation::Mode::Drive } else { simulation::Mode::Ride };
            let mut sim = Simulation::new(course, Arc::new(plan), mode).unwrap_or_else(|_| panic!("{at}: terminal"));
            let prefs = Preferences { shake: false, ..Preferences::default() };
            let booked = sim.plan.service.as_ref().map(|s| s.start);
            assert!(booked.is_some(), "{at}");
            sim.environment_start = environmental_start(&prefs, 0., 1_773_975_600_000., booked);
            let mut stage = Stage::default();
            let view = if i % 2 == 0 { Mode::Cab } else { Mode::Passenger };
            let mut world = RailWorld::open(&sim, &net, view, 402. / 874., &mut stage).unwrap_or_else(|e| panic!("{at}: {e}"));
            sim.auto_doors = true;
            sim.ato = mode == simulation::Mode::Drive;
            for second in 0..150 {
                world.render(&sim, &prefs, 1e6 + f64::from(second) * 1000., 0., true, &mut stage);
                if sim.position - world.course.stations[sim.current].berth > 100. {
                    break;
                }
                sim.step(1.);
            }
            assert_eq!(sim.phase, Phase::Driving, "{at}");
        }
    }
}
