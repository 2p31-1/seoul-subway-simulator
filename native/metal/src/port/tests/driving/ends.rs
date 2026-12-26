//! 간선열차가 노선의 끝 역까지 와서 서고 떠나는 동안 전철과 부딪치거나 길을 막지 않는지.
use crate::{board, line, runs};
use seoul_port::scene::intercity::IntercityTraffic;
use seoul_port::seoul::service::departures;
use seoul_port::simulation::{Mode, Phase};
use std::collections::BTreeSet;

/// 끝 역을 떠나거나 끝 역으로 가는 전철에 타고, 같은 길로 가는 간선열차가 `name`에 서는 것을 센다.
fn calls(key: &str, dir: f64, from: &str, name: &str, hours: &[f64], seconds: f64) -> usize {
    let index = line(key).stops.iter().position(|s| &*s.name == from).unwrap();
    let day = runs(key, 0.);
    let trips = departures(&day, key, index, dir, 0.);
    let mut stood = 0;
    for hour in hours {
        // 내려가는 열차는 노선의 끝까지 가는 것만.
        let whole = |b: &&seoul_port::seoul::service::Booking| dir < 0. || b.run.calls.last().unwrap().station as usize == line(key).stops.len() - 1;
        let b = trips.iter().filter(whole).find(|b| b.run.calls[b.at].dep / 3600. > *hour).unwrap();
        let mut s = board(key, index, dir, Some(b), Mode::Ride);
        s.set_signals(true);
        let paths = IntercityTraffic::new(&s.course).unwrap().paths().to_vec();
        let stop = s.course.stations.iter().find(|p| p.stop.name == name).unwrap().d;
        let mut here = BTreeSet::new();
        let mut still = 0.;
        while s.elapsed < seconds && s.phase != Phase::End {
            let was: Vec<Option<f64>> = (0..paths.len()).map(|i| Some(s.signals.as_ref()?.guest(i, s.service_time())?.0)).collect();
            s.step(0.25);
            let signals = s.signals.as_ref().unwrap();
            assert_eq!(signals.overlap_of(s.position), None, "{key} {dir} {} at {:.0} s", b.run.number, s.elapsed);
            for (i, was) in was.iter().enumerate() {
                let Some((at, _)) = signals.guest(i, s.service_time()) else { continue };
                if (at - stop).abs() < 3. && was.is_some_and(|was| (was - at).abs() < 0.001) {
                    here.insert(i);
                }
            }
            still = if s.speed == 0. && s.phase == Phase::Driving { still + 0.25 } else { 0. };
            assert!(still < 600., "{key} {dir} {} stands at {:.0}: {:?}", b.run.number, s.position, signals.cab);
            assert_ne!(s.phase, Phase::Missed);
        }
        println!("{key} {dir} {} {from}: {}편이 {name}에 섬, {:?} {:.0} m, {:.0}초", b.run.number, here.len(), s.phase, s.position, s.elapsed);
        stood += here.len();
    }
    stood
}
#[test]
fn intercity_trains_call_at_chuncheon_beside_the_locals() {
    assert!(calls("Kf", -1., "춘천", "춘천", &[8., 9.6, 14.5], 1800.) > 0);
    assert!(calls("Kf", 1., "가평", "춘천", &[7.5, 9., 11.], 3000.) > 0);
}
#[test]
fn intercity_trains_call_at_pangyo_and_bubal_between_the_locals() {
    // 판교를 8시 22분과 12시 31분에 떠나는 열차의 바로 앞.
    assert!(calls("Kh", 1., "판교", "판교", &[8.1, 12.2], 1200.) > 0);
    assert!(calls("Kh", 1., "판교", "부발", &[8.1, 12.2], 3600.) > 0);
    assert!(calls("Kh", -1., "여주", "부발", &[6.8, 11.2], 2400.) > 0);
}
#[test]
fn intercity_trains_call_at_jipyeong_beside_the_locals() {
    assert!(calls("Kc", 1., "양평", "지평", &[19.5], 2400.) > 0);
    assert!(calls("Kc", -1., "지평", "지평", &[7.2, 17.5], 2400.) > 0);
}
