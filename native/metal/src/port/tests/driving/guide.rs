use crate::{board, runs, service, start, stop};
use seoul_port::seoul::drive_guide::{Basis, ChangeKind, DriveGuide};
use seoul_port::seoul::drive_state::derail_limit_at;
use seoul_port::seoul::service::{Booking, Call, format_time};
use seoul_port::simulation::{Mode, Phase, Simulation};

fn trip(key: &str, name: &str, dir: f64, number: Option<&str>) -> (Simulation, DriveGuide) {
    let booking = number.map(|number| {
        let runs = runs("K9", 0.);
        let run = runs.iter().find(|r| r.number == number).unwrap().clone();
        Booking { run, runs, at: 0, day: 0. }
    });
    let s = board(key, stop(key, name), dir, booking.as_ref(), Mode::Drive);
    let guide = DriveGuide::new(&s.state());
    (s, guide)
}

#[test]
fn an_express_has_the_booked_time_of_every_pass() {
    for key in ["K9", "K9X"] {
        for (origin, dir, id) in [("김포공항", 1., "E9504"), ("중앙보훈병원", -1., "E9501")] {
            let (mut s, mut guide) = trip(key, origin, dir, Some(id));
            let runs = runs("K9", 0.);
            let rows = &runs.iter().find(|r| r.number == id).unwrap().calls;
            let target = s.target;
            assert!(target > s.current + 1);
            for i in s.current + 1..target {
                let (d, stop) = (s.course.stations[i].berth, s.course.stations[i].i);
                // The stations of the express line begin one later.
                let at = stop + usize::from(key == "K9X");
                let row = rows.iter().find(|r| r.station == at as f64).unwrap();
                assert_eq!(row.arr, 0.);
                assert!(!s.plan.service.as_ref().unwrap().times.contains_key(&stop));
                let pass = guide.read(&s.state(), s.service_time() + 600.).pass.unwrap();
                assert_eq!(pass.station, i);
                assert_eq!(pass.distance, d - s.position);
                assert_eq!(pass.time, row.dep);
                assert_eq!(pass.basis, Basis::Target);
                s.position = d;
            }
            assert_eq!(guide.read(&s.state(), s.service_time()).pass, None);
            assert_eq!(s.target, target);
        }
    }
}

#[test]
fn a_pass_without_a_time_is_estimated_within_the_leg_across_midnight() {
    let (mut s, mut guide) = trip("K9X", "김포공항", 1., Some("E9504"));
    let [from, station, to] = [s.current, s.current + 1, s.target].map(|i| s.course.stations[i].berth);
    let (here, there) = (s.current_platform().i, s.target_platform().i);
    service(&mut s, |service| {
        service.pass_times = None;
        service.times.insert(here, Call::new(here as f64, 0., 86390.));
        service.times.insert(there, Call::new(there as f64, 170., 200.));
    });
    let expected = (86390. + 180. * (station - from) / (to - from)).round();
    s.position += 200.;
    let pass = guide.read(&s.state(), 86400.).pass.unwrap();
    assert_eq!(pass.basis, Basis::Estimate);
    assert_eq!(pass.time, expected);
    assert!(format_time(pass.time).starts_with("00:00:"));
    assert_eq!(guide.read(&s.state(), 86500.).pass.unwrap().time, pass.time);
}

#[test]
fn a_free_express_expects_each_pass_without_changing_its_next_stop() {
    let (mut s, mut guide) = trip("K9X", "김포공항", 1., None);
    let begin = guide.read(&s.state(), 43200.).pass.unwrap();
    assert_eq!(begin.basis, Basis::Expected);
    assert!(begin.time.is_finite() && begin.time > 43200.);
    assert_eq!(guide.read(&s.state(), 43260.).pass.unwrap().time, begin.time + 60.);
    s.position = s.course.stations[1].berth;
    let next = guide.read(&s.state(), 43200.).pass.unwrap().station;
    assert_eq!(s.course.stations[next].stop.name, "신방화");
    s.position = s.course.stations[2].berth;
    assert_eq!(guide.read(&s.state(), 43200.).pass, None);
    assert_eq!(s.target_platform().stop.name, "마곡나루");
    let (all, mut guide) = trip("K9", "김포공항", 1., None);
    assert_eq!(guide.read(&all.state(), 43200.).pass, None);
}

