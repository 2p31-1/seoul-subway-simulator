//! Longitudinal motion. Compare successive speeds of the same train, even
//! when the displacement still passes the separate car-pose regression.
use super::*;
use crate::seoul::service::{Runs, actual, departures};
use std::sync::Arc;

// Exact both at midnight and after adding fractional seconds to a Unix clock.
const H: f64 = 0.125;
const PULL: f64 = 3. / 3.6;
const BRAKE: f64 = 3.5 / 3.6;
const JERK: f64 = 1.;
const ROUND: f64 = 1e-6;

#[derive(Default)]
struct Gauge {
    samples: usize,
    previous: Option<f64>,
    accel: Option<f64>,
    speed: f64,
    pull: f64,
    brake: f64,
    jerk: f64,
    door: f64,
    opened: bool,
    cars: Vec<CarPose>,
}

impl Gauge {
    fn measure(&mut self, v: f64) {
        assert!(v.is_finite() && v >= -ROUND, "invalid speed {v}");
        self.samples += 1;
        self.speed = self.speed.max(v);
        if let Some(old) = self.previous.replace(v) {
            let a = (v - old) / H;
            self.pull = self.pull.max(a);
            self.brake = self.brake.max(-a);
            if let Some(before) = self.accel.replace(a) {
                self.jerk = self.jerk.max((a - before).abs() / H);
            }
        }
    }

    fn shown(&mut self, shown: &Shown, time: f64) {
        assert!(shown.updated && !shown.cars.is_empty(), "no cars at {time}");
        let v = shown.motion.speed / 3.6;
        let door = shown.open();
        assert!((0. ..=1.).contains(&door));
        if door > 0. || self.door > 0. {
            assert!(v.abs() < ROUND, "open door at {time} old={} new={door} v={v}", self.door);
        }
        self.opened |= door > 0.;
        self.door = door;
        if let Some(old) = self.previous {
            let bound = v.max(old) * H + BRAKE * H * H / 2. + EPS;
            let mut matched = 0;
            for a in &self.cars {
                if let Some(b) = shown.cars.iter().find(|p| p.car == a.car) {
                    let delta = separation(a.position, b.position);
                    assert!(delta <= bound, "time={time} car={} delta={delta} bound={bound}", a.car);
                    matched += 1;
                }
            }
            assert!(matched > 0, "no common car at {time}");
        }
        self.cars.clone_from(&shown.cars);
        self.measure(v);
    }

    fn report(&self, label: &str) {
        eprintln!(
            "DYNAMICS {label} dt={H} n={} vmax={:.6} pull={:.6} brake={:.6} jerk={:.6}",
            self.samples, self.speed, self.pull, self.brake, self.jerk
        );
        assert!(self.samples >= 3 && self.speed > 0., "{label} insufficient motion");
    }

    fn check(&self, label: &str, pull: f64, brake: f64) {
        self.report(label);
        self.check_limits(label, pull, brake);
    }

    fn check_limits(&self, label: &str, pull: f64, brake: f64) {
        assert!(self.pull <= pull + ROUND, "{label} pull={} > {pull}", self.pull);
        assert!(self.brake <= brake + ROUND, "{label} brake={} > {brake}", self.brake);
        assert!(self.jerk <= JERK + ROUND, "{label} jerk={} > {JERK}", self.jerk);
    }
}

/// No map build. Check the integral independently of the speed reported
/// to the scene. For |jerk| <= J the trapezoid error is at most J h³/12.
#[test]
fn metro_departure_pass_and_arrival_in_both_directions() {
    for reverse in [false, true] {
        let sign = if reverse { -1. } else { 1. };
        let d = |x: f64| 4000. + sign * x;
        let calls = [
            Call::new(d(0.), 30000., 30020.),
            Call::new(d(1000.), 30120., 30150.),
            Call::new(d(2000.), 0., 30230.),
            Call::new(d(3000.), 30310., 0.),
        ];
        let mut gauge = Gauge::default();
        let mut prev: Option<f64> = None;
        for tick in 0..=310 * 8 {
            let time = 30000. + f64::from(tick) * H;
            let p = counterpart(&calls, time, reverse).expect("gap inside the run");
            assert_eq!(booked_counterpart("K1", &calls, time, reverse), Some(p));
            if let Some(x) = prev {
                let advance = (p.at - x) * sign;
                let expected = (gauge.previous.unwrap() + p.v) * H / 2.;
                assert!((advance - expected).abs() <= JERK * H.powi(3) / 12. + ROUND,
                    "time={time} reverse={reverse} moved={advance} expected={expected}");
            }
            prev = Some(p.at);
            gauge.measure(p.v);
            if time <= 30020. || (30120. ..=30150.).contains(&time) || time == 30310. {
                let stop = if time <= 30020. { 0 } else if time <= 30150. { 1 } else { 3 };
                assert!((p.at - calls[stop].station).abs() < ROUND && p.v.abs() < ROUND, "{time} {p:?}");
            }
            if time == 30230. {
                assert!(p.v > 0. && p.dwell == 0., "stopped at a pass {p:?}");
            }
        }
        gauge.check(&format!("source=counterpart reverse={reverse}"), PULL, BRAKE);
        assert!(gauge.pull > 0. && gauge.brake > 0.);
    }
}

