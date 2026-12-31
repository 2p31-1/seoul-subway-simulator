use crate::{NETWORK, stop};
use seoul_port::game::Game;
use seoul_port::scene::world::view::Mode as View;
use seoul_port::seoul::environment::Preferences;
use seoul_port::seoul::service::departures;
use seoul_port::session::{Pick, Railway};
use seoul_port::simulation::saved::{Look, Saved, Unfit};
use seoul_port::simulation::{Mode, Phase, Reverser, Simulation};
use serde_json::{Value, json};
use std::sync::LazyLock;

static RAILWAY: LazyLock<Railway> = LazyLock::new(|| {
    seoul_port::seoul::city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets").to_string());
    Railway::open().unwrap()
});
const LOOK: Look = Look { view: View::Cab, car: 0, sitting: false, at: None, cab: None };
const NOW: f64 = 1.76e12;

fn pick(key: &str, station: &str, dir: f64) -> Pick {
    Pick { key: key.into(), index: stop(key, station), dir, booking: None, vehicle: "312025".into() }
}
fn begin(pick: &Pick, mode: Mode) -> Game {
    // The orders of the control room are not saved with a trip.
    let preferences = Preferences { radio: false, ..Preferences::default() };
    RAILWAY.depart(pick, mode, preferences, 1.7e12, None).ok().unwrap()
}
fn write(s: &Simulation, pick: &Pick) -> String {
    Saved::new(s, pick, LOOK, "real", NOW).unwrap().write()
}
fn read(text: &str) -> Saved {
    Saved::read(text, &NETWORK).expect("a readable trip")
}
fn resume(text: &str, mode: Mode, pick: &Pick) -> Result<Simulation, Unfit> {
    let mut game = begin(pick, mode);
    game.resume_from(&read(text), "real", NOW)?;
    Ok(game.sim)
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hand {
    Drive,
    Reverse,
    Ride,
    Ato,
}
/// What a player does, by the time of the trip.
fn play(hand: Hand, s: &mut Simulation) {
    let halt = |s: &Simulation| s.phase == Phase::Open && s.stage > 3. || s.phase == Phase::Stopped && s.stage > 1.;
    match hand {
        Hand::Drive => {
            if halt(s) {
                s.use_door();
            }
            if s.phase == Phase::Closed && s.buzzer == 0. && s.stage > 1. {
                s.set_notch(4);
            }
            if s.phase == Phase::Driving {
                s.switch_power();
                s.switch_signal();
                let braking = s.remaining() < s.speed * s.speed / 1.35 + 6.;
                let slow = s.velocity() < f64::min(55., s.derail_limit() - 5.);
                let coast = (s.elapsed * 10.).round() % 70. >= 20.;
                s.set_notch(if braking { -6 } else if slow { 4 } else if coast { 0 } else { -2 });
            }
            if s.phase == Phase::Missed {
                s.set_notch(0);
            }
        }
        Hand::Reverse => {
            if s.phase == Phase::Open {
                s.use_door();
            }
            let origin = s.current_platform().berth;
            let forward = s.reverser == Reverser::Forward;
            if s.phase == Phase::Closed && s.buzzer == 0. && forward && s.position < origin + 1. {
                s.set_notch(5);
            }
            if s.phase == Phase::Driving && forward {
                if s.speed > 9. || s.notch < 0 {
                    s.set_notch(-7);
                }
                if s.speed == 0. {
                    s.set_notch(0);
                    s.select_reverser(Reverser::Reverse);
                }
            } else if s.reverser == Reverser::Reverse && s.phase != Phase::Closed {
                s.set_notch(if s.velocity() < 14. { 3 } else { 0 });
            }
        }
        Hand::Ride => {}
        Hand::Ato => {
            if halt(s) {
                s.use_door();
            }
            if s.can_dispatch() {
                s.operate_ato();
            }
        }
    }
}

/// Saved at many moments, a trip goes on exactly like the one never left.
#[test]
fn a_saved_trip_goes_on_like_the_one_never_left() {
    for (key, station, hand, dir) in [
        ("K1", "종로5가", Hand::Drive, 1.),
        ("K4", "사당", Hand::Drive, 1.),
        ("K4", "경마공원", Hand::Drive, -1.),
        ("K3", "옥수", Hand::Ride, 1.),
        ("K2", "강남", Hand::Ride, -1.),
        ("K7", "자양", Hand::Ato, 1.),
        ("K9X", "당산", Hand::Ride, 1.),
        ("K6", "응암", Hand::Ride, 1.),
        ("K1", "시청", Hand::Reverse, 1.),
    ] {
        let pick = pick(key, station, dir);
        let mode = if hand == Hand::Ride { Mode::Ride } else { Mode::Drive };
        let mut whole = begin(&pick, mode).sim;
        let (mut phases, mut copies) = (vec![], Vec::<Simulation>::new());
        let same = |copies: &[Simulation], whole: &Simulation, frame: i32| {
            let text = write(whole, &pick);
            for s in copies {
                assert_eq!(write(s, &pick), text, "{key} {station} {hand:?} {frame}");
            }
        };
        for frame in 0..18000 {
            if frame % 1523 == 61 || !phases.contains(&whole.phase) && whole.stage > 0.3 {
                phases.push(whole.phase);
                let text = write(&whole, &pick);
                assert!(text.len() < 20000);
                let sim = resume(&text, whole.mode, &pick).unwrap();
                assert!(sim.events.is_empty(), "restoring makes no sound");
                same(std::slice::from_ref(&sim), &whole, frame);
                copies.push(sim);
                if copies.len() > 4 {
                    copies.remove(0);
                }
            }
            for s in std::iter::once(&mut whole).chain(&mut copies) {
                play(hand, s);
                s.step(1. / 60.);
            }
            if frame % 600 == 599 {
                same(&copies, &whole, frame);
            }
        }
        assert!(phases.contains(&Phase::Driving) && phases.contains(&Phase::Closed), "{key} {hand:?}");
    }
}

#[test]
fn a_booked_train_goes_on_as_the_same_train_and_on_time() {
    let mut choice = pick("K3", "옥수", 1.);
    let runs = RAILWAY.runs("K3", 1.).unwrap();
    let booking = departures(&runs, "K3", choice.index, 1., 1.)[40].clone();
    choice.booking = Some(booking.clone());
    let mut sim = begin(&choice, Mode::Ride).sim;
    sim.step(200.);
    let text = write(&sim, &choice);
    let saved = read(&text);
    assert_eq!(saved.timetable(), Some(("K3", 1.)));
    let found = saved.pick(Some(runs.clone())).unwrap();
    let again = found.booking.as_ref().unwrap();
    assert_eq!((&again.run.number, again.at, again.day), (&booking.run.number, booking.at, 1.));
    let mut next = resume(&text, Mode::Ride, &found).unwrap();
    assert_eq!(next.arrival_time(), sim.arrival_time());
    for _ in 0..9000 {
        sim.step(1. / 60.);
        next.step(1. / 60.);
    }
    assert_eq!(write(&next, &choice), write(&sim, &choice));
    assert!(next.results.len() > 1);
    let mut gone: Value = serde_json::from_str(&text).unwrap();
    gone["train"]["number"] = json!("없음");
    assert!(read(&gone.to_string()).pick(Some(runs)).is_err());
}

/// 2호선을 한 바퀴 넘게 돈 열차는 그때의 운행과 시각으로 이어지고, 다른 역으로도 옮겨 간다.
#[test]
fn a_train_on_its_second_lap_goes_on() {
    for dir in [1., -1.] {
        let mut choice = pick("K2", "강남", dir);
        let runs = RAILWAY.runs("K2", 0.).unwrap();
        let all = departures(&runs, "K2", choice.index, dir, 0.);
        choice.booking = all.into_iter().find(|b| b.run.calls[b.at].dep > 36000. && b.follower().is_some_and(|f| f.next.is_some()));
        let first = choice.booking.as_ref().unwrap().run.number.clone();
        let mut sim = begin(&choice, Mode::Ride).sim;
        let lap = |s: &mut Simulation, observe: &mut dyn FnMut(usize, &Simulation)| {
            observe(0, s);
            for tick in 1..=9000 {
                let position = s.position;
                s.step(1.);
                s.events.clear();
                observe(tick, s);
                if s.position < position - 1000. {
                    return;
                }
            }
            panic!("{dir}: 성수에 닿지 못함");
        };
        lap(&mut sim, &mut |_, _| {});
        for _ in 0..400 {
            sim.step(1.);
        }
        let text = write(&sim, &choice);
        let found = read(&text).pick(Some(runs.clone())).unwrap();
        let now = &found.booking.as_ref().unwrap().run.number;
        assert_ne!(*now, first, "{dir}");
        let mut next = resume(&text, Mode::Ride, &found).unwrap();
        assert_eq!((next.service_time(), next.elapsed, next.current), (sim.service_time(), sim.elapsed, sim.current), "{dir}");
        assert_eq!(write(&next, &found), text, "{dir}");
        // 곧바로 다음 바퀴까지 함께 달린다.
        // Compare the original one-second steps in the original order.
        // Report first differences only. No service numbers or save text.
        let sample = |s: &Simulation| {
            let signal = s.signals.as_ref().map(|q| (q.cab.cause, q.cab.hold, q.cab.free, q.cab.limit));
            let leader = s.signals.as_ref().and_then(|q| q.leader()).map(|(late, t)| (late, t.at, t.v, t.station));
            let train = (s.elapsed, s.position, s.speed, s.current, s.phase, s.current_platform().berth);
            (train, signal, leader)
        };
        let mut reference = Vec::new();
        lap(&mut sim, &mut |_, s| reference.push(sample(s)));
        let mut first_seen = [false; 4];
        lap(&mut next, &mut |tick, s| {
            let Some(a) = reference.get(tick) else { return };
            let b = sample(s);
            let differs = [a.0 != b.0, a.1 != b.1, a.2 != b.2, a.0.3 != b.0.3 || a.0.4 != b.0.4];
            for (i, label) in ["motion", "signal", "leader", "stop"].into_iter().enumerate() {
                if differs[i] && !first_seen[i] {
                    eprintln!("LAP_RESUME dir={dir} first={label} tick_s={tick} continuous={a:?} resumed={b:?}");
                    first_seen[i] = true;
                }
            }
        });
        assert_eq!((next.elapsed, next.position, next.current), (sim.elapsed, sim.position, sim.current), "{dir}");
        let stations = RAILWAY.stations(&choice, &sim);
        for name in ["시청", "성수", "잠실"] {
            let to = stations.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("{dir} {name}"));
            let look = Look { ..LOOK };
            let (_, moved) = RAILWAY.go_to(&choice, &sim, to.index, look, Preferences { radio: false, ..Preferences::default() }, NOW).unwrap();
            assert_eq!(moved.sim.current_platform().stop.name, name, "{dir}");
            assert!(moved.sim.goes_round(), "{dir} {name}");
        }
    }
}

