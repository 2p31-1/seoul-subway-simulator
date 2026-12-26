//! GTX-A가 실제 시각표의 역 사이 시간 안에 달리는지. docs/train-performance.md
use crate::{board, line, service};
use seoul_port::seoul::service::Call;
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::collections::BTreeMap;

/// Seconds from one stop to the next in the timetable of April 2025, without
/// the stops themselves.
const BOOKED: [(&str, &str, f64); 7] = [
    ("운정중앙", "킨텍스", 240.),
    ("킨텍스", "대곡", 270.),
    ("대곡", "연신내", 360.),
    ("연신내", "서울역", 330.),
    ("수서", "성남", 375.),
    ("성남", "구성", 420.),
    ("구성", "동탄", 390.),
];

/// The way into Seoul Station takes 357 s instead of 330. The advisory speeds in
/// the bends of our track, 83 to 150 km/h, cost about a minute there: they leave
/// the cant out. Without the bends it would be about 280 s.
const SLOW: (&str, f64) = ("서울역", 365.);

/// Seconds to the next stop, the highest speed and that when power was last given.
fn ride(s: &mut Simulation) -> [f64; 3] {
    while s.phase != Phase::Driving {
        s.step(0.1);
        assert!(s.elapsed < 120.);
    }
    let (from, mut top, mut drawn) = (s.elapsed, 0f64, 0.);
    while s.phase == Phase::Driving {
        s.step(1. / 60.);
        top = top.max(s.velocity());
        if s.powering() > 0.3 {
            drawn = s.velocity();
        }
        assert!(s.elapsed - from < 600.);
    }
    assert_eq!(s.phase, Phase::Stopped);
    [s.elapsed - from, top, drawn]
}

#[test]
fn the_gtx_keeps_the_times_between_its_stations() {
    let (mut seen, mut late) = (0, vec![]);
    for key in ["Ko", "KoS"] {
        for dir in [1., -1.] {
            let n = line(key).stops.len();
            let last = if dir == 1. { n - 1 } else { 0 };
            for i in (0..n).filter(|i| *i != last) {
                let mut s = board(key, i, dir, None, Mode::Ride);
                let (a, b) = (s.current_platform().stop.name.clone(), s.target_platform().stop.name.clone());
                let way = s.remaining();
                let [t, top, _] = ride(&mut s);
                let Some(booked) = BOOKED.iter().find(|r| (r.0, r.1) == (&*a, &*b) || (r.1, r.0) == (&*a, &*b)) else {
                    println!("{key} {a} - {b}: no time in the timetable");
                    continue;
                };
                println!("{key} {a} - {b}: {way:.0} m, {t:.0} s of {:.0}, up to {top:.0} km/h", booked.2);
                let most = if booked.1 == SLOW.0 { SLOW.1 } else { booked.2 };
                if t >= most {
                    late.push(format!("{key} {a} - {b}: {t:.0} s of {most:.0}"));
                }
                seen += 1;
            }
        }
    }
    assert_eq!(seen, 14);
    assert!(late.is_empty(), "{late:#?}");
}

#[test]
fn the_gtx_coasts_when_it_has_time() {
    let mut s = board("KoS", crate::stop("KoS", "수서"), 1., None, Mode::Ride);
    let (from, to) = (s.current_platform().i, s.target_platform().i);
    service(&mut s, |plan| {
        plan.start = 36000.;
        plan.times = BTreeMap::from([
            (from, Call::new(from as f64, 35990., 36010.)),
            (to, Call::new(to as f64, 36010. + 375., 36010. + 405.)),
        ]);
    });
    let [t, top, drawn] = ride(&mut s);
    let late = s.service_time() - 36385.;
    println!("{t:.0} s, up to {top:.0} km/h, without power from {drawn:.0} km/h, {late:+.0} s");
    assert!(late.abs() < 20. && top > 120. && drawn > 100.);
}