/// An impossible timetable must not disappear at its published arrival,
/// jump to the far platform, or exceed the limits to make up the deficit.
#[test]
fn metro_infeasible_arrival_accounts_for_lost_time() {
    use crate::seoul::service::motion::{Limits, Plan};
    let calls = [Call::new(0., 30000., 30020.), Call::new(1200., 30030., 0.)];
    let duration = Plan::new(1200., 10., 0., 0., Limits::metro()).duration;
    // Synthetic rows have no stored projection. Read the final time from
    // this leg's duration and verify it against the sampler below.
    let arrival = calls[0].dep + duration;
    // Even without jerk and speed limits, two linear ramps need this long.
    let floor = (2. * 1200. * (PULL.recip() + BRAKE.recip())).sqrt();
    assert!(duration.is_finite() && duration >= floor && duration < 300.);
    let due = counterpart(&calls, calls[1].arr, false).expect("train lost at timetable cut");
    assert!(due.v > 0. && due.at > 0. && due.at <= PULL * 10. * 10. / 2. + ROUND);
    let mut gauge = Gauge::default();
    for tick in 0..=(duration / H).floor() as i32 {
        let time = calls[0].dep + f64::from(tick) * H;
        let p = counterpart(&calls, time, false).expect("gap before actual arrival");
        gauge.measure(p.v);
    }
    let end = counterpart(&calls, arrival, false).expect("no actual arrival");
    assert!((end.at - calls[1].station).abs() < ROUND && end.v.abs() < ROUND, "{end:?}");
    assert!(counterpart(&calls, arrival + H, false).is_none());
    gauge.check(&format!("source=shortfall due={} actual={arrival} delay={:.3}", calls[1].arr, duration - 10.), PULL, BRAKE);
}

