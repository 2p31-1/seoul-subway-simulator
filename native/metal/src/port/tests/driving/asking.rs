//! 기관사가 관제에 묻고 보고하는 통화. 답을 신호와 시각표의 값과 견준다.
//! docs/driving-radio.md
use crate::signals::trip;
use crate::{board, lock, runs, stop};
use seoul_port::drive::asking::Ask;
use seoul_port::drive::fall::Fall;
use seoul_port::drive::radio::{From, Kind};
use seoul_port::seoul::environment::Weather;
use seoul_port::seoul::service::departures;
use seoul_port::simulation::{Mode, Phase, Simulation};

const STEP: f64 = 0.1;

fn calm(s: &mut Simulation) {
    s.driver_assist = false;
    s.set_signals(true);
    s.set_radio(true, Fall { weather: Weather::Clear, amount: 0. });
    s.set_incidents(false);
    s.set_past_signals(true);
}
/// Let control say what it has to say, and repeat it.
fn quiet(s: &mut Simulation, seconds: f64) {
    for _ in 0..(seconds / STEP) as usize {
        s.answer_radio();
        s.step(STEP);
    }
}
/// Ask and wait for the end of the talk. All that control said about it.
fn ask(s: &mut Simulation, what: Ask) -> Vec<String> {
    let from = s.radio.as_ref().unwrap().log.len();
    assert!(s.asks().contains(&what), "{what:?} not among {:?}", s.asks());
    assert!(s.ask(what) && !s.ask(what) && s.asking() == Some(what));
    for _ in 0..1200 {
        s.step(STEP);
        s.answer_radio();
        if s.asking().is_none() {
            break;
        }
    }
    assert_eq!(s.asking(), None);
    let log = &s.radio.as_ref().unwrap().log[from..];
    let lines: Vec<_> = log.iter().filter(|l| l.kind == Kind::Asked(what)).collect();
    for l in &lines {
        println!("  {:6.1} {:?}: {}", l.at, l.from, l.text);
    }
    assert!(lines[0].from == From::Driver && lines[1].from == From::Control && lines[2].from == From::Driver);
    assert!(lines.windows(2).all(|l| l[1].at >= l[0].at));
    lines.iter().skip(3).filter(|l| l.from == From::Control).map(|l| l.text.clone()).collect()
}
/// On the Jungang line at 회기 with the doors open and an intercity train
/// `ahead` metres before the front.
fn at_hoegi(ahead: f64) -> Simulation {
    behind(ahead).unwrap()
}
/// None where intercity trains have a road of their own.
fn behind(ahead: f64) -> Option<Simulation> {
    let from = stop("Kc", "회기");
    let runs = runs("Kc", 0.);
    let trips = departures(&runs, "Kc", from, 1., 0.);
    let mut s = board("Kc", from, 1., trips.get(trips.len() / 2), Mode::Drive);
    calm(&mut s);
    quiet(&mut s, 30.);
    let front = s.position + s.course.half_train;
    if !s.signals.as_mut().unwrap().park_guest(front + ahead, 1e5) {
        return None;
    }
    s.step(STEP);
    Some(s)
}
#[test]
fn control_tells_where_the_train_ahead_is() {
    let mut s = at_hoegi(500.);
    let said = ask(&mut s, Ask::Ahead);
    let gap = s.signals.as_ref().unwrap().next_ahead().unwrap().gap;
    assert!((gap - 500.).abs() < 12., "{gap}");
    let told = format!("간격 {:.0} m", (gap / 10.).round() * 10.);
    assert!(said[0].contains(&told) && said[0].contains("정차 중") && said[0].contains("열차, 회기역~중랑역 간"), "{said:?} {told}");
}
#[test]
fn control_tells_why_the_signal_is_at_stop_and_does_not_let_the_train_leave() {
    let mut s = at_hoegi(150.);
    assert!(s.signals.as_ref().unwrap().held());
    let said = ask(&mut s, Ask::Signal);
    assert!(said[0].contains("신호 대기") && said[0].contains("열차"), "{said:?}");
    let said = ask(&mut s, Ask::Leave);
    assert!(said[0].contains("발차 불가"), "{said:?}");
}
#[test]
fn control_lets_a_train_leave_when_the_way_is_free() {
    let mut s = trip("K5", 1., 11., Mode::Drive).unwrap();
    calm(&mut s);
    quiet(&mut s, 30.);
    while s.service_time() < s.departure_time().unwrap() {
        s.step(STEP);
    }
    assert!(!s.signals.as_ref().unwrap().held());
    let said = ask(&mut s, Ask::Leave);
    assert!(said[0].contains("발차 가능"), "{said:?}");
}
#[test]
fn control_tells_how_late_the_train_is() {
    let mut s = trip("K5", 1., 11., Mode::Drive).unwrap();
    calm(&mut s);
    quiet(&mut s, 30.);
    while s.service_time() < s.departure_time().unwrap() + 285. {
        s.answer_radio();
        s.step(STEP);
    }
    let said = ask(&mut s, Ask::Late);
    assert!(said[0].contains("약 5분 지연"), "{said:?} {:?}", s.timing());
}
/// A local of line 9 waits for an express. Control names it, and that very
/// train goes past at about the time told.
#[test]
fn control_tells_which_train_is_to_pass() {
    let from = stop("K9", "가양");
    let runs = runs("K9", 0.);
    let trips = departures(&runs, "K9", from, 1., 0.);
    let mut heard = 0;
    for b in trips.iter().filter(|b| (9. ..17.).contains(&(b.run.calls[b.at].dep / 3600.))) {
        let mut s = board("K9", from, 1., Some(b), Mode::Ride);
        calm(&mut s);
        s.step(STEP);
        let Some((at, Some((who, _)))) = s.signals.as_ref().unwrap().stop_to_let_pass() else { continue };
        if at != s.current {
            continue;
        }
        let said = ask(&mut s, Ask::LetPass);
        let number = s.plan.service.as_ref().unwrap().signal_trains.as_ref().unwrap()[who.id].number.clone();
        assert!(said[0].contains(&format!("{number}열차")) && said[0].contains("가양역 대피"), "{said:?} {number}");
        let stood = s.position;
        let mut past = false;
        while s.phase != Phase::Driving && s.elapsed < 900. {
            s.step(STEP);
            past |= s.signals.as_ref().unwrap().trains(s.service_time()).any(|t| t.id == who.id && t.at > stood + 5.);
        }
        assert!(past, "{number} did not pass");
        heard += 1;
        if heard == 3 {
            break;
        }
    }
    assert!(heard > 0);
}
/// Drive on until the train stands before the stop signal.
fn before_the_signal(s: &mut Simulation) {
    lock(s);
    for _ in 0..60 * 400 {
        let signals = s.signals.as_ref().unwrap();
        let (free, v) = (signals.cab.free, s.speed);
        s.set_notch(if v * v / 1.2 > free - 25. { -7 } else if v < 9. { 3 } else { 0 });
        s.answer_radio();
        s.step(1. / 60.);
        if s.phase == Phase::Driving && s.speed == 0. && s.signals.as_ref().unwrap().at_red() {
            break;
        }
    }
    s.set_notch(-7);
    assert!(s.signals.as_ref().unwrap().at_red(), "{:?}", s.signals.as_ref().unwrap().cab);
    quiet(s, 45.);
}
/// Control lets the train past a stop signal only if nobody is before the
/// next one. The equipment then keeps it at 15 km/h and stops it there.
#[test]
fn a_stop_signal_is_passed_only_into_an_empty_section() {
    let (mut granted, mut refused) = (0, 0);
    let s = at_hoegi(500.);
    let front = s.position + s.course.half_train;
    let posts: Vec<f64> = s.signals.as_ref().unwrap().heads().map(|d| d - front).filter(|d| *d > 700. && *d < 1900.).collect();
    println!("signals {posts:.0?} m ahead");
    // The tail just beyond a signal, so that the one before it is at stop and
    // the section between is empty, or in the middle of a section.
    let near = posts.iter().skip(1).map(|d| d + 45.);
    let middle = posts.windows(2).map(|w| (w[0] + w[1]) / 2.).filter(|d| *d > posts[0] + 110.);
    for ahead in near.chain(middle).collect::<Vec<_>>() {
        let Some(mut s) = behind(ahead) else { continue };
        before_the_signal(&mut s);
        let signals = s.signals.as_ref().unwrap();
        let (free, gap) = (signals.section_free(), signals.cab.gap);
        let front = s.position + s.course.half_train;
        let said = ask(&mut s, Ask::PassRed);
        let signals = s.signals.as_ref().unwrap();
        let Some([red, next]) = free else {
            refused += 1;
            assert!(said[0].contains("승인할 수 없습니다") && !signals.cab.special, "{said:?}");
            continue;
        };
        granted += 1;
        assert!(front < red && front + gap > next, "train within the section: {front} {red} {next} {gap}");
        assert!(said[0].contains("승인합니다") && said[0].contains("15 km") && signals.cab.special, "{said:?}");
        assert_eq!(s.line_speed(), 15.);
        let passed = signals.cab.passed;
        // Up to the next signal at walking pace.
        let mut top = 0f64;
        for _ in 0..60 * 600 {
            s.set_notch(if s.velocity() < 12. { 2 } else if s.velocity() > 14. { -2 } else { 0 });
            s.answer_radio();
            s.step(1. / 60.);
            top = top.max(s.velocity());
            if s.signals.as_ref().unwrap().cab.passed > passed {
                break;
            }
        }
        let signals = s.signals.as_ref().unwrap();
        println!("{ahead} m: up to {top:.0} km/h, held {:.0} m past the next signal, {:.0} m behind the train", s.position + s.course.half_train - next, signals.cab.gap);
        assert!(top < 17. && signals.cab.passed == passed + 1 && s.derailment.is_none());
        assert!((s.position + s.course.half_train - next).abs() < 5. && signals.cab.gap > 0.);
        // The equipment brings it to a stand there.
        for _ in 0..60 * 20 {
            s.step(1. / 60.);
        }
        let over = s.position + s.course.half_train - next;
        println!("  stands {over:.0} m past it");
        assert!(s.speed == 0. && over < 30. && s.derailment.is_none() && s.signals.as_ref().unwrap().cab.gap > 20.);
    }
    println!("{granted} granted, {refused} refused");
    assert!(granted > 0 && refused > 0);
}
/// With a train in the section behind the signal no permission is given.
#[test]
fn a_train_close_ahead_forbids_to_pass_the_signal() {
    let mut s = at_hoegi(1000.);
    before_the_signal(&mut s);
    assert!(s.signals.as_ref().unwrap().section_free().is_none());
    let said = ask(&mut s, Ask::PassRed);
    assert!(said[0].contains("승인할 수 없습니다"), "{said:?}");
    assert!(!s.signals.as_ref().unwrap().cab.special);
}
#[test]
fn reports_bring_orders_that_hold() {
    let mut s = trip("K5", 1., 11., Mode::Drive).unwrap();
    calm(&mut s);
    quiet(&mut s, 30.);
    let said = ask(&mut s, Ask::Patient);
    assert!(said[0].contains("60초") && s.radio.as_ref().unwrap().stay(s.elapsed), "{said:?}");
    quiet(&mut s, 70.);
    assert!(!s.radio.as_ref().unwrap().stay(s.elapsed));
    let said = ask(&mut s, Ask::Door);
    assert!(said[0].contains("재개폐") && s.radio.as_ref().unwrap().stay(s.elapsed), "{said:?}");
}
/// On the way: the platform, the limit and a slow order of the driver's own.
#[test]
fn on_the_way_control_knows_the_next_station_and_the_limit() {
    let mut s = trip("Kc", 1., 11., Mode::Drive).unwrap();
    calm(&mut s);
    quiet(&mut s, 30.);
    while s.service_time() < s.departure_time().unwrap() - 5. {
        s.step(STEP);
    }
    lock(&mut s);
    while s.velocity() < 30. {
        s.set_notch(3);
        s.answer_radio();
        s.step(STEP);
    }
    s.set_notch(0);
    let next = s.target_platform();
    let (name, platform) = (next.stop.name.clone(), next.platform.clone().unwrap_or_default());
    let said = ask(&mut s, Ask::Track);
    assert!(said[0].contains(&name) && said[0].contains(&format!("{platform}번 승강장")), "{said:?}");
    if s.asks().contains(&Ask::Limit) {
        let limit = s.line_speed();
        let said = ask(&mut s, Ask::Limit);
        assert!(said[0].contains("km") && (said[0].contains(&format!("{limit:.0} km")) || s.line_speed() != limit), "{said:?} {limit}");
    }
}
/// What nobody can know is not made up.
#[test]
fn control_says_what_it_does_not_know() {
    let mut s = board("K5", stop("K5", "마곡"), 1., None, Mode::Drive);
    calm(&mut s);
    quiet(&mut s, 30.);
    assert!(!s.asks().contains(&Ask::Late) && !s.asks().contains(&Ask::LetPass));
    // Without the radio nobody can be called.
    s.set_radio(false, Fall { weather: Weather::Clear, amount: 0. });
    assert!(s.asks().is_empty() && !s.ask(Ask::Leave) && s.asking().is_none());
}
