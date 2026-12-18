//! Compares the operating modules with the web on recorded trips.
//!
//! ```sh
//! node scripts/port/operations.mjs <seoul_math.wasm> <dir>
//! PORT_OPERATIONS=<dir> cargo test --release -p seoul-port --test operations
//! ```
use seoul_port::{
    course::{Course, Tracks},
    lines::{Journey, Line, Network, Stop, Vehicle},
    seoul::{
        brake_blend::BrakeBlend,
        branches::branch_options,
        calendar::service_clock,
        dispatch::Dispatch,
        drive_guide::{ChangeKind, DriveGuide},
        drive_state::{DriveState, TerminalSignal},
        service::{Call, Service, read_runs, runs_file},
        terminal::terminal_system,
    },
};
use serde_json::Value;
use std::{collections::HashMap, path::PathBuf, sync::Arc};
use web::*;

mod web;

fn journey(trip: &Value, line: &Arc<Line>) -> Journey {
    let v = &trip["plan"];
    let t = &v["train"];
    let s = &v["service"];
    let service = s.is_object().then(|| {
        let runs = s["runs"].as_bool().map(|_| read_runs(&data(&runs_file(&line.code, num(&trip["day"]))), &line.code).unwrap());
        Arc::new(Service {
            start: num(&s["start"]),
            day: maybe(&s["day"]),
            times: list(&s["times"], |e| (text(&e[0]).parse().unwrap(), Call::from(e[1].as_array().unwrap().clone()))).into_iter().collect(),
            pass_times: s["passTimes"].is_array().then(|| list(&s["passTimes"], |e| (text(&e[0]).parse().unwrap(), num(&e[1]))).into_iter().collect()),
            runs,
            ..Default::default()
        })
    });
    Journey {
        service,
        line: line.clone(),
        start: index(&v["start"]),
        dir: num(&v["dir"]),
        stop_indices: None,
        train: t.is_object().then(|| Vehicle { number: text(&t["number"]), ..Default::default() }),
    }
}
struct Trip {
    raw: Value,
    name: String,
    course: Course,
    plan: Journey,
    calls: Vec<usize>,
}
fn trips() -> impl Iterator<Item = Trip> {
    let mut files: Vec<PathBuf> =
        folder().map_or(vec![], |dir| std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect());
    files.retain(|p| p.file_name().unwrap().to_str().unwrap().starts_with("trip-"));
    files.sort();
    files.into_iter().map(|file| {
        let raw = load(file);
        let line = Arc::new(line(&raw["line"]));
        let plan = journey(&raw, &line);
        let mut track = track(&raw["track"]);
        track.service = plan.service.clone();
        let track = Arc::new(track);
        let tracks: Tracks = HashMap::from([(line.code.clone(), [track.clone(), track])]);
        let course = Course::new(&line, plan.dir, &tracks);
        let name = format!("{} {} {}", line.code, plan.dir, text(&raw["way"]));
        let calls = list(&raw["calls"], index);
        Trip { raw, name, course, plan, calls }
    })
}
impl Trip {
    /// The state after a recorded tick.
    fn state(&self, tick: &Value) -> DriveState<'_> {
        let v = &tick["sim"];
        DriveState {
            course: &self.course,
            plan: &self.plan,
            calls: &self.calls,
            last: index(&self.raw["last"]),
            environment_start: num(&self.raw["environmentStart"]),
            position: num(&v[0]),
            speed: num(&v[1]),
            elapsed: num(&v[2]),
            current: index(&v[3]),
            target: index(&v[4]),
            stopped: v[5] == true,
            driving: v[6] == true,
            ato: v[7] == true,
            derail_risk: num(&v[8]),
            terminal_signal: signal(&v[9][0]).map(|system| TerminalSignal { system, limit: num(&v[9][1]), braking: v[9][2] == true }),
        }
    }
    fn ticks(&self) -> &[Value] {
        self.raw["ticks"].as_array().unwrap()
    }
}

#[test]
fn cab_display_follows_the_timetable() {
    for trip in trips() {
        if trip.ticks().first().is_none_or(|t| t["cab"].is_null()) {
            continue;
        }
        let net = load(folder().unwrap().join("branches.json"));
        let names = net["net"].as_array().unwrap().iter().find(|l| l[0] == trip.plan.line.code.as_str()).unwrap();
        let network = Line { stops: list(&names[1], |n| Stop { name: text(n), ..Default::default() }), ..Default::default() };
        let state = trip.state(&trip.ticks()[0]);
        let mut dispatch = Dispatch::new(&state, &network);
        if Dispatch::needs_runs(&state) {
            let code = &trip.plan.line.code;
            dispatch.load([0., 1.].map(|day| read_runs(&data(&runs_file(code, day)), code).ok()));
        }
        let mut most = 0;
        for (k, tick) in trip.ticks().iter().enumerate() {
            let d = dispatch.update(&trip.state(tick));
            let (web, what) = (&tick["cab"], format!("{} tick {k}", trip.name));
            same(d.position, &web[0], &what);
            same(d.marker_dir, &web[1], &what);
            assert_eq!(d.call_index.map_or(-1., |i| i as f64), num(&web[2]), "{what}");
            assert_eq!(d.ato, web[3] == true, "{what}");
            same(d.now, &web[4], &what);
            assert_eq!(d.stopped, web[5] == true, "{what}");
            assert_eq!(d.delay_seconds, maybe(&web[6]), "{what}");
            assert_eq!(d.others.len(), index(&web[7]), "{what}");
            most = most.max(d.others.len());
            for (o, web) in d.others.iter().zip(tick["others"].as_array().into_iter().flatten()) {
                assert_eq!(o.run.number, web[0], "{what}");
                same(o.position, &web[1], &what);
                assert_eq!(o.run.dir, num(&web[2]), "{what}");
                assert_eq!(o.stopped, web[3] == true, "{what}");
            }
            if let Some(fixed) = tick["fixed"].as_array() {
                assert_eq!(d.stations, list(&fixed[0], text), "{what}");
                let calls = list(&fixed[1], |c| (text(&c[0]), num(&c[1]), num(&c[2])));
                assert_eq!(d.calls.iter().map(|c| (c.name.clone(), c.arrival, c.departure)).collect::<Vec<_>>(), calls, "{what}");
                assert_eq!(d.number, fixed[2], "{what}");
                assert_eq!(d.itinerary, list(&fixed[3], text), "{what}");
            }
        }
        println!("{}: {} ticks, up to {most} other trains", trip.name, trip.ticks().len());
    }
}

