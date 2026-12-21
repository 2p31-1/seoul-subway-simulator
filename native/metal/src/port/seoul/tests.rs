//! Compares the operating modules with the web along recorded trips.
use super::{
    brake_blend::BrakeBlend,
    branches::branch_options,
    calendar::service_clock,
    changeover::Signal,
    dispatch::Dispatch,
    drive_guide::DriveGuide,
    drive_state::{DriveState, TerminalSignal},
    service::{Call, Service, read_runs, runs_file},
    terminal::terminal_system,
};
use crate::course::Course;
use crate::lines::{Journey, Line, Network, Stop, Vehicle};
use crate::oracle::{Value, check, course};
use std::sync::Arc;

pub fn truth(v: bool) -> f64 {
    if v { 1. } else { 0. }
}
fn data(file: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../../public/data/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}
fn calls(v: &Value) -> impl Iterator<Item = (usize, &Value)> {
    v.list().iter().map(|e| (e[0].text().parse().unwrap(), &e[1]))
}
pub fn service(v: &Value) -> Service {
    Service {
        start: v["start"].num(),
        day: v["day"].some().map(Value::num),
        times: calls(&v["times"]).map(|(i, c)| (i, Call::from(c.json().as_array().unwrap().clone()))).collect(),
        pass_times: v["passTimes"].some().map(|v| calls(v).map(|(i, t)| (i, t.num())).collect()),
        ..Default::default()
    }
}
fn journey(input: &Value, line: &Arc<Line>) -> Journey {
    let plan = &input["plan"];
    let service = plan["service"].some().map(|v| {
        let mut service = service(v);
        if v["runs"].bool() {
            let file = data(&runs_file(&line.code, service.day.unwrap()));
            service.runs = Some(read_runs(&file, &line.code).unwrap());
        }
        Arc::new(service)
    });
    Journey {
        service,
        line: line.clone(),
        start: plan["start"].num() as usize,
        dir: plan["dir"].num(),
        stop_indices: None,
        train: plan["train"].some().map(|t| Vehicle { number: t["number"].text().into(), ..Default::default() }),
    }
}
fn named(stops: &Value) -> Vec<Stop> {
    stops.list().iter().map(|n| Stop { name: n.text().into(), ..Default::default() }).collect()
}