#[derive(Debug, Copy, Clone)]
enum Event {
    Arrive,
    Leave,
    Pass,
    Renumber(&'static str),
}

/// One window on either side of the exact timetable second. A consist
/// changing roads must stay visible under the same number.
fn window(
    scene: &mut Traffic, c: &Course, service: Option<&Service>, player: f64,
    number: &str, reverse: bool, time: f64, event: Event,
) {
    let mut gauge = Gauge::default();
    let label = format!("line={} run={number} booked={} reverse={reverse} player={player:.1} time={time} event={event:?}",
        c.line.code, service.is_some());
    for tick in -32..=32 {
        let now = time + f64::from(tick) * H;
        let elapsed = service.map_or(f64::from(tick + 32) * H, |s| now - s.start);
        assert!(elapsed >= 0.);
        scene.update(c, service, player, elapsed, Some(MONDAY + now), None);
        let next = if let Event::Renumber(next) = event { next } else { number };
        let mut rows = scene.scene_runs().filter(|(id, back, ..)| (*id == Some(number) || *id == Some(next)) && *back == reverse);
        let (current, _, at, speed, estimated) = rows.next().unwrap_or_else(|| panic!("missing {label} now={now}"));
        assert!(!estimated && rows.next().is_none(), "{label} duplicate");
        let number = if MONDAY + now - MONDAY >= time { next } else { number };
        assert_eq!(current, Some(number), "{label} wrong train number at {now}");
        let shown = if reverse {
            let id = scene.visible_other.expect("empty opposing slot");
            let selected = match &scene.timetable {
                Some(days) => &days[id % 2].against[id / 2].number,
                None => &scene.opposing_numbers[id],
            };
            assert_eq!(selected, number);
            assert!((scene.distance - (at - player).abs()).abs() < ROUND);
            &scene.other
        } else {
            &scene.same.iter().find(|(id, _)| scene.free_train(*id).is_some_and(|t| t.number == number))
                .unwrap_or_else(|| panic!("no visible {label} at {now}")).1
        };
        assert!((shown.motion.speed / 3.6 - speed).abs() < ROUND, "{label} map and car speeds differ");
        gauge.shown(shown, now);
        match event {
            Event::Arrive if tick >= 0 => assert!(speed.abs() < ROUND, "{label} moving after arrival"),
            Event::Leave | Event::Renumber(_) if tick <= 0 => assert!(speed.abs() < ROUND, "{label} early departure"),
            Event::Pass => assert!(speed > 0. && shown.open() == 0., "{label} stopped at pass"),
            _ => {}
        }
    }
    gauge.check(&label, PULL, BRAKE);
    assert_eq!(gauge.opened, !matches!(event, Event::Pass), "{label} doors");
}

/// In the delayed copy the last leg has one second on paper. The
/// successor must wait for the real departure from Seongsu, even when
/// its printed first time has already passed.
#[test]
#[ignore = "CPU course, line 2 handover"]
fn metro_seongsu_one_train_through_a_late_number_change() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let runs = read_runs(&read(&runs_file("K2", 0.)).unwrap(), "K2").unwrap();
    let (_, c) = departure_course(&db, "K2", 0, 1., None, None);
    let s = c.stations.iter().find(|s| s.stop.code == "211").unwrap();
    for (reverse, from, to) in [(false, "S2046", "S2100"), (true, "S2041", "S2105")] {
        let run = |id: &str| runs.iter().find(|r| r.number == id && r.key == "K2").unwrap().clone();
        let next = run(to);
        let raw = next.calls[0].dep;
        for delay in [false, true] {
            let mut first = run(from);
            assert_eq!(first.next.as_deref(), Some(to));
            if delay {
                let calls = &mut Arc::make_mut(&mut first).calls;
                let last = calls.len() - 1;
                calls[last - 1].dep = raw - 11.;
                calls[last].arr = raw - 10.;
            }
            let pair = Arc::new(vec![first, next.clone()]);
            let rows = free_trains(&pair, &c.line, c.dir, 0, &c.track, reverse);
            let old = rows.iter().find(|t| t.number == from && t.calls.last().unwrap().dep == raw).unwrap();
            let new = rows.iter().find(|t| t.number == to && t.calls[0].dep == raw).unwrap();
            let change = actual(&old.calls, old.calls.len() - 1).1;
            assert_eq!(actual(&new.calls, 0).0, change);
            if delay { assert!(change > raw + 10.); }
            let player = if reverse { s.berth } else { s.berth - 500. };
            let tables = [FreeDay::new(&c, &pair, 0), FreeDay::default()];
            let mut scene = Traffic::new(&c, player, 0., Some(tables));
            window(&mut scene, &c, None, player, from, reverse, change, Event::Renumber(to));
        }
    }
}

fn kc_runs() -> Runs {
    let runs = read_runs(&read(&runs_file("Kc", 0.)).unwrap(), "Kc").unwrap();
    // Remove unrelated services to exercise the same physical train in
    // every sample without spending each frame on a full service day.
    Arc::new(runs.iter().filter(|r| matches!(r.number.as_str(), "K2505" | "K5024" | "K5162")).cloned().collect())
}

#[test]
#[ignore = "CPU course, booked and free Gyeongui branch"]
fn metro_k2505_booked_and_free_across_neunggok() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let runs = kc_runs();
    let start = 12; // 대곡
    let ride = departures(&runs, "Kc", start, -1., 0.).into_iter().find(|r| r.run.number == "K5024").unwrap();
    for booking in [None, Some(&ride)] {
        let (plan, c) = departure_course(&db, "Kc", start, -1., booking, None);
        let tables = booking.is_none().then(|| [FreeDay::new(&c, &runs, start), FreeDay::default()]);
        let mut scene = Traffic::new(&c, 0., 0., tables);
        let free = free_trains(&runs, &c.line, c.dir, start, &c.track, true);
        let rows = plan.service.as_deref().and_then(|s| s.signal_trains.as_deref()).unwrap_or(&free);
        let calls = &rows.iter().find(|r| r.number == "K2505").unwrap().calls;
        for (site, raw, event) in [("K322", 31530., Event::Arrive), ("K322", 31590., Event::Leave), ("K321", 31740., Event::Pass)] {
            let i = calls.iter().position(|q| q.dep == raw || q.arr == raw).unwrap();
            let (a, b) = actual(calls, i);
            let time = if matches!(event, Event::Arrive) { a } else { b };
            eprintln!("CLOCK run=K2505 raw={raw} actual={time} event={event:?}");
            let player = c.stations.iter().find(|s| s.stop.code == site).unwrap().berth;
            window(&mut scene, &c, plan.service.as_deref(), player, "K2505", true, time, event);
        }
    }
}

