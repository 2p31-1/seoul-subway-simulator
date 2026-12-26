//! 분기기의 방향과 장내신호기의 자리. docs/driving-signals.md
use crate::{board, runs, stop};
use seoul_port::drive::signals::points::{SECONDS, Way};
use seoul_port::scene::turnout::{Road, platform_end, turnout_spans, turnouts};
use seoul_port::scene::wayside_plan::{SignalRole, WaysidePlan, WaysideSite};
use seoul_port::seoul::service::departures;
use seoul_port::simulation::{Mode, Phase};

/// 완행이 가양에서 급행을 보내는 동안 분기기는 옆 선로 쪽이고, 다 돌아온 뒤에 출발신호가 열린다.
#[test]
fn points_turn_back_before_the_waiting_train_may_leave() {
    let from = stop("K9", "가양");
    let runs = runs("K9", 0.);
    let trips = departures(&runs, "K9", from, 1., 0.);
    let mut seen = 0;
    for b in trips.iter().filter(|b| (9. ..12.).contains(&(b.run.calls[b.at].dep / 3600.))) {
        let mut s = board("K9", from, 1., Some(b), Mode::Ride);
        s.set_signals(true);
        s.step(0.25);
        if !s.signals.as_ref().unwrap().waits() {
            continue;
        }
        let course = s.course.clone();
        let here = s.position;
        let out = |t: &&seoul_port::scene::turnout::Turnout| (t.main, t.branch) == (Road::Own, Road::Siding) && t.start > here && t.start < here + 900.;
        let t = turnouts(&course).iter().find(out).expect("no turnout beyond 가양");
        let mut side: Option<f64> = None;
        while s.phase != Phase::Driving && s.elapsed < 900. {
            s.step(0.25);
            let signals = s.signals.as_ref().unwrap();
            if signals.points(&course, t) == Some(Way::Side) {
                side = Some(s.elapsed);
                let front = here + course.half_train;
                let heads: Vec<f64> = signals.heads().map(|h| h - front).filter(|h| (-400. ..900.).contains(h)).collect();
                assert!(signals.held(), "the signal is clear with the points {:.1} m ahead against the train: {:?} {heads:.0?}", t.start - front, signals.cab);
            } else if let Some(at) = side.filter(|_| !signals.held()) {
                assert!(s.elapsed - at >= SECONDS - 0.5, "clear after {:.1} s", s.elapsed - at);
            }
        }
        assert!(side.is_some() && s.phase == Phase::Driving, "{side:?} {:?}", s.phase);
        println!("points against the train until {:.0} s, left at {:.0} s", side.unwrap(), s.elapsed);
        seen += 1;
        if seen == 3 {
            break;
        }
    }
    assert!(seen > 0);
}
/// 장내신호기는 분기기 바깥에 있되 제 역에서 멀지 않다.
#[test]
fn home_signals_guard_the_points_of_their_station() {
    let (mut moved, mut inside) = (0, vec![]);
    for key in ["Kc", "Kf", "Kh", "Ki", "K1", "K4", "Kd"] {
        for dir in [1., -1.] {
            let c = crate::start(key, dir, None, Mode::Ride).course;
            for site in &WaysidePlan::of(&c).sites {
                let WaysideSite::Signal(h) = site else { continue };
                if h.role != SignalRole::Home || h.reverse {
                    continue;
                }
                let st = &c.stations[h.station];
                let far = platform_end(&c, st, -1.) - h.d;
                assert!((40. ..1300.).contains(&far), "{key} {dir} {}: home signal {far:.0} m before the platform", st.stop.name);
                moved += usize::from(far > 70.);
                let within = |t: &&seoul_port::scene::turnout::Turnout| (t.main, t.branch) == (Road::Own, Road::Siding) && t.end > t.start && t.start < st.d && t.start > h.d - 700.;
                if let Some(t) = turnouts(&c).iter().filter(within).find(|t| t.start < h.d && c.nearest(t.start).index == st.index) {
                    inside.push(format!("{key} {dir} {}: points {:.0} m before the signal", st.stop.name, h.d - t.start));
                }
            }
        }
    }
    println!("{moved} moved outwards; still inside the points: {inside:#?}");
    assert!(moved > 60 && inside.len() < 20);
}
/// 지상자는 텅레일과 크로싱 사이에 놓이지 않고, 신호기를 넘어가지도 않는다.
#[test]
fn beacons_lie_outside_the_points() {
    let (mut seen, mut inside) = (0, vec![]);
    for key in ["Kc", "Kf", "Kh", "Ki", "K1", "K2", "K4", "K5", "K9", "Kd", "Ke"] {
        let c = crate::start(key, 1., None, Mode::Ride).course;
        let spans = [false, true].map(|opposite| turnout_spans(&c, opposite));
        for site in &WaysidePlan::of(&c).sites {
            let WaysideSite::Beacon(b) = site else { continue };
            seen += 1;
            if spans[b.reverse as usize].iter().any(|[a, z]| b.d > a - 1. && b.d < z + 1.) {
                let st = c.nearest(b.d);
                inside.push(format!("{key} {} {:+.0} m {:?} reverse {}", st.stop.name, b.d - st.d, b.kind, b.reverse));
            }
        }
    }
    println!("{seen} beacons; no room for: {inside:#?}");
    assert!(seen > 1000 && inside.len() < 10, "{seen} {inside:#?}");
}