/// A trip recorded from the web's `Simulation`, for the modules that read it.
struct Trip<'a> {
    input: &'a Value,
    course: Arc<Course>,
    plan: Journey,
    calls: Vec<usize>,
    ticks: Vec<[f64; 13]>,
}
impl<'a> Trip<'a> {
    fn new(input: &'a Value) -> Self {
        let course = course(input);
        let plan = journey(input, &course.line);
        let calls = input["calls"].nums().into_iter().map(|i| i as usize).collect();
        Self { input, course, plan, calls, ticks: rows(&input["state"]) }
    }
    fn state(&self, t: &[f64; 13]) -> DriveState<'_> {
        let system = match t[9] {
            1. => Some(Signal::Ats),
            2. => Some(Signal::Atc),
            _ => None,
        };
        DriveState {
            course: &self.course,
            plan: &self.plan,
            calls: &self.calls,
            last: self.input["last"].num() as usize,
            environment_start: self.input["environmentStart"].num(),
            position: t[0],
            speed: t[1],
            elapsed: t[2],
            current: t[3] as usize,
            target: t[4] as usize,
            stopped: t[5] == 1.,
            driving: t[6] == 1.,
            ato: t[7] == 1.,
            derail_risk: t[8],
            terminal_signal: system.map(|system| TerminalSignal { system, limit: t[10], braking: t[11] == 1. }),
        }
    }
    fn guide(&self) -> Value {
        let mut guide = DriveGuide::new(&self.state(&self.ticks[0]));
        let mut out = vec![];
        for t in &self.ticks {
            let read = guide.read(&self.state(t), t[12]);
            out.extend([read.limit, read.risk]);
            out.extend(read.pass.map_or([-1., 0., 0., 0.], |p| [p.station as f64, p.distance, p.time, p.basis as u8 as f64]));
            out.extend(read.next.map_or([-1., 0., 0., 0.], |n| [n.kind as u8 as f64, n.limit, n.distance, truth(n.decelerate)]));
        }
        Value::F64(out)
    }
    fn brakes(&self) -> [(&'static str, Value); 2] {
        let mut brakes = BrakeBlend::new(&self.plan.line.train);
        let formation: Vec<bool> = brakes.cars.iter().map(|c| c.motor).collect();
        let mut out = vec![];
        for [cut_out, dt, demand, kmh, emergency, supplied] in rows(&self.input["brakes"]) {
            brakes.cut_out = cut_out == 1.;
            brakes.update(dt, demand, kmh, emergency == 1., supplied == 1.);
            let [a, b] = [brakes.cars[0], brakes.cars[1]];
            out.extend([brakes.regen, brakes.air, a.bc, a.mr, b.bc, b.mr, b.regen, truth(brakes.compressor)]);
        }
        [("formation", formation.into()), ("brakes", Value::F64(out))]
    }
    fn cab(&self) -> [(&'static str, Value); 3] {
        let (mut cab, mut others) = (vec![], vec![]);
        let mut fixed = Value::Null;
        if let Some(names) = self.input["network"].some() {
            let network = Line { stops: named(names), ..Default::default() };
            let state = self.state(&self.ticks[0]);
            let mut dispatch = Dispatch::new(&state, &network);
            if Dispatch::needs_runs(&state) {
                let code = &self.plan.line.code;
                dispatch.load([0., 1.].map(|day| read_runs(&data(&runs_file(code, day)), code).ok()));
            }
            for (k, t) in self.ticks.iter().enumerate() {
                let d = dispatch.update(&self.state(t));
                let index = d.call_index.map_or(-1., |i| i as f64);
                cab.extend([d.position, d.marker_dir, index, truth(d.ato), d.now, truth(d.stopped)]);
                cab.extend([d.delay_seconds.unwrap_or(-1.), d.others.len() as f64]);
                if k % 40 == 0 {
                    let row = |o: &super::dispatch::Neighbour| -> Value {
                        Value::List(vec![(&o.run.number).into(), o.position.into(), o.run.dir.into(), o.stopped.into()])
                    };
                    others.push(Value::List(d.others.iter().map(row).collect()));
                }
                if k == self.ticks.len() - 1 {
                    let call = |c: &super::dispatch::DisplayCall| Value::List(vec![(&c.name).into(), c.arrival.into(), c.departure.into()]);
                    let calls = d.calls.iter().map(call).collect();
                    fixed = Value::List(vec![d.stations.clone().into(), Value::List(calls), (&d.number).into(), d.itinerary.clone().into()]);
                }
            }
        }
        [("cab", Value::F64(cab)), ("others", Value::List(others)), ("fixed", fixed)]
    }
}
fn rows<const N: usize>(v: &Value) -> Vec<[f64; N]> {
    v.nums().chunks_exact(N).map(|r| r.try_into().unwrap()).collect()
}

#[test]
fn same_as_web() {
    check("seoul/operations", |case, input| match case {
        "days" => Value::F64(input.nums().into_iter().map(service_clock).flat_map(|c| [c.now, c.day as f64]).collect()),
        "branches" => {
            let line = |l: &Value| Arc::new(Line { code: l[0].text().into(), stops: named(&l[1]), ..Default::default() });
            let net: Network = input["net"].list().iter().map(line).collect();
            let options = |q: &Value| {
                let row = |b: super::branches::Branch| {
                    Value::List(vec![b.key.into(), b.index.into(), b.dir.into(), b.junction.into(), b.destination.into()])
                };
                Value::List(branch_options(&net, q[0].text(), q[1].text(), q[2].num()).into_iter().map(row).collect())
            };
            Value::List(input["asked"].list().iter().map(options).collect())
        }
        _ => {
            let trip = Trip::new(input);
            let system = terminal_system(&trip.course).map(Signal::name);
            let fields = [("system", system.into()), ("guide", trip.guide())].into_iter().chain(trip.brakes()).chain(trip.cab());
            Value::Object(fields.map(|(k, v)| (k.into(), v)).collect())
        }
    });
}

/// When the train passes the next station: across midnight, with times
/// missing, and without a timetable.
#[test]
fn passes_equal_the_web() {
    check("seoul/drive-guide", |_, input| {
        let course = course(input);
        let calls: Vec<usize> = (0..course.stations.len()).collect();
        let read = |row: &Value| {
            let n = |k: &str| row[k].num();
            let plan = Journey {
                service: row["service"].some().map(|s| Arc::new(service(s))),
                line: course.line.clone(),
                start: 0,
                dir: 1.,
                stop_indices: None,
                train: None,
            };
            let state = DriveState {
                course: &course,
                plan: &plan,
                calls: &calls,
                last: calls.len() - 1,
                environment_start: 0.,
                position: n("position"),
                speed: n("speed"),
                elapsed: 0.,
                current: n("current") as usize,
                target: n("target") as usize,
                stopped: false,
                driving: true,
                ato: false,
                derail_risk: 0.,
                terminal_signal: None,
            };
            let pass = DriveGuide::new(&state).read(&state, n("now")).pass;
            pass.map_or(Value::Null, |p| {
                let name = course.stations[p.station].stop.name.as_str();
                Value::List(vec![name.into(), p.distance.into(), p.time.into(), (p.basis as u8 as f64).into()])
            })
        };
        Value::List(input["rows"].list().iter().map(read).collect())
    });
}