#[test]
#[ignore = "CPU course, free Gyeongui neighbours"]
fn metro_free_ahead_and_behind_including_midnight() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let runs = kc_runs();
    let (_, c) = departure_course(&db, "Kc", 16, -1., None, None);
    let mut scene = Traffic::new(&c, 0., 0., Some([FreeDay::new(&c, &runs, 16), FreeDay::default()]));
    let rows = free_trains(&runs, &c.line, c.dir, 16, &c.track, false);
    for (number, site, raw) in [("K5024", "K322", 31470.), ("K5162", "K318", 86400.)] {
        let calls = &rows.iter().find(|r| r.number == number).unwrap().calls;
        let i = calls.iter().position(|q| q.arr == raw).unwrap();
        let (arrival, departure) = actual(calls, i);
        eprintln!("CLOCK run={number} raw={raw} actual={arrival} leave={departure}");
        let at = c.stations.iter().find(|s| s.stop.code == site).unwrap().berth;
        for side in [-1., 1.] {
            let player = at + side * 500.;
            window(&mut scene, &c, None, player, number, false, arrival, Event::Arrive);
            window(&mut scene, &c, None, player, number, false, departure, Event::Leave);
        }
    }
}

/// Compress only a copy of the Digital Media City → Susaek run. Both
/// camera positions can see the whole approach. A premature berth hold
/// would jump there at the published cut while the train is accelerating.
#[test]
#[ignore = "CPU course, delayed terminal and visible retention"]
fn metro_late_terminal_survives_both_clock_boundaries() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let mut target = (**kc_runs().iter().find(|r| r.number == "K5024").unwrap()).clone();
    target.calls = vec![Call::new(18., 31980., 32000.), Call::new(17., 32010., 0.)];
    let runs = Arc::new(vec![Arc::new(target)]);
    for reverse in [false, true] {
        let dir = if reverse { 1. } else { -1. };
        let (_, c) = departure_course(&db, "Kc", 17, dir, None, None);
        let rows = free_trains(&runs, &c.line, dir, 17, &c.track, reverse);
        let calls = &rows[0].calls;
        let (arrival, _) = actual(calls, 1);
        assert!(arrival > calls[1].arr && arrival < 32200.);
        let berth = c.on_the_way(calls[1].station, reverse);
        let player = if reverse { (calls[0].station + berth) / 2. } else { berth + 260. };
        let tables = [FreeDay::new(&c, &runs, 17), FreeDay::default()];
        let mut scene = Traffic::new(&c, player, 0., Some(tables));
        let mut gauge = Gauge::default();
        let start = calls[0].dep - 5.;
        for tick in 0..=((arrival + 2. - start) / H).ceil() as i32 {
            let elapsed = f64::from(tick) * H;
            let now = start + elapsed;
            scene.update(&c, None, player, elapsed, Some(MONDAY + now), None);
            let body = Body::sample(&scene, player, reverse, "K5024").unwrap_or_else(|| panic!("lost at {now} rev={reverse}"));
            assert_eq!(body.id, "K5024");
            let shown = if reverse { &scene.other } else { &scene.same[0].1 };
            gauge.shown(shown, now);
            if now == calls[1].arr {
                assert!(body.speed > 0. && (body.at - berth).abs() > 100., "premature hold");
            }
            if now >= arrival {
                assert!(body.speed.abs() < ROUND && (body.at - berth).abs() < ROUND, "lost berth at {now}");
            }
        }
        gauge.check(&format!("source=late_terminal reverse={reverse} raw=32010 actual={arrival}"), PULL, BRAKE);
    }
}

