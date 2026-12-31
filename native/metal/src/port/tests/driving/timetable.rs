use crate::{DB, all_runs, board as trip, runs, stop};
use seoul_port::course::Course;
use seoul_port::seoul::network::departure;
use seoul_port::seoul::service::{
    Booking, Call, Run, available, corridor, counterpart, departures, opposing_calls, runs_file,
};
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::collections::BTreeSet;
use std::sync::Arc;

#[test]
fn every_run_calls_in_order_at_known_stations_across_midnight() {
    let keys: BTreeSet<String> = crate::NETWORK.iter().filter(|l| available(&l.code)).map(|l| l.code[..2].into()).collect();
    assert!(keys.contains("Kg"));
    let expected: BTreeSet<String> = keys.iter().flat_map(|k| [0., 1.].map(|day| runs_file(k, day))).collect();
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/service");
    let names = std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap());
    assert_eq!(names.filter(|n| n.ends_with(".bin")).map(|n| format!("service/{n}")).collect::<BTreeSet<_>>(), expected);
    let mut midnight = 0;
    for run in keys.iter().flat_map(|k| [0., 1.].map(|day| all_runs(k, day))).flatten() {
        let Run { number, key, dir, calls, .. } = &run;
        let stops = &DB.route(key).stops;
        assert!(calls.len() >= 2 && calls[0].dep > 0. && calls.last().unwrap().arr > 0., "{number}");
        let mut previous = 0.;
        for (j, c) in calls.iter().enumerate() {
            assert!((c.station as usize) < stops.len(), "{number}");
            let step = if j > 0 { dir * (c.station - calls[j - 1].station) } else { 1. };
            assert!(step > 0. || key == "K2" && step == -42., "{number}");
            let arr = if c.arr != 0. { c.arr } else { c.dep };
            let dep = if c.dep != 0. { c.dep } else { c.arr };
            assert!(previous <= arr && arr <= dep, "{number}");
            previous = dep;
            // Another train passes while this one waits.
            if let Some(pass) = c.pass_at.filter(|t| *t != 0.) {
                let leave = c.leave.unwrap();
                assert!(c.arr < pass && pass <= leave && leave < c.dep && c.other.is_some(), "{number}");
            }
        }
        midnight += u32::from(previous >= 86400.);
    }
    assert!(midnight > 0);
}

fn board(key: &str, origin: &str, dir: f64, day: f64, choose: impl Fn(&Booking) -> bool) -> Simulation {
    let bookings = departures(&runs(key, day), key, stop(key, origin), dir, day);
    let ticket = bookings.iter().find(|b| choose(b)).unwrap_or_else(|| panic!("{key} {origin}"));
    let s = trip(key, stop(key, origin), dir, Some(ticket), Mode::Ride);
    // Lines shared with other trains are built flatter.
    let steepest = if key == "Kb" { 0.055 } else if matches!(key.as_bytes()[1], b'1' | b'4' | b'c'..=b'i' | b'o') { 0.03 } else { 0.035 };
    let samples = (0..).map(|i| f64::from(i) * 2.).take_while(|d| *d < s.course.length);
    for d in samples {
        assert!(s.course.grade(d).abs() <= steepest, "{key} {origin} {d}");
    }
    s
}
/// Seconds late at the terminus.
fn finish(s: &mut Simulation) -> f64 {
    while s.phase != Phase::End && s.elapsed < 20000. {
        s.step(1.);
    }
    assert_eq!(s.phase, Phase::End);
    assert_eq!(s.calls.len() - 1, s.results.len());
    assert!(s.results.iter().all(|r| !r.corrected));
    s.service_time() - s.plan.service.as_ref().unwrap().times[&s.course.stations[s.last].i].arr - 2.75
}
fn calls_at(s: &Simulation, name: &str) -> bool {
    s.calls.iter().any(|c| s.course.stations[*c].stop.name == name)
}

#[test]
fn a_gyeongin_rapid_keeps_to_the_fast_tracks_at_the_weekend() {
    let mut s =
        board("K1", "용산", 1., 1., |b| b.run.type_ == "급행" && b.run.calls.last().unwrap().station == 63.);
    assert_eq!(s.destination(), "동인천");
    assert!(!calls_at(&s, "구일"));
    let yeokgok = s.course.stations.iter().find(|p| p.stop.name == "역곡").unwrap();
    assert!(calls_at(&s, "역곡"));
    assert_eq!(yeokgok.siding.as_deref(), Some("inner"));
    assert!(!s.plan.service.as_ref().unwrap().opposing.is_empty());
    finish(&mut s);
}

#[test]
fn a_local_waits_in_the_refuge_of_gayang_until_the_express_has_passed() {
    let mut s = board("K9", "가양", 1., 0., |b| b.run.calls[b.at].pass_at.is_some_and(|t| t != 0.));
    let call = s.plan.service.as_ref().unwrap().times[&s.current_platform().i].clone();
    let (pass, leave) = (call.pass_at.unwrap(), call.leave.unwrap());
    assert_eq!(s.current_platform().siding.as_deref(), Some("outer"));
    let wait = pass - s.service_time();
    s.step(wait);
    assert_eq!(s.phase, Phase::Open);
    assert!(call.dep > leave && leave > pass);
    let wait = call.dep - s.service_time() + 1.;
    s.step(wait);
    assert_eq!(s.phase, Phase::Driving);
    finish(&mut s);
}

