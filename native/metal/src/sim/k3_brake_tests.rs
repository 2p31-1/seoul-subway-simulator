use super::{Drive, Route};

const STEP: f64 = 1. / 120.;

fn k3() -> Route {
    Route::catalog()
        .into_iter()
        .find(|r| r.code == "K3" && r.dir == 1)
        .unwrap()
}

fn oksu(route: &Route) -> Drive {
    let stop = route.stops.iter().find(|s| s.name == "옥수").unwrap();
    let mut drive = Drive::new(stop);
    drive.buzzer = 0.;
    drive.speed = 60. / 3.6;
    drive
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected} ± {tolerance}, got {actual}"
    );
}

#[test]
fn service_apply_hold_and_release() {
    let route = k3();
    let mut drive = oksu(&route);
    drive.power(-8);
    drive.advance(&route, 0.1);
    let applying = drive.instruments;
    assert!(applying.cylinder_kpa > 0. && applying.cylinder_kpa < 179.);
    assert!(applying.regen > 0. && applying.regen < 0.5);

    drive.advance(&route, 5.);
    let held = drive.instruments;
    close(held.cylinder_kpa, 180., 1.);
    close(held.regen, 0.5, 0.001);
    close(held.effort(), 1., 0.005);
    drive.advance(&route, 1.);
    close(drive.instruments.cylinder_kpa, held.cylinder_kpa, 1.);
    close(drive.instruments.regen, held.regen, 0.001);

    drive.power(0);
    drive.advance(&route, 0.1);
    let releasing = drive.instruments;
    assert!(releasing.cylinder_kpa > 0. && releasing.cylinder_kpa < held.cylinder_kpa);
    assert!(releasing.regen < held.regen);
    drive.advance(&route, 5.);
    close(drive.instruments.cylinder_kpa, 0., 1.);
    close(drive.instruments.regen, 0., 0.001);
    close(drive.instruments.effort(), 0., 0.005);
}

#[test]
fn abrupt_changes_at_oksu_60_kmh() {
    let route = k3();
    let mut drive = oksu(&route);
    for notch in [-8, -2, 0, -9] {
        let before = drive.instruments;
        drive.power(notch);
        for tick in 1..=120 {
            drive.advance(&route, STEP);
            let state = drive.instruments;
            if [1, 12, 30, 60, 120].contains(&tick) {
                println!(
                    "K3 옥수 notch={notch} t={:.4}s speed={:.4}km/h a={:.4} effort={:.4} {state:?}",
                    tick as f64 * STEP,
                    drive.speed * 3.6,
                    drive.acceleration,
                    state.effort(),
                );
            }
            assert!((810.0..=900.0).contains(&state.reservoir_kpa));
            if tick == 1 {
                // Even an abrupt command must not teleport the pressure needle.
                close(state.cylinder_kpa, before.cylinder_kpa, 35.);
            }
        }
        let after = drive.instruments;
        match notch {
            -8 => assert!(after.effort() > 0.8),
            -2 => assert!(after.effort() < before.effort() && after.effort() >= 0.24),
            0 => assert!(after.effort() < 0.05),
            -9 => assert!(after.cylinder_kpa > 360.),
            _ => unreachable!(),
        }
    }
}

#[test]
fn emergency_cuts_regen_and_brakes_harder_than_full_service() {
    let route = k3();
    let mut service = oksu(&route);
    let mut emergency = oksu(&route);
    for drive in [&mut service, &mut emergency] {
        drive.power(-8);
        drive.advance(&route, 2.);
        assert!(drive.instruments.regen > 0.);
    }
    emergency.power(-9);
    emergency.advance(&route, STEP);
    assert_eq!(emergency.instruments.regen, 0.);
    emergency.advance(&route, 1. - STEP);
    service.advance(&route, 1.);
    assert!(emergency.speed < service.speed);
    assert!(emergency.acceleration < service.acceleration);
    emergency.advance(&route, 4.);
    close(emergency.instruments.cylinder_kpa, 440., 1.);
}

#[test]
fn stopped_train_builds_and_releases_air_without_moving() {
    let route = k3();
    let mut drive = oksu(&route);
    drive.speed = 0.;
    let marker = drive.position;
    for (notch, pressure) in [(-8, 360.), (0, 0.)] {
        drive.power(notch);
        drive.advance(&route, 5.);
        close(drive.instruments.cylinder_kpa, pressure, 1.);
        assert_eq!(drive.instruments.regen, 0.);
        assert_eq!((drive.position, drive.speed), (marker, 0.));
    }
}

#[test]
fn brake_transients_agree_at_30_and_144_fps() {
    let route = k3();
    let mut slow = oksu(&route);
    let mut fast = oksu(&route);
    // Compare during each transition, not just after the needles settle.
    for notch in [-8, -2, 0, -9] {
        for (drive, fps) in [(&mut slow, 30), (&mut fast, 144)] {
            drive.power(notch);
            for _ in 0..fps / 2 {
                drive.advance(&route, 1. / fps as f64);
            }
        }
        let (a, b) = (slow.instruments, fast.instruments);
        close(a.cylinder_kpa, b.cylinder_kpa, 1.);
        close(a.reservoir_kpa, b.reservoir_kpa, 1.);
        close(a.regen, b.regen, 0.002);
        close(slow.speed, fast.speed, 0.005);
        close(slow.position, fast.position, 0.01);
    }
}