/// Survey every published stop-to-stop budget (including intervening
/// passes). A triangular/trapezoidal speed profile gives a lower bound
/// even before jerk, grade, and local speed restrictions are considered.
/// Sample the longest row, the one with most passes and the one with
/// least slack on the actual scene sampler. The driver's local limits are
/// informative only on a guest road with its own track and restrictions.
fn survey(c: &Course, runs: &Runs, origin: usize, day: f64, reverse: bool) {
    let rows = free_trains(runs, &c.line, c.dir, origin, &c.track, reverse);
    let mut selected = BTreeSet::new();
    let mut shortest = f64::INFINITY;
    let mut worst = None;
    let (mut legs, mut short) = (0, 0);
    // Keep the regression independent of the planner's chosen limits.
    let (pull, brake) = match c.line.code.as_str() {
        "Ko" | "KoS" => (2.5 / 3.6, 3. / 3.6),
        _ => (PULL, BRAKE),
    };
    let reciprocal = pull.recip() + brake.recip();
    for (i, row) in rows.iter().enumerate() {
        let mut stops = row.calls.iter().enumerate().filter(|(i, p)| *i == 0 || p.arr > 0.).map(|(_, p)| p);
        let Some(mut from) = stops.next() else { continue };
        for to in stops {
            let d = (to.station - from.station).abs();
            let peak = (2. * d / reciprocal).sqrt().min(c.line.max / 3.6);
            if peak > 0. {
                let minimum = d / peak + peak * reciprocal / 2.;
                let slack = to.arr - from.dep - minimum;
                legs += 1;
                short += usize::from(slack < -ROUND);
                if slack < shortest {
                    shortest = slack;
                    worst = Some((i, from.dep));
                }
            }
            from = to;
        }
    }
    selected.extend(worst.map(|w| w.0));
    selected.extend(rows.iter().enumerate().max_by_key(|(_, r)| r.calls.len()).map(|q| q.0));
    selected.extend(rows.iter().enumerate().max_by_key(|(_, r)| r.calls.iter().skip(1).filter(|p| p.arr == 0.).count()).map(|q| q.0));
    let label = format!("line={} dir={} day={day} reverse={reverse}", c.line.code, c.dir);
    eprintln!("BUDGET {label} rows={} legs={legs} short={short} min_slack_s={shortest:.3} worst={:?}",
        rows.len(), worst.map(|(i, t)| (&rows[i].number, t)));
    assert!(!selected.is_empty(), "no coverage {label}");
    let roads = continuation::Branches::new(c, runs, &rows, day, reverse);
    for i in selected {
        let row = &rows[i];
        let begin = actual(&row.calls, 0).0;
        let (a, b) = actual(&row.calls, row.calls.len() - 1);
        let end = a.max(b);
        let mut gauge = Gauge::default();
        let mut excess = 0_f64;
        let (mut passes, mut delayed, mut lag) = (0, 0, 0_f64);
        for (j, p) in row.calls.iter().enumerate() {
            let pass = j > 0 && p.arr == 0.;
            passes += usize::from(pass);
            let (arrive, leave) = actual(&row.calls, j);
            let delay = if p.arr > 0. { arrive - p.arr } else { leave - p.dep };
            delayed += usize::from(delay > ROUND);
            lag = lag.max(delay);
            let middle = row.calls.get(j + 1).map_or(0., |q| (p.dep + if q.arr > 0. { q.arr } else { q.dep }) / 2.);
            let mut windows = [p.arr, p.dep, middle, arrive, leave];
            windows.sort_by(f64::total_cmp);
            for (k, &t) in windows.iter().enumerate() {
                if t <= 0. || k > 0 && t == windows[k - 1] { continue; }
                gauge.previous = None;
                gauge.accel = None;
                for tick in -2..=2 {
                    let now = t + f64::from(tick) * H;
                    if now < begin || now > end { continue; }
                    let sample = roads.sample(c, i, &row.calls, now, reverse);
                    let Some((q, _)) = sample else {
                        assert!(now == end && pass, "{label} {} missing at {now}", row.number);
                        continue;
                    };
                    assert!(q.at.is_finite() && (q.dwell <= 0. || q.v.abs() < ROUND));
                    gauge.measure(q.v);
                    excess = excess.max(q.v * 3.6 - c.limit(q.at));
                }
            }
        }
        let description = format!("{label} run={} passes={passes} delayed={delayed} peak_delay_s={lag:.3} driver_limit_excess_kmh={excess:.3}", row.number);
        gauge.check(&description, pull, brake);
        assert!(gauge.speed <= c.line.max / 3.6 + ROUND, "{description} line maximum exceeded");
    }
}

fn scheduled(keys: &[&str]) {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    for &key in keys {
        let n = net.iter().find(|l| l.code == key).unwrap().stops.len();
        for dir in [1., -1.] {
            let origin = if dir > 0. || key == "K2" { 0 } else { n - 1 };
            let (_, c) = departure_course(&db, key, origin, dir, None, None);
            for day in [0., 1.] {
                let runs = read_runs(&read(&runs_file(key, day)).unwrap(), key).unwrap();
                for reverse in [false, true] {
                    survey(&c, &runs, origin, day, reverse);
                }
            }
        }
    }
}