#[test]
fn drive_guide_reads_the_same() {
    for trip in trips() {
        let mut guide = DriveGuide::new(&trip.state(&trip.ticks()[0]));
        let (mut passes, mut slows) = (0, 0);
        for (k, tick) in trip.ticks().iter().enumerate() {
            let read = guide.read(&trip.state(tick), num(&tick["now"]));
            let (web, what) = (&tick["guide"], format!("{} tick {k}", trip.name));
            same(read.limit, &web[0], &what);
            same(read.risk, &web[1], &what);
            assert_eq!(read.pass.is_some(), web[2].is_array(), "{what}");
            if let Some(pass) = read.pass {
                passes += 1;
                assert_eq!(trip.course.stations[pass.station].stop.name, web[2][0], "{what}");
                same(pass.distance, &web[2][1], &what);
                same(pass.time, &web[2][2], &what);
                assert_eq!(pass.basis.label(), web[2][3], "{what}");
            }
            assert_eq!(read.next.is_some(), web[3].is_array(), "{what}");
            if let Some(next) = read.next {
                let kind = match next.kind {
                    ChangeKind::Line => "line",
                    ChangeKind::Curve => "curve",
                    ChangeKind::Stop => "stop",
                };
                assert_eq!(kind, web[3][0], "{what}");
                same(next.limit, &web[3][1], &what);
                same(next.distance, &web[3][2], &what);
                assert_eq!(next.decelerate, web[3][3] == true, "{what}");
                slows += next.decelerate as usize;
            }
        }
        println!("{}: {passes} passes, {slows} decelerations", trip.name);
    }
}

#[test]
fn brakes_blend_the_same() {
    for trip in trips() {
        let mut brakes = BrakeBlend::new(&trip.plan.line.train);
        assert_eq!(brakes.cars.iter().map(|c| c.motor).collect::<Vec<_>>(), list(&trip.raw["formation"], |m| *m == true));
        let mut checked = 0;
        for (k, tick) in trip.ticks().iter().enumerate() {
            for call in tick["brakes"].as_array().unwrap() {
                let what = format!("{} tick {k}", trip.name);
                brakes.cut_out = call[0] == true;
                brakes.update(num(&call[1]), num(&call[2]), num(&call[3]), call[4] == true, call[5] == true);
                let [a, b] = [brakes.cars[0], brakes.cars[1]];
                for (i, v) in [brakes.regen, brakes.air, a.bc, a.mr, b.bc, b.mr, b.regen].into_iter().enumerate() {
                    same(v, &call[6 + i], &what);
                }
                checked += 1;
            }
        }
        println!("{}: {checked} updates", trip.name);
    }
}

#[test]
fn terminal_protection_is_at_the_same_platforms() {
    for trip in trips() {
        assert_eq!(terminal_system(&trip.course), signal(&trip.raw["system"]), "{}", trip.name);
    }
}

#[test]
fn service_days_match() {
    let Some(dir) = folder() else { return };
    for row in load(dir.join("clocks.json")).as_array().unwrap() {
        let clock = service_clock(num(&row[0]));
        assert_eq!((clock.now, clock.day as f64), (num(&row[1]), num(&row[2])), "{row}");
    }
}

#[test]
fn branches_match_at_every_station() {
    let Some(dir) = folder() else { return };
    let file = load(dir.join("branches.json"));
    let net: Network = list(&file["net"], |l| {
        Arc::new(Line { code: text(&l[0]), stops: list(&l[1], |n| Stop { name: text(n), ..Default::default() }), ..Default::default() })
    });
    let mut found = 0;
    for row in file["options"].as_array().unwrap() {
        let options = branch_options(&net, row[0].as_str().unwrap(), row[1].as_str().unwrap(), num(&row[2]));
        let ours: Vec<_> = options.into_iter().map(|b| (b.key, b.index, b.dir, b.junction, b.destination)).collect();
        let web = list(&row[3], |b| (text(&b[0]), index(&b[1]), num(&b[2]), text(&b[3]), text(&b[4])));
        assert_eq!(ours, web, "{row}");
        found += web.len();
    }
    assert!(found > 0);
    println!("{found} branches");
}