/// The web uses a made-up course here. This walks a real one, there and back.
#[test]
fn changes_are_where_the_limit_changes_in_either_direction_of_a_seek() {
    let mut s = start("K4", 1., None, Mode::Drive);
    s.phase = Phase::Driving;
    let mut guide = DriveGuide::new(&s.state());
    let changes = guide.changes().to_vec();
    assert!(changes.windows(2).all(|w| w[0].at <= w[1].at));
    assert!(changes.iter().any(|c| c.kind == ChangeKind::Line) && changes.iter().any(|c| c.kind == ChangeKind::Curve));
    for c in &changes {
        let limit = s.course.limit(c.at);
        match c.kind {
            ChangeKind::Line => assert!(limit == c.limit && s.course.limit(c.at - 2.) != limit, "{c:?}"),
            // Many steps of a curve are one change, at its lowest limit.
            _ => {
                assert_eq!(derail_limit_at(&s.course, c.at), c.limit);
                // It may have been as low before, under a lower limit of the line.
                let before = derail_limit_at(&s.course, c.at - 2.).max(s.course.limit(c.at - 2.));
                let covered = s.course.limit(c.at - 2.) <= c.limit;
                assert!(c.limit < limit && (covered || before > c.limit), "{c:?}");
            }
        }
    }
    let end = s.course.stations[s.last].berth - 1200.;
    let places: Vec<f64> = (0..).map(|i| f64::from(i) * 37.3).take_while(|d| *d < end).collect();
    for d in places.iter().chain(places.iter().rev()) {
        s.position = *d;
        let next = guide.read(&s.state(), 0.).next;
        let expected = changes.iter().find(|c| c.at > *d);
        assert_eq!(next.map(|n| (n.kind, n.limit, n.distance)), expected.map(|c| (c.kind, c.limit, c.at - d)));
    }
    // Slow down only when the brakes need the distance that is left.
    let lower = changes.iter().find(|c| c.at > 300. && c.kind == ChangeKind::Line && s.course.limit(c.at - 2.) > c.limit);
    let lower = lower.unwrap();
    s.target = s.last;
    s.speed = 27.;
    let brake = (27_f64.powi(2) - (lower.limit / 3.6).powi(2)) / 1.32 + 27. * 3.;
    let from = changes.iter().rev().find(|c| c.at < lower.at).map_or(0., |c| c.at);
    for (gap, decelerate) in [(brake + 1., false), (brake.min(lower.at - from) - 1., true)] {
        s.position = lower.at - gap;
        if s.position > from {
            let next = guide.read(&s.state(), 0.).next.unwrap();
            assert_eq!((next.limit, next.decelerate), (lower.limit, decelerate));
        }
    }
}

#[test]
fn the_terminal_signal_leads_down_to_zero() {
    let (mut s, mut guide) = trip("Kd", "신포", 1., None);
    let end = s.course.stations[s.last].berth;
    s.phase = Phase::Driving;
    s.position = end - 100.;
    s.speed = 19.;
    let reading = guide.read(&s.state(), 0.);
    assert_eq!(reading.limit, s.terminal_signal().unwrap().limit);
    let next = reading.next.unwrap();
    assert_eq!((next.kind, next.limit, next.distance), (ChangeKind::Stop, 0., 100.));
    s.step(1. / 60.);
    assert!(guide.read(&s.state(), 0.).signal.unwrap().braking);
    s.position = end;
    s.derail_risk = 0.1;
    let reading = guide.read(&s.state(), 0.);
    assert_eq!(reading.limit, 0.);
    assert_eq!(reading.next.unwrap().distance, 0.);
    assert_eq!(reading.pass, None);
}