#[test]
fn express_trains_of_lines_9_and_4_skip_the_recorded_stations() {
    for (key, origin, dir, skip) in [("K9", "김포공항", 1., "사평"), ("K4", "오이도", -1., "대야미")] {
        let mut s = board(key, origin, dir, 0., |b| b.run.type_ == "급행");
        assert!(!calls_at(&s, skip));
        finish(&mut s);
    }
}

#[test]
fn circular_trains_begin_anywhere_and_line_6_ends_after_its_loop() {
    for dir in [1., -1.] {
        let mut s = board("K2", "강남", dir, 0., |_| true);
        assert_eq!(s.current_platform().stop.name, "강남");
        assert!(s.goes_round(), "{dir}");
        let calls = s.calls.len();
        let mut position = s.position;
        while s.position > position - 1000. && s.elapsed < 20000. {
            position = s.position;
            s.step(1.);
        }
        assert_eq!((s.current_platform().stop.name.as_str(), s.results.len()), ("강남", calls - 1), "{dir}");
    }
    let s = board("K6", "신내", -1., 0., |_| true);
    assert_eq!(s.destination(), "응암");
    // The train goes round the loop as its next run and is back at Eungam.
    let names: Vec<_> = s.calls.iter().map(|c| s.course.stations[*c].stop.name.as_str()).collect();
    assert_eq!(names[names.len() - 8..], ["새절", "응암", "역촌", "불광", "독바위", "연신내", "구산", "응암"]);
}

#[test]
fn the_airport_express_has_its_own_train_and_calls() {
    let mut s = board("Ke", "인천공항2터미널", -1., 0., |b| b.run.number == "A1002");
    assert_eq!(s.plan.line.train.code, "KeX");
    assert_eq!(s.calls.len(), 3);
    assert!(finish(&mut s).abs() < 5.);
}

#[test]
fn a_free_run_meets_the_opposing_trains_of_the_timetable() {
    for (key, origin, dir) in [
        ("K2", "강남", 1.),
        ("K2", "강남", -1.),
        ("K6", "신내", -1.),
        ("K9", "김포공항", 1.),
        ("K7", "자양", 1.),
        ("K5", "여의도", 1.),
        ("K4", "이촌", -1.),
    ] {
        // An express has its own road and stop positions. Compare a local.
        let local = |b: &Booking| !b.run.type_.contains("급행") && !b.run.type_.contains("직통");
        let booked = board(key, origin, dir, 0., local);
        let (plan, tracks) = departure(&DB, key, stop(key, origin), dir, None, None);
        let course = Course::new(&plan.line, dir, &tracks);
        let index = if key == "K2" { stop("K2", &plan.line.stops[plan.start].name) } else { plan.start };
        let mine = |r: &Run| r.key == corridor(key) || key == "K5" && r.key.starts_with("K5");
        let runs: Vec<_> = all_runs(key, 0.).into_iter().filter(mine).map(Arc::new).collect();
        let free = opposing_calls(&runs, key, dir, index, &course.track);
        let opposing = &booked.plan.service.as_ref().unwrap().opposing;
        assert!(opposing.len() > 5, "{key} {}", opposing.len());
        for calls in opposing {
            // A booking knows trains of the other branch of Line 5 only from
            // Gangdong on.
            let same = |c: &Vec<Call>| c == calls || key == "K5" && c.ends_with(calls);
            assert!(free.iter().any(same), "{key} {origin} {dir}: {:?}", &calls[..2]);
        }
    }
}

#[test]
fn an_opposing_train_moves_with_the_clock_and_waits_at_its_stops() {
    let calls = [Call::new(1000., 0., 10.), Call::new(500., 60., 80.), Call::new(0., 130., 0.)];
    // A 500 m stop-to-stop leg in 50 s is just short of the drawing's
    // 50.193 s under the power and jerk bounds. Its 25th second is still
    // under traction. The remaining dwell absorbs the extra 0.193 s.
    let at = |time| counterpart(&calls, time, true).unwrap();
    assert_eq!((at(10.).at, at(10.).v), (1000., 0.));
    assert!((at(35.).at - 774.930).abs() < 0.001);
    assert!((at(35.).v - 16.235).abs() < 0.001);
    assert!(at(60.).v > 0. && at(60.).at > 500.);
    assert!((at(61.).since - 0.807).abs() < 0.001);
    assert_eq!((at(61.).at, at(61.).v), (500., 0.));
    assert_eq!((at(79.).dwell, at(79.).v), (1., 0.));
    assert_eq!((at(80.).dwell, at(80.).v), (0., 0.));
    assert!((at(80.125).v - 0.00703125).abs() < 1e-8);
    assert_eq!(counterpart(&calls, 61., true).unwrap().dwell, 19.);
    assert_eq!(counterpart(&calls, 131., true), None);
}

#[test]
fn mountain_tunnels_of_the_intercity_lines_keep_the_line_speed() {
    for (key, origin, dir, number) in [("Kf", "춘천", -1., "K8402"), ("Kh", "판교", 1., "K7511")] {
        let mut s = board(key, origin, dir, 0., |b| b.run.number == number);
        let c = &s.course;
        let inside: Vec<f64> =
            (0..).map(|i| f64::from(i) * 20.).take_while(|d| *d < c.length).filter(|d| c.tunnel(*d)).collect();
        assert!(inside.iter().all(|d| c.limit(*d) == 110.));
        assert!(inside.len() > 50 && inside.iter().any(|d| c.suggested(*d) < 100.));
        assert!(finish(&mut s).abs() < 20.);
    }
}