#[test]
#[ignore = "two days, both directions, projected timetables"]
fn budget_01_gyeongui() {
    scheduled(&["Kc"]);
}
#[test]
#[ignore = "two days, both directions, projected timetables"]
fn budget_02_line_one() {
    scheduled(&["K1", "K1S", "K1D", "K1G"]);
}
#[test]
#[ignore = "two days, both directions, projected timetables"]
fn budget_03_circle() {
    scheduled(&["K2", "K2S", "K2D"]);
}
#[test]
#[ignore = "two days, both directions, projected timetables"]
fn budget_04_numbered() {
    scheduled(&["K3", "K4", "K5", "K5M", "K6", "K7", "K8", "K9", "K9X"]);
}
#[test]
#[ignore = "two days, both directions, projected timetables"]
fn budget_05_suburban() {
    scheduled(&["Ka", "Kb", "KcS", "KcN", "Kd", "Ke", "Kf", "KfG"]);
}
#[test]
#[ignore = "two days, both directions, projected timetables"]
fn budget_06_regional() {
    scheduled(&["Kg", "Kh", "Ki", "Kl", "Kn", "Ko", "KoS"]);
}

fn local_at_gayang() -> (Journey, Arc<Course>) {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let runs = read_runs(&read(&runs_file("K9", 0.)).unwrap(), "K9").unwrap();
    let runs = Arc::new(runs.iter().filter(|r| matches!(r.number.as_str(), "C9012" | "E9504" | "E9508")).cloned().collect());
    let ride = departures(&runs, "K9", 6, 1., 0.).into_iter().find(|b| b.run.number == "C9012").unwrap();
    departure_course(&db, "K9", 6, 1., Some(&ride), None)
}

#[test]
#[ignore = "CPU course, line 9 passing loop"]
fn overtake_calls_at_gayang_and_runs_through_songpanaru() {
    let (plan, c) = local_at_gayang();
    let service = plan.service.as_deref().unwrap();
    let mut scene = Traffic::new(&c, 0., 0., None);
    for (station, number, stops) in [(6, "E9504", true), (33, "E9508", false)] {
        let p = &service.times[&station];
        assert_eq!(p.other.as_deref(), Some(number));
        let row = service.signal_trains.as_ref().unwrap().iter().find(|t| t.number == number).unwrap();
        let call = row.calls.iter().position(|q| Some(q.dep) == p.leave).unwrap();
        let (from, to) = actual(&row.calls, call);
        assert_eq!(to > from, stops);
        let player = c.stations.iter().find(|s| s.i == station).unwrap().berth;
        let mut gauge = Gauge::default();
        for tick in -32..=(((to - from) / H).ceil() as i32 + 32) {
            let time = from + f64::from(tick) * H;
            scene.update(&c, Some(service), player, time - service.start, None, None);
            gauge.shown(&scene.passing, time);
            let scheduled = counterpart(&row.calls, time, false).unwrap();
            assert!((scheduled.v - scene.passing.motion.speed / 3.6).abs() < ROUND);
            let stopped = stops && (from..=to).contains(&time);
            if stopped || !stops || time < from - H || time > to + H {
                assert_eq!(scene.passing.motion.speed.abs() < ROUND, stopped, "{number} {time}");
            }
        }
        assert_eq!(gauge.opened, stops);
        gauge.check(&format!("source=overtake line=K9 run={number}"), PULL, BRAKE);
    }
}

/// Sample the signal-controlled train at the display cadence. Print both
/// readings before enforcing the same limits used for a scheduled departure.
#[test]
#[ignore = "diagnostic for the independent Signals controller"]
fn signal_controller_departure_diagnostic() {
    let (plan, c) = local_at_gayang();
    let service = plan.service.as_deref().unwrap();
    let (id, row) = service.signal_trains.as_ref().unwrap().iter().enumerate().find(|(_, t)| t.number == "E9504").unwrap();
    let player = c.stations.iter().find(|s| s.i == 6).unwrap().berth;
    let call = row.calls.iter().position(|p| Some(p.dep) == service.times[&6].leave).unwrap();
    let departure = actual(&row.calls, call).1;
    let start = departure - 8.;
    let mut signals = Signals::new(&c, &plan, c.stations.len() - 1, [player, 0.], start, MONDAY).unwrap();
    let mut scene = Traffic::new(&c, player, start - service.start, None);
    let mut gauge = Gauge::default();
    for tick in 0..=16 * 8 {
        let now = start + f64::from(tick) * H;
        signals.step(&c, now, player, 0.);
        scene.update(&c, Some(service), player, now - service.start, None, Some(&signals));
        let train = signals.trains(now).find(|t| t.id == id).expect("lost E9504 signal row");
        let shown = &scene.same.iter().find(|(i, _)| *i == id).expect("lost E9504 car").1;
        assert!((shown.motion.speed / 3.6 - train.v).abs() < ROUND);
        if now <= departure {
            assert!(train.v.abs() < ROUND, "E9504 moved before departure at {now}");
        }
        gauge.shown(shown, now);
    }
    let label = "diagnostic=signals line=K9 run=E9504";
    gauge.report(label);
    eprintln!("SIGNALS_EXCESS pull={:.6} jerk={:.6}", (gauge.pull - PULL).max(0.), (gauge.jerk - JERK).max(0.));
    gauge.check_limits(label, PULL, BRAKE);
    assert_eq!(gauge.samples, 129);
    assert!(gauge.opened && gauge.door == 0. && gauge.previous.is_some_and(|v| v > 0.));
}

