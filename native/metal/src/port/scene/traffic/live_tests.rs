//! Exercise the same clock, railway and train poses used by the scene.
use super::*;
use crate::seoul::network::{Database, departure, seoul_network};
use crate::seoul::service::{actual, departures};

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
        for (number, index, fraction) in [(ahead, st.index, fractions[0]), (behind, prev, 1. - fractions[1])] {
            let named = |id| traffic.free_train(id).is_some_and(|t| t.number == number);
            let mut list = traffic.same.iter().filter(|(id, _)| named(*id));
            let (id, shown) = list.next().unwrap_or_else(|| panic!("{key} {name} {number} missing"));
            assert!(list.next().is_none() && *id % 2 == day);
            assert!(shown.updated && shown.motion.speed > 0. && !shown.motion.standing && shown.open() == 0.);
            assert_eq!(shown.cars.len(), c.line.train.count as usize, "{number}");
            // Keep the original clock and the scheduled leg as independent
            // checks. Project all bogies from the physical centre, not the
            // constant-speed fraction of the station spacing.
            let train = traffic.free_train(*id).unwrap();
            let a = c.stations[index].d;
            let b = c.stations[index + 1].d;
            let leg = train.calls.windows(2).find(|w| w[0].station == a && w[1].station == b).unwrap();
            let linear = (time - leg[0].dep) / (leg[1].arr - leg[0].dep);
            assert!((linear - fraction).abs() < 1e-7, "{number} wrong timetable leg");
            let p = counterpart(&train.calls, time, false).unwrap();
            assert!(a < p.at && p.at < b && p.v > 0.);
            assert!((shown.motion.speed / 3.6 - p.v).abs() < 1e-6);
            eprintln!("NEIGHBOUR {number} old={} actual={} v={}", a + fraction * (b - a), p.at, p.v);
            let centre = c.on_the_way(p.at, false);
            for pose in &shown.cars {
                let spot = c.frame(c.car(centre, pose.car as f64));
                let off = (spot.x - pose.position[0]).hypot(spot.z - pose.position[2]);
                assert!(off < 0.05, "{name} {number} car {}: {off:.3}m", pose.car);
            }
        }
        if key == "K2" && day == 0 {
            guui_approach(&mut traffic, &c, st, clock);
        }
    }
}

/// At the original weekday snapshot S2349 has run for 45 s. The published
/// 60 s leg is shorter than the two traction ranges and braking allow.
fn guui_approach(traffic: &mut Traffic, c: &Course, guui: &Platform, clock: f64) {
    const NOW: f64 = 65_835.;
    const DT: f64 = 0.125;
    assert_eq!(clock, MONDAY + NOW);
    let id = traffic.visible_other.expect("S2349 missing at 18:17:15");
    assert_eq!(id % 2, 0);
    let row = &traffic.timetable.as_ref().unwrap()[0].against[id / 2];
    assert!(row.reverse && row.number == "S2349");
    let gangbyeon = &c.stations[guui.index + 1];
    assert_eq!((gangbyeon.stop.code.as_str(), guui.stop.code.as_str()), ("214", "213"));
    let i = row.calls.windows(2).position(|w| w[0].station == gangbyeon.d && w[1].station == guui.d).unwrap();
    let (a, b) = (&row.calls[i], &row.calls[i + 1]);
    assert_eq!((a.arr, a.dep, b.arr, b.dep), (65_760., 65_790., 65_850., 65_880.));
    assert_eq!(actual(&row.calls, i), (a.arr, a.dep), "delay before Gangbyeon");
    let (arrive, leave) = actual(&row.calls, i + 1);
    let length = a.station - b.station;
    let linear = length * (b.arr - NOW) / (b.arr - a.dep);
    assert!(linear < 300. && !traffic.other.cars.is_empty());

    // Independent of Plan and counterpart. Each symmetric jerk ramp covers
    // its mean end speed times its duration. The rest is cruise at 80 km/h.
    let (top, pull, brake, power, jerk) = (80. / 3.6, 3. / 3.6, 3.5 / 3.6, 9.17, 0.90);
    let (knee, effort) = (power / pull, power / top);
    let low = knee / pull + pull / jerk;
    let high = (top - knee) / effort + effort / jerk;
    let braking = top / brake + brake / jerk;
    let powered = (knee * low + (knee + top) * high) / 2.;
    let cruise = (length - powered) / top - braking / 2.;
    let full_speed = a.dep + low + high;
    assert!(full_speed < NOW && NOW + 1. < full_speed + cruise);
    assert!((arrive - (full_speed + cruise + braking)).abs() < 1e-6);
    assert!(arrive > b.arr && leave == b.dep);
    let initial = length - powered - (NOW - full_speed) * top;
    let entry = (initial - 300.) / top;
    assert!(entry > 0. && entry < 1.);
    eprintln!("GUUI S2349 id={id} length={length:.6} t={NOW} linear={linear:.6} actual={initial:.6} entry_after={entry:.6} arrive={arrive:.6} leave={leave}");

    // Keep the original frame. Follow the very same train through 300 m,
    // braking and the shortened dwell, without resetting the visible slot.
    let mut previous = None;
    let mut cars = [[0.; 3]; 10];
    let mut opened = false;
    for tick in 0..=360 {
        let dt = f64::from(tick) * DT;
        if tick > 0 {
            traffic.update(c, None, guui.berth, dt, Some(clock + dt), None);
        }
        assert_eq!(traffic.visible_other, Some(id), "S2349 at +{dt}");
        let mut found = traffic.scene_runs().filter(|t| t.0 == Some("S2349") && t.1 && !t.4);
        let (_, _, at, v, _) = found.next().unwrap();
        assert!(found.next().is_none());
        let shown = &traffic.other;
        assert!(shown.updated && (shown.motion.speed / 3.6 - v).abs() < 1e-6);
        assert_eq!(shown.cars.len(), 10);
        assert!((traffic.distance - (at - guui.berth)).abs() < 1e-6);
        if dt <= 1. {
            assert!((traffic.distance - (initial - top * dt)).abs() < 1e-6);
            assert!((v - top).abs() < 1e-6);
        }
        assert_eq!(traffic.distance < 300., dt > entry, "S2349 at +{dt}");
        if NOW + dt >= arrive {
            assert_eq!((at, v), (guui.meets, 0.));
        } else {
            assert!(v > 0. && shown.open() == 0.);
        }
        opened |= shown.open() > 0.;
        let (old_at, old_v, old_a) = previous.unwrap_or((at, v, 0.));
        let accel = (v - old_v) / DT;
        assert!(accel.abs() <= brake + 1e-6 && (accel - old_a).abs() <= DT + 1e-6);
        if tick > 0 {
            assert!((old_at - at - (old_v + v) * DT / 2.).abs() <= DT.powi(3) / 12. + 1e-6);
        }
        for (j, car) in shown.cars.iter().enumerate() {
            assert_eq!(car.car, j);
            let [x, y, z] = car.position;
            let distance = |[u, w, r]: [f64; 3]| (x - u).hypot(y - w).hypot(z - r);
            let centre = at - c.half_train + (j as f64 + 0.5) * c.length_of_car;
            assert!(distance(opposite(c, None, centre, false, false)) < 0.05);
            if tick > 0 {
                let bound = old_v.max(v) * DT + 0.5 * brake * DT * DT + 0.10;
                assert!(distance(cars[j]) <= bound, "S2349 car {j} at +{dt}");
            }
            cars[j] = car.position;
        }
        previous = Some((at, v, accel));
    }
    assert!(opened && traffic.other.open() == 0.);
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