#[test]
fn what_cannot_be_read_is_dropped() {
    let choice = pick("K1", "시청", 1.);
    let mut sim = begin(&choice, Mode::Drive).sim;
    sim.use_door();
    sim.step(30.);
    let text = write(&sim, &choice);
    let good: Value = serde_json::from_str(&text).unwrap();
    read(&text);
    let change = |at: &str, to: Value| {
        let mut v = good.clone();
        *v.pointer_mut(at).unwrap_or_else(|| panic!("{at}")) = to;
        v.to_string()
    };
    let without = |of: &str, name: &str| {
        let mut v = good.clone();
        v.pointer_mut(of).unwrap().as_object_mut().unwrap().remove(name).unwrap();
        v.to_string()
    };
    let start: String = text.chars().take(200).collect();
    let broken = [
        "".into(), "{".into(), "null".into(), "[]".into(), "7".into(), "{}".into(), start,
        change("/version", json!(0)), change("/version", json!(2)), change("/key", json!("K99")),
        change("/index", json!(400)), change("/index", json!(-1)), change("/origin", json!("없는역")),
        change("/dir", json!(0)), change("/look/view", json!("scene")), change("/look/car", json!(30)),
        without("", "sim"), change("/sim/phase", json!("derailed")), change("/sim/phase", json!("end")),
        without("/sim", "position"), change("/sim/speed", json!("빠름")), change("/sim/speed", json!(null)),
        change("/sim/notch", json!(2.5)), change("/sim/results", json!([{}])),
        change("/sim/changeover/power", json!("DCC")), change("/sim/brakes", json!(null)),
        change("/sim/brakes/cars/0", json!([1])),
    ];
    for text in &broken {
        assert!(Saved::read(text, &NETWORK).is_none(), "{}", text.chars().take(80).collect::<String>());
    }
    let fewer = json!(good["sim"]["brakes"]["cars"].as_array().unwrap()[1..]);
    let unfit = [
        change("/sim/current", json!(90)), change("/sim/target", json!(0)), change("/from", json!("다른역")),
        change("/sim/position", json!(9e7)), change("/sim/brakes/cars", fewer), without("/sim", "changeover"),
        change("/sim/changeover/next", json!(8)),
    ];
    for text in &unfit {
        assert!(resume(text, Mode::Drive, &choice).is_err());
    }
}