#[test]
#[ignore = "CPU course, Yongin headways"]
fn interval_first_train_stops_and_restarts() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let (_, c) = departure_course(&db, "Kk", 0, 1., None, None);
    let player = c.stations[c.stations.len() - 2].meets;
    let start = MONDAY + 86400. + headways::departures("Kk", 0, false, 0., 30000.)[0] - 4.;
    let mut scene = Traffic::new(&c, 0., 0., None);
    let mut trip = Gauge::default();
    let mut stop = Gauge::default();
    for tick in 0..=300 * 8 {
        let t = f64::from(tick) * H;
        scene.update(&c, None, player, t, Some(start + t), None);
        let (_, at, v) = scene.interval_runs().find(|(id, ..)| *id == 0).expect("missing first train");
        trip.measure(v);
        if (at - player).abs() < 40. {
            assert_eq!(scene.trajectory, Some(0));
            assert!((scene.other.motion.speed / 3.6 - v).abs() < ROUND);
            stop.shown(&scene.other, t);
            if stop.opened && v > 1. { break; }
        }
    }
    trip.check("source=interval line=Kk", 0.82, 0.82);
    stop.check("source=interval_visible line=Kk", 0.82, 0.82);
    assert!(stop.opened && stop.pull > 0. && stop.brake > 0.);
}

/// Measure the curve from signed displacements. The map's reported
/// pace is checked separately, including both extensions beyond the data.
fn intercity_profile(key: &str, path: &crate::seoul::intercity_schedule::Path) {
    use crate::seoul::intercity_schedule::{IntercityClock, intercity_position, position_on_day, standing};
    use crate::scene::intercity::opening;
    let calls = &path.calls;
    let dir = path.forward;
    let limits = path.kind.limits();
    let day = i64::from(path.days.0.trailing_zeros());
    let mut gauge = Gauge::default();
    let mut previous: Option<(f64, f64)> = None;
    let start = calls[0].time - 80.;
    let finish = calls.last().unwrap().time + 80.;
    let delay = path.delay();
    assert!((0. ..86400.).contains(&delay));
    let mut crossed = BTreeSet::new();
    for tick in 0..=(((finish + delay - start) / H).ceil() as i32 + 1) {
        let t = start + f64::from(tick) * H;
        let clock = IntercityClock { day: day + (t / 86400.).floor() as i64, time: t.rem_euclid(86400.) };
        let Some(at) = position_on_day(calls, dir, path.days, clock) else {
            assert!(t >= finish - ROUND, "{} missing at {t}", path.number);
            break;
        };
        assert!((intercity_position(calls, dir, t).unwrap() - at).abs() < ROUND);
        let v = calls.pace(path.days, clock).unwrap();
        let door = standing(calls, path.days, clock).map_or(0., opening);
        if door > 0. || gauge.door > 0. {
            assert!(v.abs() < ROUND, "{} doors at {t} v={v}", path.number);
        }
        gauge.door = door;
        gauge.opened |= door > 0.;
        if let Some((x, old)) = previous {
            let dx = (at - x) * dir;
            gauge.measure(dx / H);
            let residual = (dx - (old + v) * H / 2.).abs();
            assert!(residual <= JERK * H.powi(3) / 12. + ROUND, "{} at {t} residual={residual}", path.number);
            for (i, p) in calls.iter().enumerate() {
                if p.pass && (p.at - x) * dir >= 0. && (at - p.at) * dir >= 0. {
                    assert!(old > 0. && v > 0. && door == 0., "{} pass at {t}", path.number);
                    crossed.insert(i);
                }
            }
        }
        previous = Some((at, v));
    }
    let label = format!("line={key} run={} kind={:?} dir={dir} passes={} delay_s={delay:.3}",
        path.number, path.kind, crossed.len());
    gauge.check(&label, limits.accel, limits.brake);
    assert!(gauge.speed <= limits.vmax + ROUND, "{label} top speed exceeded");
    assert_eq!(gauge.opened, calls.iter().any(|p| !p.pass), "{label} doors");
    assert_eq!(crossed.len(), calls.iter().filter(|p| p.pass).count(), "{label} uncovered pass");
}

