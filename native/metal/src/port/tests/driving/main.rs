//! 운전 조작과 운행 규칙의 시험. 웹판의 같은 이름 시험을 옮긴 것이다.
//! 웹의 결과와 견주는 시험과 달리, 규칙 자체를 확인한다.
mod adaptive;
mod ahead;
mod announcing;
mod asking;
mod ato;
mod brakes;
mod calendar;
mod changeover;
mod checks;
mod circle;
mod dispatch;
mod ends;
mod express;
mod flying;
mod gtx;
mod guide;
mod junctions;
mod keys;
mod lamps;
mod moving;
mod overtaking;
mod passing;
mod points;
mod radio;
mod response;
mod reverser;
mod route;
mod saved;
mod signals;
mod timetable;
mod timing;
mod walking;
mod wet;
mod wreck;

use seoul_port::course::Course;
use seoul_port::lines::{Journey, Line, Network};
use seoul_port::seoul::network::{Database, departure, seoul_network};
use seoul_port::seoul::service::{Booking, Run, Runs, Service, read_runs, runs_file};
use seoul_port::simulation::{EventName, Mode, Phase, Simulation};
use std::path::Path;
use std::sync::{Arc, LazyLock};

pub static DB: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&data("seoul.json")).unwrap());
pub static NETWORK: LazyLock<Network> = LazyLock::new(|| seoul_network(&DB));

fn data(name: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/data").join(name)).unwrap()
}
pub fn line(key: &str) -> &'static Arc<Line> {
    NETWORK.iter().find(|l| l.code == key).unwrap()
}
pub fn stop(key: &str, name: &str) -> usize {
    line(key).stops.iter().position(|s| s.name == name).unwrap_or_else(|| panic!("{key} {name}"))
}
/// The runs of a day which a train on this line sees.
pub fn runs(key: &str, day: f64) -> Runs {
    read_runs(&data(&runs_file(key, day)), key).unwrap()
}
/// Every run in the file of a day.
pub fn all_runs(key: &str, day: f64) -> Vec<Run> {
    let file = data(&runs_file(key, day));
    serde_json::from_reader(flate2::read::GzDecoder::new(file.as_slice())).unwrap()
}
pub fn board(key: &str, index: usize, dir: f64, booking: Option<&Booking>, mode: Mode) -> Simulation {
    let (plan, tracks) = departure(&DB, key, index, dir, booking, None);
    Simulation::new(Arc::new(Course::new(&plan.line, dir, &tracks)), Arc::new(plan), mode).unwrap()
}
/// At a station, or without one where the trains of this direction begin.
pub fn start(key: &str, dir: f64, station: Option<&str>, mode: Mode) -> Simulation {
    let first = if dir == 1. { 0 } else { DB.route(key).stops.len() - 1 };
    board(key, station.map_or(first, |name| stop(key, name)), dir, None, mode)
}
pub fn lock(s: &mut Simulation) {
    s.use_door();
    s.step(4.5);
    assert_eq!(s.phase, Phase::Closed);
}
/// With the doors closed, ready to depart.
pub fn locked(key: &str, dir: f64, station: Option<&str>) -> Simulation {
    let mut s = start(key, dir, station, Mode::Drive);
    lock(&mut s);
    s
}
pub fn until(s: &mut Simulation, done: impl Fn(&Simulation) -> bool) {
    for _ in 0..2400 {
        if done(s) {
            return;
        }
        s.step(0.1);
    }
    assert!(done(s), "{} {:?} {}", s.current_platform().stop.name, s.phase, s.position);
}
pub fn names(s: &Simulation) -> Vec<EventName> {
    s.events.iter().map(|e| e.0).collect()
}
/// Change the timetable of a trip.
pub fn service(s: &mut Simulation, change: impl FnOnce(&mut Service)) {
    let plan: &mut Journey = Arc::make_mut(&mut s.plan);
    let mut service = plan.service.as_deref().cloned().unwrap_or_default();
    change(&mut service);
    plan.service = Some(Arc::new(service));
}
