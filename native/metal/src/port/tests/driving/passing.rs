//! 급행이 대피역에서 완행을 앞지르는 자리. docs/driving-signals.md
use crate::{board, line, runs};
use seoul_port::seoul::service::departures;
use seoul_port::simulation::{Mode, Phase};

/// Ride from a station and tell how many trains were passed at a stand on the
/// side road. Nobody is ever in the place of another.
fn ride(key: &str, from: &str, dir: f64, kind: &str, hours: std::ops::Range<f64>, most: usize, seconds: f64) -> usize {
    let index = line(key).stops.iter().position(|s| &*s.name == from).unwrap();
    let runs = runs(key, 0.);
    let trips = departures(&runs, key, index, dir, 0.);
    let fits = |b: &&seoul_port::seoul::service::Booking| b.run.type_ == kind && hours.contains(&(b.run.calls[b.at].dep / 3600.)) && b.run.calls.len() - b.at > 4;
    let (mut passed, mut rode) = (0, 0);
    for b in trips.iter().filter(fits).take(most) {
        rode += 1;
        let mut s = board(key, index, dir, Some(b), Mode::Ride);
        s.set_signals(true);
        let mut beside = vec![];
        let mut still = 0.;
        while s.elapsed < seconds && s.phase != Phase::End {
            s.step(0.1);
            let signals = s.signals.as_ref().unwrap();
            assert_eq!(signals.overlap_of(s.position), None, "{key} {} at {:.0} s, {:.0} m", b.run.number, s.elapsed, s.position);
            for t in signals.trains(s.service_time()).filter(|t| t.aside && (t.at - s.position).abs() < 60.) {
                if !beside.contains(&t.id) {
                    beside.push(t.id);
                    println!("{key} {}: beside a train that waits at {:.0} m, {:.0} km/h", b.run.number, t.at, s.velocity());
                }
            }
            still = if s.speed == 0. && s.phase == Phase::Driving { still + 0.1 } else { 0. };
            assert!(still < 600., "{key} {} stands at {:.0}: {:?}", b.run.number, s.position, signals.cab);
            assert_ne!(s.phase, Phase::Missed);
        }
        passed += beside.len();
    }
    println!("{key} {from} {dir} {kind}: {rode} trips, {passed} trains passed");
    assert!(rode > 0, "{key} {from}");
    passed
}
/// South of Guro the rapids run on the road of the locals.
#[test]
fn rapids_pass_locals_only_where_they_wait() {
    let down = ride("K1S", "안양", 1., "급행", 6. ..22., 8, 4200.);
    let up = ride("K1S", "천안", -1., "급행", 6. ..22., 8, 4200.);
    assert!(down + up > 0);
}
#[test]
fn a_rapid_boarded_beside_a_waiting_local_has_its_own_road() {
    let mut passed = 0;
    for dir in [1., -1.] {
        passed += ride("K9X", "가양", dir, "급행", 6. ..22., 12, 200.);
    }
    assert!(passed > 0);
}
