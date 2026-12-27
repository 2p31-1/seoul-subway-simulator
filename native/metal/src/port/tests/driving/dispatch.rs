use crate::calendar::midnight;
use crate::{all_runs, board, line, lock, runs};
use seoul_port::seoul::dispatch::{Dispatch, estimate};
use seoul_port::seoul::service::{Booking, Call, Run, Runs, departures};
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::collections::BTreeSet;
use std::sync::Arc;

fn booked(runs: &Runs, run: &Arc<Run>, day: f64) -> Booking {
    Booking { run: run.clone(), runs: runs.clone(), at: 0, day }
}
fn play(key: &str, booking: Option<&Booking>) -> (Simulation, Dispatch) {
    let (index, dir) = booking.map_or((0, 1.), |b| (b.run.calls[0].station as usize, b.run.dir));
    let s = board(key, index, dir, booking, Mode::Drive);
    let panel = Dispatch::new(&s.state(), line(key));
    (s, panel)
}
fn numbers(panel: &mut Dispatch, s: &Simulation) -> Vec<String> {
    panel.update(&s.state()).others.iter().map(|o| o.run.number.clone()).collect()
}
fn first(run: &Run) -> f64 {
    let c = &run.calls[0];
    if c.arr != 0. { c.arr } else { c.dep }
}
fn last(run: &Run) -> f64 {
    let c = run.calls.last().unwrap();
    if c.dep != 0. { c.dep } else { c.arr }
}

#[test]
fn estimates_respect_dwell_and_the_ends_on_both_ways_through_city_hall() {
    for dir in [1., -1.] {
        let a = if dir > 0. { 42. } else { 0. };
        let b = 42. - a;
        let calls = vec![Call::new(a, 85000., 85100.), Call::new(b, 85200., 85230.)];
        let run = Run { number: "S21".into(), type_: "일반".into(), key: "K2".into(), dir, calls, next: None };
        let at = |time| estimate(&run, time, 43.);
        assert_eq!(at(84999.), None);
        assert_eq!(at(85050.), Some(a));
        assert_eq!(at(85150.), Some(42.5));
        assert_eq!(at(85230.), Some(b));
        assert_eq!(at(85231.), None);
    }
}

#[test]
fn a_booked_train_waits_for_its_time_and_is_shown_at_its_station_of_the_loop() {
    let all = runs("K2", 0.);
    for dir in [1., -1.] {
        let index = 21;
        let bookings = departures(&all, "K2", index, dir, 0.);
        let ticket = bookings.iter().find(|b| b.run.calls[b.at].dep >= 28800.).unwrap();
        let mut s = board("K2", index, dir, Some(ticket), Mode::Drive);
        let mut panel = Dispatch::new(&s.state(), line("K2"));
        assert!(!Dispatch::needs_runs(&s.state()));
        let data = panel.update(&s.state());
        assert!(data.others.len() > 10);
        assert_eq!(data.position, index as f64);
        assert_eq!(data.calls[0].name, line("K2").stops[index].name);
        let inside = |p: f64| (0. ..43.).contains(&p);
        assert!(data.others.iter().all(|o| o.run.number != data.number && inside(o.position)));
        lock(&mut s);
        s.operate_ato();
        s.step(4.);
        assert_eq!(s.phase, Phase::Closed);
        s.step(5.);
        assert_eq!(s.phase, Phase::Driving);
        assert!((panel.update(&s.state()).position - index as f64) * dir > 0.);
    }
}

#[test]
fn both_branches_of_line_5_share_their_trains_only_up_to_gangdong() {
    assert_eq!(line("K5").stops[38].name, "강동");
    assert_eq!(line("K5M").stops[38].name, "강동");
    for day in [0., 1.] {
        let all = all_runs("K5", day);
        for key in ["K5", "K5M"] {
            let runs = runs(key, day);
            let own = all.iter().filter(|r| r.key == key).cloned().map(Arc::new).collect::<Vec<_>>();
            let unique: BTreeSet<_> = runs.iter().map(|r| &r.number).collect();
            assert_eq!(unique.len(), runs.len());
            assert!(runs.len() > own.len() + 100);
            for r in runs.iter().filter(|r| r.key != key) {
                assert!(r.calls.iter().all(|c| c.station <= 38.));
                assert_eq!(estimate(r, last(r) + 1., 0.), None);
            }
            let own = Arc::new(own);
            for dir in [1., -1.] {
                let choices = departures(&runs, key, 15, dir, day);
                assert_eq!(choices.len(), departures(&own, key, 15, dir, day).len());
                assert!(choices.iter().all(|b| b.run.key == key));
            }
        }
    }
}

