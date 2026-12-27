//! 비와 눈이 올 때의 바퀴와 선로. docs/driving-weather.md
use crate::{DB, NETWORK, board, line, lock, locked};
use seoul_port::drive::fall::Fall;
use seoul_port::seoul::environment::Weather;
use seoul_port::simulation::{Mode, Phase, Simulation};

const STEP: f64 = 1. / 60.;

fn falls(weather: Weather, amount: f64) -> Fall {
    Fall { weather, amount }
}
fn motion(s: &Simulation) -> [u64; 4] {
    [s.position, s.speed, s.accel, s.elapsed].map(f64::to_bits)
}
/// On line 2 past 한양대, where the line runs on a viaduct, at a speed in km/h.
fn outside(fall: Fall, kmh: f64) -> Simulation {
    let mut s = locked("K2", 1., Some("한양대"));
    s.set_notch(1);
    s.step(STEP);
    s.position += 330.;
    s.speed = kmh / 3.6;
    s.driver_assist = false;
    s.set_fall(fall);
    s
}
/// Metres to a stop with this notch.
fn stop(fall: Fall, kmh: f64, notch: i32) -> f64 {
    let mut s = outside(fall, kmh);
    let from = s.position;
    s.set_notch(notch);
    while s.speed > 0.01 && s.elapsed < 600. {
        s.step(STEP);
    }
    s.position - from
}

/// The same trips, with hands on the levers and without, to the last bit.
#[test]
fn dry_weather_changes_no_bit_of_the_movement() {
    for key in ["K1", "K2", "K5M", "K9X", "Kg", "Kd"] {
        for mode in [Mode::Ride, Mode::Drive] {
            let run = |fall: Option<Fall>| {
                let mut s = board(key, 1, 1., None, mode);
                if let Some(fall) = fall {
                    s.set_fall(fall);
                }
                if mode == Mode::Drive {
                    lock(&mut s);
                }
                let mut all = vec![];
                for i in 0..60 * 150 {
                    if mode == Mode::Drive && i % 300 == 0 {
                        s.set_notch([5, 3, 0, -2, 4, -7, 5, -9, 2, -1][i / 300 % 10]);
                    }
                    s.step(STEP);
                    all.push(motion(&s));
                }
                all
            };
            let plain = run(None);
            for (weather, amount) in [(Weather::Clear, 100.), (Weather::Cloudy, 60.), (Weather::Fog, 100.), (Weather::Rain, 0.), (Weather::Snow, 0.)] {
                assert!(plain == run(Some(falls(weather, amount))), "{key} {mode:?} {weather:?}");
            }
        }
    }
}

/// Print a sum of every trip in dry weather, to compare two versions.
#[test]
#[ignore = "prints"]
fn dry_sum() {
    let mut sum = 0xcbf2_9ce4_8422_2325u64;
    for l in NETWORK.iter().filter(|l| l.code.starts_with('K')) {
        for dir in [1., -1.] {
            for mode in [Mode::Ride, Mode::Drive] {
                let first = if dir == 1. { 0 } else { l.stops.len() - 1 };
                let mut s = board(&l.code, first, dir, None, mode);
                if mode == Mode::Drive {
                    lock(&mut s);
                }
                for i in 0..60 * 400 {
                    if mode == Mode::Drive && i % 420 == 0 {
                        s.set_notch([5, 3, 0, -2, 4, -4, 5, 1, 2, -1][i / 420 % 10]);
                    }
                    s.step(STEP);
                    for b in motion(&s) {
                        sum = (sum ^ b).wrapping_mul(0x100_0000_01b3);
                    }
                }
            }
        }
    }
    println!("dry sum {sum:016x}");
}

#[test]
fn the_harder_it_falls_the_longer_the_train_takes_to_stop() {
    let dry = stop(falls(Weather::Clear, 0.), 70., -7);
    let first = stop(falls(Weather::Rain, 40.), 70., -7);
    // Half an hour later the rail is clean.
    let washed = |amount: f64| {
        let mut s = outside(falls(Weather::Clear, 0.), 70.);
        (s.elapsed, s.adhesion) = (0., None);
        s.set_fall(falls(Weather::Rain, amount));
        let from = s.position;
        s.set_notch(-7);
        while s.speed > 0.01 && s.elapsed < 600. {
            s.step(STEP);
        }
        s.position - from
    };
    let rain = washed(40.);
    println!("rain: first {first:.0}, later {rain:.0}, at 100 {:.0}", washed(100.));
    assert!(first > rain && washed(100.) > rain);
    let snow: Vec<f64> = [25., 50., 100.].iter().map(|&a| stop(falls(Weather::Snow, a), 70., -7)).collect();
    println!("70 km/h B7: dry {dry:.0} rain {rain:.0} snow {snow:.0?}");
    println!("70 km/h EB: dry {:.0} rain {:.0} snow {:.0}", stop(falls(Weather::Clear, 0.), 70., -9), stop(falls(Weather::Rain, 40.), 70., -9), stop(falls(Weather::Snow, 100.), 70., -9));
    assert!(dry < rain && rain < snow[1] && snow[1] < snow[2], "{dry} {rain} {snow:?}");
    assert!(stop(falls(Weather::Rain, 40.), 70., -9) > stop(falls(Weather::Clear, 0.), 70., -9));
    assert!(snow[2] < 5. * dry, "{dry} {snow:?}");
}