#[test]
fn stations_measured_anew_keep_the_train_at_the_same_part_of_the_leg() {
    let choice = pick("K3", "옥수", 1.);
    let mut sim = begin(&choice, Mode::Ride).sim;
    sim.step(60.);
    assert_eq!(sim.phase, Phase::Driving);
    // The same trip on a line that began 500 m earlier and had shorter legs.
    let origin = sim.current_platform().berth;
    let old = |v: &Value| json!((v.as_f64().unwrap() - origin) * 0.9 + origin + 500.);
    let mut saved: Value = serde_json::from_str(&write(&sim, &choice)).unwrap();
    let state = &mut saved["sim"];
    state["position"] = old(&state["position"]);
    state["marks"] = json!([old(&state["marks"][0]), old(&state["marks"][1])]);
    let next = resume(&saved.to_string(), Mode::Ride, &choice).unwrap();
    assert!((next.position - sim.position).abs() < 1e-6);
}

#[test]
fn the_time_of_day_goes_on_unless_another_one_is_chosen() {
    let choice = pick("K3", "옥수", 1.);
    let mut sim = begin(&choice, Mode::Ride).sim;
    sim.step(60.);
    let text = write(&sim, &choice);
    assert_eq!(resume(&text, Mode::Ride, &choice).unwrap().environment_start, sim.environment_start);
    let morning = Preferences { time: "06:30".into(), ..Preferences::default() };
    let mut game = begin(&choice, Mode::Ride);
    game.sim.resume(&read(&text), "06:30real", &morning, NOW).unwrap();
    let now = game.sim.environment_start / 1000. + game.sim.elapsed + 9. * 3600.;
    assert_eq!((now.rem_euclid(86400.) / 60.).floor(), 6. * 60. + 30.);
}

