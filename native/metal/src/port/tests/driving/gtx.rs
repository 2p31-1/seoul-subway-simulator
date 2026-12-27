//! GTX-A의 시각표와, 수서~동탄에서 만나는 GTX와 고속열차.
use crate::{board, line, runs};
use seoul_port::scene::intercity::{IntercityTraffic, Roads, TrainId};
use seoul_port::scene::traffic::Traffic;
use seoul_port::scene::way::gap_at;
use seoul_port::seoul::service::{counterpart, departures};
use seoul_port::simulation::{Mode, Phase};
use std::collections::BTreeSet;

#[test]
fn the_gtx_runs_as_often_as_published() {
    for day in [0., 1.] {
        for (key, trains) in [("KoS", 60), ("Ko", 141)] {
            let last = line(key).stops.len() - 1;
            for (index, dir) in [(0, 1.), (last, -1.)] {
                assert_eq!(departures(&runs(key, day), key, index, dir, day).len(), trains, "{key} {dir} {day}");
            }
        }
    }
}

#[test]
fn the_light_railways_run_as_often_as_published() {
    // 신림선은 이 밖에 보라매병원에서 관악산으로 나오는 열차가 평일 10편, 휴일 6편 있다.
    for (key, trains) in [("Kn", [[182, 192], [150, 156]]), ("Kl", [[258, 258], [212, 212]])] {
        let last = line(key).stops.len() - 1;
        for day in 0..2 {
            for (index, dir, n) in [(0, 1., trains[day][0]), (last, -1., trains[day][1])] {
                assert_eq!(departures(&runs(key, day as f64), key, index, dir, day as f64).len(), n, "{key} {dir} {day}");
            }
        }
    }
}

/// 수서와 동탄 사이를 한 번 가는 동안 만나는 열차. 시각표에서 센 것과 화면에 나온 것이 같아야 한다.
#[test]
fn a_trip_to_dongtan_meets_the_trains_of_the_timetable() {
    for (dir, hour) in [(1., 10.), (-1., 17.)] {
        let index = if dir > 0. { 0 } else { line("KoS").stops.len() - 1 };
        let day = runs("KoS", 0.);
        let trips = departures(&day, "KoS", index, dir, 0.);
        let b = trips.iter().find(|b| b.run.calls[b.at].dep / 3600. > hour).unwrap();
        let mut s = board("KoS", index, dir, Some(b), Mode::Ride);
        s.set_signals(true);
        let c = s.course.clone();
        let service = c.track.service.clone().unwrap();
        let mut traffic = Traffic::new(&c, s.position, 0., None);
        let mut express = IntercityTraffic::new(&c).unwrap();
        let (mut due, mut seen) = (BTreeSet::new(), BTreeSet::new());
        let (mut fast, mut shown, mut same) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        let mut hidden = 0;
        let roads = Roads::new(&c);
        while s.elapsed < 2400. && s.phase != Phase::End {
            s.step(0.25);
            let time = s.service_time();
            traffic.update(&c, s.plan.service.as_deref(), s.position, s.elapsed, None, s.signals.as_ref());
            // 화면에 나올 만큼 가까운 GTX.
            let near = service
                .opposing
                .iter()
                .enumerate()
                .filter_map(|(i, calls)| Some((i, counterpart(calls, time, true)?.at)));
            // 성남과 구성의 앞뒤에서는 GTX의 선로마다 둥근 굴이 따로 있어, 옆 굴의 열차가 보이지 않는다.
            let walled = |at: f64| roads.walled_off(&c, at, gap_at(&c, at));
            for (i, at) in near.filter(|(_, at)| (at - s.position).abs() < 300. && !walled(*at)) {
                due.insert(i);
                if !traffic.other.cars.is_empty() && (traffic.distance - (at - s.position).abs()).abs() < 0.01 {
                    seen.insert(i);
                }
            }
            let cars: Vec<[f64; 2]> = traffic.other.cars.iter().map(|p| [p.position[0], p.position[2]]).collect();
            let state = s.state();
            express.update(&state, &cars, s.signals.as_ref());
            let clock = seoul_port::scene::intercity::intercity_clock(&state);
            for (i, path) in express.paths().iter().enumerate() {
                let drawn = express.trains().iter().any(|t| t.id == TrainId::Road(i) && !t.cars.is_empty());
                if path.forward > 0. {
                    if s.signals.as_ref().unwrap().guest(i, time).is_some() {
                        same.insert(i);
                    }
                    continue;
                }
                let at = seoul_port::scene::intercity::position_on_day(&path.calls, -1., path.days, clock);
                // 수서에서 4.45 km까지는 고속열차의 굴이 따로 있다.
                let margins = if dir > 0. { [4800., 1000.] } else { [1000., 4800.] };
                let (from, to) = (c.stations[0].d + margins[0], c.stations.last().unwrap().d - margins[1]);
                if at.is_some_and(|at| (at - s.position).abs() < 100. && at > from && at < to && !walled(at)) {
                    fast.insert(i);
                    hidden += usize::from(!drawn);
                    if drawn {
                        shown.insert(i);
                    }
                }
            }
            if let Some(signals) = &s.signals {
                assert_eq!(signals.overlap_of(s.position), None, "{dir} at {:.0}", s.position);
            }
        }
        println!(
            "KoS {dir} {}: 맞은편 GTX {}편, 맞은편 고속열차 {}편(가려진 토막 {hidden}), 같은 방향 고속열차 {}편, {:.0}초",
            b.run.number,
            seen.len(),
            shown.len(),
            same.len(),
            s.elapsed
        );
        assert_eq!(s.phase, Phase::End);
        assert_eq!(due, seen);
        assert!((1..=4).contains(&seen.len()), "{}", seen.len());
        assert!(!fast.is_empty() && fast == shown);
        assert!(!same.is_empty());
    }
}
