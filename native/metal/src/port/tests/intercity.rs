//! Compares intercity traffic with the web. Recorded and run like
//! `operations.rs`: `PORT_OPERATIONS=<dir> cargo test -p seoul-port --test intercity`.
use seoul_port::{
    course::{Course, Tracks},
    lines::{Journey, Line},
    scene::intercity::{IntercityKind, IntercityTraffic, ROWS, TrainId, intercity_clock, intercity_paths, intercity_position},
    seoul::{
        drive_state::DriveState,
        service::{Call, Service},
    },
};
use serde_json::Value;
use std::{collections::HashMap, sync::Arc};
use web::*;

mod web;

fn kind_name(kind: IntercityKind) -> &'static str {
    match kind {
        IntercityKind::Ktx => "ktx",
        IntercityKind::Sancheon => "sancheon",
        IntercityKind::Eum => "eum",
        IntercityKind::Cheongryong => "cheongryong",
        IntercityKind::Mugunghwa => "mugunghwa",
        IntercityKind::Itx => "itx",
    }
}
fn state<'a>(course: &'a Course, plan: &'a Journey, elapsed: f64, position: f64) -> DriveState<'a> {
    DriveState {
        course,
        plan,
        calls: &[],
        current: 0,
        target: 1,
        last: course.stations.len() - 1,
        position,
        speed: 0.,
        elapsed,
        environment_start: 0.,
        stopped: false,
        driving: true,
        ato: false,
        derail_risk: 0.,
        terminal_signal: None,
    }
}
struct Route {
    raw: Value,
    name: String,
    line: Arc<Line>,
    dir: f64,
}
impl Route {
    fn course(&self, service: Option<Arc<Service>>) -> Course {
        let mut track = track(&self.raw["track"]);
        track.service = service;
        let track = Arc::new(track);
        let tracks: Tracks = HashMap::from([(self.line.code.clone(), [track.clone(), track])]);
        Course::new(&self.line, self.dir, &tracks)
    }
    fn plan(&self, service: Option<Arc<Service>>) -> Journey {
        Journey { service, line: self.line.clone(), start: 0, dir: self.dir, stop_indices: None, train: None }
    }
}
fn routes() -> Vec<Route> {
    let Some(dir) = folder() else { return vec![] };
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.retain(|p| {
        let name = p.file_name().unwrap().to_str().unwrap();
        name.starts_with("intercity-") && (name.ends_with("-up.json") || name.ends_with("-down.json"))
    });
    files.sort();
    let read = |file| {
        let raw = load(file);
        let line = Arc::new(line(&raw["line"]));
        Route { name: format!("{} {}", line.code, raw["dir"]), dir: num(&raw["dir"]), line, raw }
    };
    files.into_iter().map(read).collect()
}

#[test]
fn calendar_days_match() {
    let Some(route) = routes().pop() else { return };
    let course = route.course(None);
    for row in load(folder().unwrap().join("intercity-clocks.json")).as_array().unwrap() {
        let plan = route.plan(maybe(&row[0]).map(|day| Arc::new(Service { day: Some(day), ..Default::default() })));
        let clock = intercity_clock(&DriveState { environment_start: num(&row[2]), ..state(&course, &plan, num(&row[1]), 0.) });
        assert_eq!(clock.day as f64, num(&row[3]), "{row}");
        same(clock.time, &row[4], "time");
    }
}

#[test]
fn timetable_paths_match() {
    for route in routes() {
        let course = route.course(None);
        // `gwangmyeongLayout`: the platforms are centred before the shuttle's marker.
        let station = course.stations.iter().find(|s| s.stop.name == "광명").filter(|_| course.line.code == "K1G");
        let center = station.map(|s| s.d + if course.dir == 1. { -65. } else { -56.6 });
        let paths = intercity_paths(&course, &ROWS, center);
        let web = route.raw["paths"].as_array().unwrap();
        assert_eq!(paths.len(), web.len(), "{}", route.name);
        for (p, w) in paths.iter().zip(web) {
            let what = format!("{} {}", route.name, p.number);
            assert_eq!((p.number, kind_name(p.kind)), (w[0].as_str().unwrap(), w[1].as_str().unwrap()), "{what}");
            let days: String = (1..=7).filter(|d| p.days.0 >> d & 1 == 1).map(|d| d.to_string()).collect();
            assert_eq!(days, w[2], "{what}");
            assert_eq!((p.forward, p.via_gm, p.stop_gm), (num(&w[3]), w[4] == true, w[5] == true), "{what}");
            assert_eq!(p.calls.len(), w[6].as_array().unwrap().len(), "{what}");
            for (q, w) in p.calls.iter().zip(w[6].as_array().unwrap()) {
                same(q.at, &w[0], &what);
                same(q.time, &w[1], &what);
                assert_eq!(q.pass, w[2] == true, "{what}");
            }
        }
        for (p, rows) in paths.iter().zip(route.raw["positions"].as_array().unwrap()) {
            for row in rows.as_array().unwrap() {
                let at = intercity_position(&p.calls, p.forward, num(&row[0]));
                assert_eq!(at.map(|v| v + 0.), maybe(&row[1]), "{} {} at {}", route.name, p.number, row[0]);
            }
        }
    }
}

#[test]
fn visible_trains_match() {
    for route in routes() {
        let (mut trains, mut cars) = (0, 0);
        for (r, run) in route.raw["runs"].as_array().unwrap().iter().enumerate() {
            let s = &run["service"];
            let service = Arc::new(Service {
                start: num(&s["start"]),
                day: maybe(&s["day"]),
                times: list(&s["times"], |e| (text(&e[0]).parse().unwrap(), Call::from(e[1].as_array().unwrap().clone()))).into_iter().collect(),
                ..Default::default()
            });
            let course = route.course(Some(service.clone()));
            let plan = route.plan(Some(service));
            let mut traffic = IntercityTraffic::new(&course);
            for (k, tick) in run["ticks"].as_array().unwrap().iter().enumerate() {
                let what = format!("{} run {r} tick {k}", route.name);
                let web = tick[3].as_array().unwrap();
                let Some(traffic) = &mut traffic else {
                    assert!(web.is_empty(), "{what}");
                    continue;
                };
                traffic.update(&state(&course, &plan, num(&tick[0]), num(&tick[1])), &list(&tick[2], nums));
                assert_eq!(traffic.trains().len(), web.len(), "{what}");
                for (train, w) in traffic.trains().iter().zip(web) {
                    let id = match train.id {
                        TrainId::Road(i) => ("road", i),
                        TrainId::Flyover(i) => ("flyover", i),
                    };
                    assert_eq!(id, (w[0].as_str().unwrap(), index(&w[1])), "{what}");
                    assert_eq!(kind_name(train.kind), w[2], "{what}");
                    let poses = w[3].as_array().unwrap();
                    assert_eq!(train.cars.len(), poses.len(), "{what}");
                    for (car, w) in train.cars.iter().zip(poses) {
                        assert_eq!(car.car, index(&w[0]), "{what}");
                        for (i, v) in car.position.into_iter().chain(car.rotation).enumerate() {
                            same(v, &w[i + 1], &what);
                        }
                        cars += 1;
                    }
                    trains += 1;
                }
            }
        }
        println!("{}: {trains} trains, {cars} cars", route.name);
    }
}
