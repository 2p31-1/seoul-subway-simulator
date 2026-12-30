//! Exercise the same clock, railway and train poses used by the scene.
use super::*;
use crate::seoul::network::{Database, departure, seoul_network};
use crate::seoul::service::departures;

const MONDAY: f64 = 1_798_383_600.; // 2026-12-28 at midnight KST

fn read(name: &str) -> Option<Vec<u8>> {
    crate::seoul::city::read(&format!("data/{name}")).ok()
}

/// Check individual cars, not just the service list or a pair of points on the map.
#[test]
fn free_run_has_both_neighbours_on_their_rails_at_guui_and_sanggye() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    for (key, name, day, time, ahead, behind, fractions) in [
        ("K2", "구의", 0, 65_835., "S2368", "S2370", [45. / 60., 45. / 120.]),
        ("K2", "구의", 1, 33_855., "S2108", "S2110", [45. / 60., 45. / 120.]),
        ("K4", "상계", 0, 28_280., "S4035", "S4543", [50. / 90., 70. / 150.]),
    ] {
        let from = db.route(key).stops.iter().position(|s| s.name == name).unwrap();
        let (plan, tracks) = departure(&db, key, from, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
        let start = st.berth;
        let tables = free_timetable(&plan, &c, &net, read).unwrap();
        let mut traffic = Traffic::new(&c, start, 0., Some(tables));
        let clock = MONDAY - day as f64 * 86400. + time;
        traffic.update(&c, None, start, 0., Some(clock), None);
        let prev = if c.closed_circuit() { c.stations.len() - 2 } else { st.index - 1 };
        let front = st.d + fractions[0] * (c.stations[st.index + 1].d - st.d);
        let back = c.stations[prev + 1].d - fractions[1] * (c.stations[prev + 1].d - c.stations[prev].d);
        for (number, position) in [(ahead, front), (behind, back)] {
            let named = |id| traffic.free_train(id).is_some_and(|t| t.number == number);
            let mut list = traffic.same.iter().filter(|(id, _)| named(*id));
            let (id, shown) = list.next().unwrap_or_else(|| panic!("{key} {name} {number} missing"));
            assert!(list.next().is_none() && *id % 2 == day);
            assert!(shown.updated && shown.motion.speed > 0. && !shown.motion.standing && shown.open() == 0.);
            assert_eq!(shown.cars.len(), c.line.train.count as usize, "{number}");
            let centre = c.on_the_way(position, false);
            for pose in &shown.cars {
                let spot = c.frame(c.car(centre, pose.car as f64));
                let off = (spot.x - pose.position[0]).hypot(spot.z - pose.position[2]);
                assert!(off < 0.05, "{name} {number} car {}: {off:.3}m", pose.car);
            }
        }
        if key == "K2" && day == 0 {
            assert!(!traffic.other.cars.is_empty() && traffic.distance < 300.);
        }
    }
}

#[test]
fn baengma_and_daegok_show_the_same_branch_stop_with_and_without_a_booking() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let runs = read_runs(&read(&runs_file("Kc", 0.)).unwrap(), "Kc").unwrap();
    for (name, ride, clock) in [("백마", "K5704", 31_280.5), ("대곡", "K5024", 31_560.)] {
        let index = db.route("Kc").stops.iter().position(|s| s.name == name).unwrap();
        let booked = departures(&runs, "Kc", index, -1., 0.).into_iter().find(|b| b.run.number == ride).unwrap();
        let [free, reserved] = [None, Some(&booked)].map(|booking| {
            let (plan, tracks) = departure(&db, "Kc", index, -1., booking, None);
            let c = Course::new(&plan.line, -1., &tracks);
            let s = c.stations.iter().find(|s| s.stop.name == name).unwrap();
            let tables = free_timetable(&plan, &c, &net, read);
            assert_eq!(tables.is_some(), booking.is_none());
            let elapsed = plan.service.as_deref().map_or(0., |service| clock - service.start);
            assert!(elapsed >= 0.);
            let mut scene = Traffic::new(&c, s.berth, elapsed, tables);
            scene.update(&c, plan.service.as_deref(), s.berth, elapsed, Some(MONDAY + clock), None);
            let mut seen = scene.scene_runs().filter(|t| t.0 == Some("K2505") && t.1);
            let (_, _, at, speed, estimate) = seen.next().unwrap();
            assert!(seen.next().is_none() && !estimate && (at - s.meets).abs() < 0.001 && speed == 0.);
            drop(seen);
            assert_eq!(scene.other.motion.station, s.index);
            assert!(scene.other.motion.standing && scene.other.open() == 1.);
            assert_eq!(scene.other.cars.len(), c.line.train.count as usize);
            scene.other
        });
        assert_eq!((free.motion.left, free.motion.right), (reserved.motion.left, reserved.motion.right));
        for (a, b) in free.cars.iter().zip(&reserved.cars) {
            let offset = (a.position[0] - b.position[0]).hypot(a.position[2] - b.position[2]);
            assert!(offset < 0.3, "{name} car {}: {offset:.3}m", a.car);
        }
    }
}