#[test]
fn full_power_spins_the_wheels_in_the_open_and_the_speedometer_jumps() {
    let run = |fall: Fall, notch: i32| {
        let mut s = outside(fall, 5.);
        s.set_notch(notch);
        let (mut most, mut turns, mut was) = (0f64, 0, false);
        for _ in 0..60 * 12 {
            s.step(STEP);
            let spin = s.rim_speed() - s.speed;
            most = most.max(spin);
            let now = s.adhesion.as_ref().is_some_and(|r| r.slipping()[0] > 0.);
            turns += usize::from(now && !was);
            was = now;
        }
        (s.speed * 3.6, most * 3.6, turns)
    };
    let (dry, none, _) = run(falls(Weather::Clear, 0.), 5);
    let (wet, spin, turns) = run(falls(Weather::Snow, 50.), 5);
    let (gentle, calm, _) = run(falls(Weather::Snow, 50.), 1);
    println!("12 s of P5: dry {dry:.1} km/h, snow {wet:.1} km/h, spin {spin:.1} km/h, {turns} times; P1 {gentle:.1} km/h spin {calm:.1}");
    assert_eq!(none, 0.);
    assert!(wet < dry - 1. && spin > 2. && spin < 40. && turns > 1, "{wet} {spin} {turns}");
    assert_eq!(calm, 0.);
}

#[test]
fn a_tunnel_stays_dry() {
    let run = |fall: Fall| {
        let mut s = locked("K5", 1., Some("광화문"));
        s.set_fall(fall);
        s.set_notch(5);
        (0..60 * 30)
            .map(|_| {
                s.step(STEP);
                assert_eq!(s.rim_speed(), s.speed);
                s.speed
            })
            .last()
            .unwrap()
    };
    assert!((run(falls(Weather::Snow, 100.)) - run(falls(Weather::Clear, 0.))).abs() < 1e-9);
}

/// In the worst weather too, trains that drive themselves stop where they should.
#[test]
fn automatic_trains_call_at_their_stations_in_rain_and_snow() {
    for (k, fall) in [falls(Weather::Rain, 10.), falls(Weather::Rain, 100.), falls(Weather::Snow, 100.)].into_iter().enumerate() {
        call(fall, 6, k * 2, 900.);
    }
}
/// The same on every line, for half an hour each.
#[test]
#[ignore = "takes minutes"]
fn automatic_trains_call_everywhere_in_drizzle() {
    call(falls(Weather::Rain, 10.), 1, 0, 1800.);
}
#[test]
#[ignore = "takes minutes"]
fn automatic_trains_call_everywhere_in_heavy_rain() {
    call(falls(Weather::Rain, 100.), 1, 0, 1800.);
}
#[test]
#[ignore = "takes minutes"]
fn automatic_trains_call_everywhere_on_ice() {
    call(falls(Weather::Snow, 100.), 1, 0, 1800.);
}
fn call(fall: Fall, every: usize, from: usize, seconds: f64) {
    let mut worst = (0f64, String::new());
    let mut slow = (0f64, String::new());
    let mut bad = vec![];
    for l in NETWORK.iter().filter(|l| l.code.starts_with('K')).skip(from).step_by(every) {
        for dir in [1., -1.] {
            {
                let first = if dir == 1. { 0 } else { l.stops.len() - 1 };
                let mut s = board(&l.code, first, dir, None, Mode::Ride);
                s.set_fall(fall);
                let (mut calls, mut since) = (0, 0.);
                while s.elapsed < seconds && s.phase != Phase::End {
                    s.step(STEP);
                    if s.phase == Phase::Missed || s.phase == Phase::Derailed {
                        let c = &s.course;
                        let to = s.target_platform().berth;
                        let grade: Vec<f64> = (0..12).map(|i| (c.grade(to - f64::from(i) * 50.) * 1e3).round()).collect();
                        println!("{} {dir}: {} at {to:.0}, speed {:.1}, grades back from the stop {grade:?}", l.code, s.target_platform().stop.name, s.speed);
                        bad.push(format!("{} {dir} {:?} {} {:?} {:.1}", l.code, fall.weather, s.target_platform().stop.name, s.phase, s.position));
                        break;
                    }
                    if s.results.len() > calls {
                        calls = s.results.len();
                        since = s.elapsed;
                        let off = (s.position - s.current_platform().berth).abs();
                        if off > worst.0 {
                            worst = (off, format!("{} {dir} {:?}", l.code, s.current_platform().stop.name));
                        }
                    }
                    if s.elapsed - since > slow.0 {
                        slow = (s.elapsed - since, format!("{} {dir} {:?} {}", l.code, fall.weather, s.position));
                    }
                }
            }
        }
    }
    println!("furthest from the mark {worst:?}, longest without a call {slow:?}");
    assert!(bad.is_empty(), "{bad:#?}");
    assert!(worst.0 < 1.5, "{worst:?}");
}

#[test]
fn the_driver_help_brakes_in_time_on_ice() {
    for (key, station) in [("K2", "한양대"), ("K4", "상계"), ("K1", "구로")] {
        let mut s = locked(key, 1., Some(station));
        s.set_fall(falls(Weather::Snow, 100.));
        s.driver_assist = true;
        s.set_notch(3);
        while s.results.is_empty() && s.phase == Phase::Driving && s.elapsed < 900. {
            s.step(STEP);
        }
        assert!(!s.results.is_empty() && s.phase != Phase::Missed, "{key} {station} {:?} {}", s.phase, s.position);
    }
}

#[test]
fn a_train_in_reverse_and_one_at_rest_take_the_weather_too() {
    let mut s = locked("K2", 1., Some("한양대"));
    s.set_fall(falls(Weather::Snow, 100.));
    let at = s.position;
    s.step(5.);
    assert_eq!((s.position, s.rim_speed()), (at, 0.));
    assert!(line("K2").stops.len() > 1 && !DB.route("K2").stops.is_empty());
}