#[test]
fn a_trip_in_the_rain_goes_on_with_washed_rails() {
    let choice = pick("K2", "한양대", 1.);
    let rain = Preferences { weather: seoul_port::seoul::environment::Weather::Rain, fall: 50., radio: false, ..Preferences::default() };
    let begin = || RAILWAY.depart(&choice, Mode::Ride, rain.clone(), 1.7e12, None).ok().unwrap();
    let mut game = begin();
    game.sim.step(60.);
    // The flat spots are heard until the end of the trip.
    game.sim.flats = 12.5;
    let text = write(&game.sim, &choice);
    let mut next = begin();
    next.resume_from(&read(&text), "real", NOW).unwrap();
    assert_eq!(next.sim.flats, 12.5);
    assert!(next.sim.adhesion.unwrap().fallen > 1.);
}

#[test]
fn the_lamp_of_the_cab_goes_out_with_the_departure_and_keeps_its_switch() {
    let pick = pick("K1", "종각", 1.);
    let mut s = begin(&pick, Mode::Drive).sim;
    assert!(s.cab_lamp());
    // Left alone, it is not among what is saved.
    assert!(!write(&s, &pick).contains("cabSwitch"));
    s.phase = Phase::Driving;
    s.distance_travelled = 40.;
    assert!(!s.cab_lamp());
    // It stays out at the next platform.
    s.phase = Phase::Open;
    assert!(!s.cab_lamp());
    let mut s = begin(&pick, Mode::Drive).sim;
    s.cab_switch = Some(false);
    let back = resume(&write(&s, &pick), Mode::Drive, &pick).unwrap();
    assert_eq!(back.cab_switch, Some(false));
    assert!(!back.cab_lamp());
}