#[test]
fn an_inbound_train_of_line_6_uses_the_last_trunk_section_before_the_loop() {
    let mut s = board("K6", 9, -1., None, Mode::Drive);
    let mut panel = Dispatch::new(&s.state(), line("K6"));
    let course = s.course.clone();
    let at = |i| course.stations.iter().find(|p| p.i == i).unwrap().d;
    s.position = (at(7) + at(6)) / 2.;
    let data = panel.update(&s.state());
    assert!((data.position - 6.5).abs() < 1e-6);
    assert_eq!(data.marker_dir, -1.);
    s.position = (at(6) + at(5)) / 2.;
    let data = panel.update(&s.state());
    assert!((data.position - 0.5).abs() < 1e-6);
    assert_eq!(data.marker_dir, 1.);
    let end = &data.itinerary[data.itinerary.len() - 7..];
    assert_eq!(end, ["응암", "역촌", "불광", "독바위", "연신내", "구산", "응암"]);
}

#[test]
fn markers_meet_every_call_and_cross_every_section_in_order() {
    for number in 2..=8 {
        for day in [0., 1.] {
            let file = format!("K{number}");
            let keys: BTreeSet<_> = all_runs(&file, day).into_iter().map(|r| r.key).collect();
            for key in keys {
                let circle = if key == "K2" { (line("K2").stops.len() - 1) as f64 } else { 0. };
                for run in runs(&key, day).iter() {
                    for (j, c) in run.calls.iter().enumerate() {
                        let arr = if c.arr != 0. { c.arr } else { c.dep };
                        assert_eq!(estimate(run, arr, circle), Some(c.station), "{}", run.number);
                        if c.dep != 0. {
                            assert_eq!(estimate(run, c.dep, circle), Some(c.station), "{}", run.number);
                        }
                        let Some(previous) = j.checked_sub(1).map(|j| &run.calls[j]) else { continue };
                        let middle = if circle != 0. {
                            (previous.station + run.dir * 0.5 + circle) % circle
                        } else {
                            (previous.station + c.station) / 2.
                        };
                        assert_eq!(estimate(run, (previous.dep + arr) / 2., circle), Some(middle), "{}", run.number);
                    }
                }
            }
        }
    }
}

#[test]
fn free_driving_keeps_the_trains_of_friday_past_midnight() {
    let (mut s, mut panel) = play("K2", None);
    assert!(Dispatch::needs_runs(&s.state()));
    let days = [runs("K2", 0.), runs("K2", 1.)];
    panel.load(days.clone().map(Some));
    s.environment_start = (midnight(2026, 12, 12) - 1.) * 1000.;
    assert_eq!(panel.update(&s.state()).now, 86399.);
    s.elapsed = 1.;
    let data = panel.update(&s.state());
    assert_eq!(data.now, 86400.);
    assert!(data.others.iter().any(|o| o.run.number == "S2494" && o.position == 1. && o.stopped));
    s.elapsed = 10800.;
    assert_eq!(panel.update(&s.state()).now, 97199.);
    s.elapsed += 1.;
    let data = panel.update(&s.state());
    assert_eq!(data.now, 10800.);
    assert!(data.others.is_empty());
    s.elapsed = 8. * 3600. + 1.;
    let morning = |day: usize| -> Vec<String> {
        let running = |r: &&Arc<Run>| r.calls[0].dep <= 28800. && r.calls.last().unwrap().arr >= 28800.;
        days[day].iter().filter(running).map(|r| r.number.clone()).collect()
    };
    assert_eq!(numbers(&mut panel, &s), morning(1));
    // Changing the environment can leave the second of the clock unchanged.
    s.environment_start = (midnight(2026, 12, 14) - 1.) * 1000.;
    assert_eq!(numbers(&mut panel, &s), morning(0));
    s.environment_start = (midnight(2026, 12, 25) - 1.) * 1000.;
    assert_eq!(numbers(&mut panel, &s), morning(1));
    assert_eq!(panel.update(&s.state()).delay_seconds, None);
}

