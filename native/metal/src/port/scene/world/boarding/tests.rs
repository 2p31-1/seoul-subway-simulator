use super::*;
use crate::course::Course;
use crate::geom::v3;
use crate::scene::person::Controls;
use crate::scene::world::RailWorld;
use crate::scene::world::stage::Stage;
use crate::scene::world::view::Mode;
use crate::seoul::city::read;
use crate::seoul::environment::{Preferences, environmental_start};
use crate::seoul::network::{Database, departure, seoul_network};
use crate::simulation::{self, Simulation};
use std::f64::consts::PI;
use std::sync::Arc;

const RIGHT: Doorway = Doorway { side: 1., half: 1.56, doors: &[-7., 0., 7.] };

#[test]
fn only_the_open_side_leads_out() {
    assert_eq!(RIGHT.leave([1.2, 0.3], [1., 0.2]), Some(0.));
    assert_eq!(RIGHT.leave([-1.2, 0.3], [-1., 0.]), None);
    // Along the wall, away from it, between two doors, in the aisle.
    assert_eq!(RIGHT.leave([1.2, 0.3], [0.3, 1.]), None);
    assert_eq!(RIGHT.leave([1.2, 0.3], [-1., 0.]), None);
    assert_eq!(RIGHT.leave([1.2, 3.], [1., 0.]), None);
    assert_eq!(RIGHT.leave([0.2, 0.], [1., 0.]), None);
    assert_eq!(RIGHT.leave([1.2, 0.], [0., 0.]), None);
}
#[test]
fn the_platform_leads_in_only_at_a_door() {
    assert_eq!(RIGHT.enter([2.3, 7.2], [-1., 0.1]), Some(7.));
    assert_eq!(RIGHT.enter([2.3, 7.2], [-0.5, 1.]), None);
    assert_eq!(RIGHT.enter([2.3, 7.2], [1., 0.]), None);
    assert_eq!(RIGHT.enter([2.3, 4.], [-1., 0.]), None);
    assert_eq!(RIGHT.enter([3.5, 7.], [-1., 0.]), None);
    assert_eq!(RIGHT.enter([-2.3, 7.], [1., 0.]), None);
}

#[test]
fn the_first_place_to_stand_is_straight_ahead() {
    let all: Vec<_> = spots().collect();
    assert_eq!(all[0], [1.2, 0.]);
    assert!(all.windows(2).all(|p| p[0][1].abs() <= p[1][1].abs()));
    assert!(all.iter().all(|p| p[1].abs() < 2.5));
}

/// Off by every other door of three cars and straight back in by it. Returns
/// what went wrong.
fn visit(route: &str, station: &str, dir: f64) -> Vec<String> {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let line = net.iter().find(|l| l.code == route).unwrap();
    let from = line.stops.iter().position(|s| s.name == station).unwrap();
    let (plan, tracks) = departure(&db, route, from, dir, None, None);
    let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
    let mut sim = Simulation::new(course, Arc::new(plan), simulation::Mode::Drive).unwrap_or_else(|_| panic!("terminal"));
    sim.doors = 1.;
    let prefs = Preferences { time: "12:00".into(), shake: false, passengers: false, ..Preferences::default() };
    sim.environment_start = environmental_start(&prefs, 0., 1_773_975_600_000., None);
    let mut stage = Stage::default();
    let mut world = RailWorld::open(&sim, &net, Mode::Passenger, 16. / 9., &mut stage).unwrap();
    let mut now = 1e6;
    let mut draw = |world: &mut RailWorld, stage: &mut Stage| {
        now += 1000. / 60.;
        world.render(&sim, &prefs, now, 0., true, stage);
    };
    draw(&mut world, &mut stage);
    let (cars, half) = (world.player.body.cars, world.player.body.width / 2.);
    let side = sim.course.door_side(sim.current_platform());
    let mut bad = vec![];
    for car in [0, cars / 2, cars - 1] {
        let doors: Vec<f64> = world.player.spec().doors_of(car).collect();
        for z in doors.iter().step_by(2) {
            let name = format!("{route} {station} {dir} car {car} door {z:.1}");
            world.switch_to(&sim, Mode::Passenger, &mut stage);
            world.passenger_choice(&sim, car, false, &mut stage);
            world.put([0., *z]);
            draw(&mut world, &mut stage);
            world.view.aim(-side * PI / 2., 0.);
            for _ in 0..240 {
                world.stroll(1. / 60., 1., 0., false, &mut stage);
                draw(&mut world, &mut stage);
                if world.view.mode == Mode::Free {
                    break;
                }
            }
            if world.view.mode != Mode::Free {
                bad.push(format!("{name}: stays in at {:?}", world.view.whereabouts()));
                continue;
            }
            for _ in 0..30 {
                world.move_flight(1. / 60., Controls::default());
                draw(&mut world, &mut stage);
            }
            let coach = world.view.coaches[car];
            let person = &world.view.flight.person;
            let mut at = v3(person.eye.x, person.feet, person.eye.z);
            at.sub(coach.position).apply_quaternion(*coach.rotation.clone().invert());
            let gap = at.x * side - half;
            eprintln!("{name}: {gap:.2} m from the car, {:.2} m along, floor {:+.2}", at.z - z, at.y - world.player.body.floor);
            if !(0.35..3.5).contains(&gap) || (at.z - z).abs() > 3. || (at.y - world.player.body.floor).abs() > 0.4 {
                bad.push(format!("{name}: stands at {at:?}"));
            }
            // Back to the door.
            let mut sill = v3(side * half, world.player.body.floor, *z);
            sill.apply_quaternion(coach.rotation).add(coach.position);
            for _ in 0..180 {
                let person = &mut world.view.flight.person;
                person.yaw = (person.eye.x - sill.x).atan2(person.eye.z - sill.z);
                world.move_flight(1. / 60., Controls { forward: true, ..Controls::default() });
                world.board(&mut stage);
                draw(&mut world, &mut stage);
                if world.view.mode == Mode::Passenger {
                    break;
                }
            }
            let back = world.view.whereabouts();
            if world.view.mode != Mode::Passenger || world.view.car != car || back.is_none_or(|p| (p[1] - z).abs() > 1.2) {
                bad.push(format!("{name}: not back, {:?} in car {} at {back:?}", world.view.mode, world.view.car));
            }
        }
    }
    bad
}

#[test]
fn passengers_get_off_and_on_again() {
    let stops = [("K3", "옥수", 1.), ("K2", "강남", 1.), ("K2", "성수", -1.), ("K9", "가양", 1.), ("K1", "용산", 1.), ("Kk", "지석", 1.)];
    let bad: Vec<String> = stops.into_iter().flat_map(|(r, s, d)| visit(r, s, d)).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}