/// Measure one complete path per class and direction. Prefer the path with
/// the largest time deficit, then the one with the most published calls.
fn intercity_sample(key: &str, kinds: &[crate::seoul::intercity_schedule::IntercityKind]) {
    use crate::seoul::intercity_schedule::{ROWS, intercity_paths};
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let (_, c) = departure_course(&db, key, 0, 1., None, None);
    let paths = intercity_paths(&c, &ROWS, None);
    for &kind in kinds {
        for dir in [-1., 1.] {
            let rows = paths.iter().filter(|p| p.kind == kind && p.forward == dir);
            let total = rows.clone().count();
            let late = rows.clone().filter(|p| p.delay() > ROUND).count();
            let path = rows.max_by(|a, b| a.delay().total_cmp(&b.delay()).then(a.calls.len().cmp(&b.calls.len())))
                .unwrap_or_else(|| panic!("no {key} {kind:?} dir={dir}"));
            eprintln!("IC_BUDGET line={key} kind={kind:?} dir={dir} total={total} late={late}");
            intercity_profile(key, path);
        }
    }
}

#[test]
#[ignore = "CPU course, Gyeongbu timetable"]
fn intercity_mainline() {
    use crate::seoul::intercity_schedule::IntercityKind::*;
    intercity_sample("K1S", &[Ktx, Sancheon, Cheongryong, Mugunghwa, Itx, Maeum]);
}

#[test]
#[ignore = "CPU course, Jungang timetable"]
fn intercity_jungang() {
    use crate::seoul::intercity_schedule::IntercityKind::*;
    intercity_sample("Kc", &[Eum, Cheongchun]);
}

#[test]
#[ignore = "CPU course, Suseo timetable"]
fn intercity_suseo() {
    use crate::seoul::intercity_schedule::IntercityKind;
    intercity_sample("KoS", &[IntercityKind::Srt]);
}

#[test]
#[ignore = "CPU course with actual cars and doors at midnight"]
fn intercity_suwon_at_midnight() {
    use crate::scene::intercity::{IntercityTraffic, IntercityKind};
    use crate::seoul::intercity_schedule::tests::state;
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let (plan, c) = departure_course(&db, "K1S", 0, 1., None, None);
    let suwon = c.stations.iter().find(|s| s.stop.name == "수원").unwrap().d;
    let mut traffic = IntercityTraffic::new(&c).unwrap();
    let mut gauge = Gauge::default();
    let mut previous: Option<f64> = None;
    for tick in -8..=51 * 8 {
        let t = 86400. + f64::from(tick) * H;
        let sim = state(&c, &plan, t - 32400., suwon);
        traffic.update(&sim, &[], None);
        let mut candidates = traffic.trains().iter().filter_map(|train| {
            let (path, at) = traffic.run(train.id)?;
            (path.number == "1506").then_some((train, path, at))
        });
        let (train, path, at) = candidates.next().unwrap_or_else(|| panic!("1506 missing at {t}"));
        assert!(candidates.next().is_none() && !train.cars.is_empty());
        assert_eq!(train.kind, IntercityKind::Maeum);
        let door = train.doors[0].max(train.doors[1]);
        assert_eq!(train.opened().is_some(), door > 0.);
        if let Some(x) = previous {
            let dx = (at - x) * path.forward;
            if door > 0. || gauge.door > 0. {
                assert!(dx.abs() < ROUND && (at - suwon).abs() < ROUND, "1506 moved at {t}");
            }
            gauge.measure(dx / H);
        }
        gauge.opened |= door > 0.;
        gauge.door = door;
        previous = Some(at);
    }
    let limits = IntercityKind::Maeum.limits();
    gauge.check("source=visible_intercity line=K1S run=1506", limits.accel, limits.brake);
    assert!(gauge.opened && gauge.pull > 0. && gauge.brake > 0.);
}