#[test]
fn a_booking_for_a_holiday_ignores_the_clock_and_the_other_branches() {
    for key in ["K2S", "K2D", "K5", "K5M"] {
        let runs = runs(key, 1.);
        let early = |r: &&Arc<Run>| r.key == key && (28800. ..30000.).contains(&r.calls[0].dep);
        let run = runs.iter().find(early).unwrap();
        let (mut s, mut panel) = play(key, Some(&booked(&runs, run, 1.)));
        s.environment_start = (midnight(2026, 12, 14) + 1800.) * 1000.;
        let now = panel.update(&s.state()).now;
        assert_eq!(now, s.service_time().floor());
        let expected: Vec<_> =
            runs.iter().filter(|r| r.number != run.number && first(r) <= now && last(r) >= now).collect();
        assert!(!expected.is_empty());
        assert_eq!(numbers(&mut panel, &s), expected.iter().map(|r| r.number.clone()).collect::<Vec<_>>(), "{key}");
        for (train, run) in panel.update(&s.state()).others.iter().zip(expected) {
            assert!(train.position >= 0. && train.position < line(key).stops.len() as f64);
            assert!(run.key == key || train.position <= 38.);
        }
    }
}

#[test]
fn an_express_is_not_shown_as_stopped_where_it_passes() {
    let all = runs("K4", 0.);
    let run = all.iter().find(|r| r.number != "K4402" && r.calls[0].dep < 23700. && r.calls.last().unwrap().arr > 24180.);
    let (mut s, mut panel) = play("K4", Some(&booked(&all, run.unwrap(), 0.)));
    let begin = s.plan.service.as_ref().unwrap().start;
    let mut marker = |time: f64| {
        s.elapsed = time - begin;
        let data = panel.update(&s.state());
        data.others.iter().find(|o| o.run.number == "K4402").map(|o| (o.position, o.stopped))
    };
    assert!(marker(23850.).unwrap().1);
    assert!(marker(23880.).unwrap().1);
    assert!(!marker(23881.).unwrap().1);
    assert_eq!(marker(24000.), Some((48., false)));
    assert!(marker(24120.).unwrap().1);
    assert!(marker(30270.).unwrap().1);
    assert_eq!(marker(30271.), None);
}

#[test]
fn delays_follow_the_train_across_midnight_and_do_not_count_the_dwell() {
    let all = runs("K2", 0.);
    let run = all.iter().find(|r| r.number == "S2494").unwrap();
    let (mut s, mut panel) = play("K2", Some(&booked(&all, run, 0.)));
    let begin = s.plan.service.as_ref().unwrap().start;
    let mut at = |s: &mut Simulation, time: f64, stopped: bool| {
        s.phase = if stopped { Phase::Open } else { Phase::Driving };
        s.elapsed = time - begin;
        panel.update(&s.state()).clone()
    };
    let i = run.calls.iter().position(|c| c.arr == 86400.).unwrap();
    s.target = s.calls[i];
    assert_eq!(at(&mut s, 86403., false).delay_seconds, Some(3.));
    let moving = at(&mut s, 86533., false);
    assert_eq!(moving.call_index, Some(i));
    assert!(!moving.stopped);
    s.current = s.target;
    let stopped = at(&mut s, 86403., true);
    assert_eq!(stopped.delay_seconds, Some(0.));
    assert!(stopped.stopped);
    assert_eq!(at(&mut s, 86433., true).delay_seconds, Some(3.));
    s.current = s.last;
    let end = at(&mut s, 87460., true);
    assert_eq!(end.delay_seconds, None);
    assert_eq!(end.call_index, Some(s.calls.len() - 1));
    assert_eq!(end.calls.last().unwrap().name, end.calls[0].name);
}
