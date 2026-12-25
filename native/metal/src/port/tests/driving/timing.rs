//! 다음 역의 시각. docs/driving-timing.md
use crate::board;
use crate::signals::trip;
use seoul_port::simulation::{Mode, Phase};

/// Nobody is late on a trip that drives itself by the timetable, and the
/// times go up from station to station.
#[test]
fn a_trip_by_the_timetable_is_in_time() {
    for key in ["K2", "K9X", "Kc"] {
        let Some(mut s) = trip(key, 1., 11., Mode::Ride) else { continue };
        s.set_signals(false);
        let (mut last, mut most, mut seen, mut passed) = (0., 0f64, 0, 0);
        while s.phase != Phase::End && s.elapsed < 2400. {
            s.step(0.1);
            let Some(t) = s.timing() else { continue };
            assert!(!t.estimated || !t.stops, "{key} {t:?}");
            if let (Some(close), Some(depart)) = (t.close, t.depart) {
                assert!((depart - close - 4.5).abs() < 1e-9);
                // The doors begin to close at the time that is told.
                if s.phase == Phase::Closing && s.stage < 0.15 {
                    println!("{key} {} closes {:+.1} s", t.station, s.day_time() - close);
                }
            }
            passed += usize::from(!t.stops);
            if s.phase == Phase::Driving && let (Some(arrive), Some(late)) = (t.arrive, t.late) {
                assert!(arrive >= last, "{key} {t:?}");
                last = arrive;
                most = most.max(late.abs());
                seen += 1;
            }
        }
        println!("{key}: up to {most:.0} s off its time, {passed} of {seen} before a station to pass");
        assert!(seen > 1000 && most < 90., "{key} {most}");
    }
}
#[test]
fn a_trip_without_a_timetable_has_usual_times() {
    let mut s = board("K5", 3, 1., None, Mode::Ride);
    let first = s.timing().unwrap();
    assert!(first.estimated && first.stops && first.arrive.is_none() && first.close.is_some());
    s.environment_start = 1_700_000_000_000.;
    let mut before = 0.;
    while s.elapsed < 900. {
        s.step(0.1);
        let t = s.timing().unwrap();
        assert!(t.estimated);
        if let Some(a) = t.arrive.filter(|_| s.phase == Phase::Driving) {
            assert!(a >= before && (a - s.day_time()).abs() < 400., "{t:?}");
            before = a;
        }
    }
    println!("{:?}", s.timing());
}
