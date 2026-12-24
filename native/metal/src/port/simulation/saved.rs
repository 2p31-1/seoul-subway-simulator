//! src/seoul/saved.ts: a trip that was cut short, to go on with. The web
//! edition writes the same text.
use super::{Arrival, Mode, Phase, Reverser, Simulation};
use crate::lines::Network;
use crate::scene::world::view::Mode as View;
use crate::seoul::changeover::{Notice, Power, Section, Signal};
use crate::seoul::environment::{Preferences, environmental_start};
use crate::seoul::network::boardable;
use crate::seoul::service::{Booking, Runs, available};
use crate::session::Pick;
use serde::{Deserialize, Serialize};

const VERSION: u32 = 1;

/// What the player looked at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub view: View,
    pub car: usize,
    pub sitting: bool,
    /// Where in the car the passenger stood, as x and z in its space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<[f64; 2]>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Train {
    day: f64,
    number: String,
    key: String,
    at: usize,
    dep: f64,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    version: u32,
    /// Milliseconds since 1970.
    pub saved: f64,
    pub key: String,
    pub index: usize,
    pub dir: f64,
    vehicle: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    train: Option<Train>,
    /// For the start screen, and to notice when stations have moved. Between
    /// stations `to` is the next one, else it is empty.
    pub from: String,
    pub to: String,
    origin: String,
    /// "오금행"
    pub bound: String,
    /// Which time of day was set.
    clock: String,
    pub look: Look,
    sim: State,
}
/// The saved trip does not go with the line as it is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unfit;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct State {
    mode: Mode,
    phase: Phase,
    current: usize,
    target: usize,
    results: Vec<Arrival>,
    /// Where the two stations were, should the line be measured anew.
    marks: [f64; 2],
    position: f64,
    speed: f64,
    accel: f64,
    notch: i32,
    reverser: i32,
    headlight: bool,
    foglight: bool,
    auto_doors: bool,
    buzzer: f64,
    doors: f64,
    dwell: f64,
    environment_start: f64,
    elapsed: f64,
    stage: f64,
    ato: bool,
    derail_risk: f64,
    auto_braking: bool,
    over_limit: bool,
    distance_travelled: f64,
    last_error: f64,
    announcer: bool,
    leg_time: f64,
    maximum: f64,
    sped: f64,
    corrected: bool,
    manual: bool,
    towing: bool,
    reverse_boundary: f64,
    terminal_brake: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    changeover: Option<Changeover>,
    brakes: Brakes,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Changeover {
    power: Power,
    signal: Signal,
    automatic: bool,
    neutral: bool,
    traction_blocked: bool,
    /// None is infinity.
    distance: Option<f64>,
    /// As the player reads it.
    notice: String,
    next: usize,
    active: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Brakes {
    cut_out: bool,
    regen: f64,
    air: f64,
    compressor: bool,
    charging: bool,
    /// Brake cylinder, main reservoir and regeneration of every car.
    cars: Vec<[f64; 3]>,
}

/// The notice which reads like this, next to this section.
fn notice(text: &str, section: Option<&Section>) -> Option<Notice> {
    let target = section.and_then(|s| s.power.map(Power::name).or(s.signal.map(Signal::name))).unwrap_or_default();
    let power = section.is_some_and(|s| s.power.is_some());
    let ahead = ["자동", "전환", "예약"].map(|action| Notice::Ahead { power, target, action });
    let others =
        [Notice::None, Notice::Neutral(Some(target)), Notice::Neutral(None), Notice::Overdue(target), Notice::Stranded, Notice::Rescue];
    others.into_iter().chain(ahead).find(|n| n.to_string() == text)
}

impl Saved {
    /// `clock` tells which time of day was set.
    pub fn new(sim: &Simulation, pick: &Pick, look: Look, clock: &str, now: f64) -> Option<Self> {
        let brakes = sim.brakes.as_ref()?;
        let (current, target) = (sim.current_platform(), sim.target_platform());
        let [from, to] = between(sim);
        let train = pick.booking.as_ref().map(|b| Train {
            day: b.day,
            number: b.run.number.clone(),
            key: b.run.key.clone(),
            at: b.at,
            dep: b.run.calls[b.at].dep,
        });
        Some(Self {
            version: VERSION,
            saved: now,
            key: pick.key.clone(),
            index: pick.index,
            dir: pick.dir,
            vehicle: pick.vehicle.clone(),
            train,
            from,
            to,
            origin: sim.course.stations[sim.calls[0]].stop.name.clone(),
            bound: bound(sim, pick),
            clock: clock.into(),
            look,
            sim: State {
                mode: sim.mode,
                phase: sim.phase,
                current: sim.current,
                target: sim.target,
                results: sim.results.clone(),
                marks: [current.d, target.d],
                position: sim.position,
                speed: sim.speed,
                accel: sim.accel,
                notch: sim.notch,
                reverser: sim.reverser as i32,
                headlight: sim.headlight,
                foglight: sim.foglight,
                auto_doors: sim.auto_doors,
                buzzer: sim.buzzer,
                doors: sim.doors,
                dwell: sim.dwell,
                environment_start: sim.environment_start,
                elapsed: sim.elapsed,
                stage: sim.stage,
                ato: sim.ato,
                derail_risk: sim.derail_risk,
                auto_braking: sim.auto_braking,
                over_limit: sim.over_limit,
                distance_travelled: sim.distance_travelled,
                last_error: sim.last_error,
                announcer: sim.announcer,
                leg_time: sim.leg_time,
                maximum: sim.maximum,
                sped: sim.sped,
                corrected: sim.corrected,
                manual: sim.manual,
                towing: sim.towing,
                reverse_boundary: sim.reverse_boundary,
                terminal_brake: sim.terminal_brake,
                changeover: sim.changeover.as_ref().map(|c| Changeover {
                    power: c.power,
                    signal: c.signal,
                    automatic: c.automatic,
                    neutral: c.neutral,
                    traction_blocked: c.traction_blocked,
                    distance: c.distance.is_finite().then_some(c.distance),
                    notice: c.notice.to_string(),
                    next: c.next,
                    active: c.active.is_some(),
                }),
                brakes: Brakes {
                    cut_out: brakes.cut_out,
                    regen: brakes.regen,
                    air: brakes.air,
                    compressor: brakes.compressor,
                    charging: brakes.charging,
                    cars: brakes.cars.iter().map(|c| [c.bc, c.mr, c.regen]).collect(),
                },
            },
        })
    }
    pub fn write(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    /// None if it is damaged, of another version or of a line that is gone.
    pub fn read(json: &str, network: &Network) -> Option<Self> {
        let r: Self = serde_json::from_str(json).ok()?;
        let line = network.iter().find(|l| l.code == r.key)?;
        let (s, zero_or_one) = (&r.sim, |v: f64| v == 0. || v == 1.);
        let sound = r.version == VERSION
            && r.saved >= 0.
            && (r.dir == 1. || r.dir == -1.)
            && line.stops.get(r.index).is_some_and(|stop| stop.name == r.origin)
            && boardable(&r.key, &r.origin)
            && r.train.as_ref().is_none_or(|t| available(&r.key) && zero_or_one(t.day))
            && r.look.view != View::Scene
            && r.look.car < line.train.count as usize
            && !matches!(s.phase, Phase::Derailed | Phase::End)
            && (-9..=5).contains(&s.notch)
            && (-1..=1).contains(&s.reverser)
            && (0. ..=100.).contains(&s.speed)
            && (0. ..=1.).contains(&s.doors);
        sound.then_some(r)
    }
    pub fn mode(&self) -> Mode {
        self.sim.mode
    }
    /// The timetable it needs: route and kind of day.
    pub fn timetable(&self) -> Option<(&str, f64)> {
        Some((&self.key, self.train.as_ref()?.day))
    }
    /// How the trip was chosen. `runs` are those of [`Self::timetable`].
    pub fn pick(&self, runs: Option<Runs>) -> Result<Pick, Unfit> {
        let booking = match (&self.train, runs) {
            (None, _) => None,
            (Some(t), Some(runs)) => {
                let same = |r: &&std::sync::Arc<_>| {
                    let r: &crate::seoul::service::Run = r;
                    r.number == t.number && r.key == t.key && r.dir == self.dir && r.calls.get(t.at).is_some_and(|c| c.dep == t.dep)
                };
                let run = runs.iter().find(same).ok_or(Unfit)?.clone();
                Some(Booking { run, day: t.day, at: t.at, runs })
            }
            _ => return Err(Unfit),
        };
        Ok(Pick { key: self.key.clone(), index: self.index, dir: self.dir, booking, vehicle: self.vehicle.clone() })
    }
    /// "옥수 → 압구정"
    pub fn place(&self) -> String {
        place(&self.from, &self.to)
    }
}
/// "오금행"
pub fn bound(sim: &Simulation, pick: &Pick) -> String {
    match (&*pick.key, &pick.booking) {
        ("K2", None) => if pick.dir > 0. { "내선순환" } else { "외선순환" }.into(),
        _ => format!("{}행", sim.destination()),
    }
}
/// The stations between which the train is. The second is empty while it
/// stands at the first.
pub fn between(sim: &Simulation) -> [String; 2] {
    let to = if sim.stopped() { String::new() } else { sim.target_platform().stop.name.clone() };
    [sim.current_platform().stop.name.clone(), to]
}
/// "옥수 → 압구정"
pub fn place(from: &str, to: &str) -> String {
    if to.is_empty() { format!("{from} 정차 중") } else { format!("{from} → {to}") }
}
/// "20:41 저장", with the date from the next day on.
pub fn when(saved: f64, now: f64) -> String {
    let minutes = |t: f64| ((t + 9. * 3_600_000.) / 60_000.).floor() as i64;
    let (at, day) = (minutes(saved), |t: f64| minutes(t).div_euclid(1440));
    let time = format!("{:02}:{:02} 저장", at.rem_euclid(1440) / 60, at.rem_euclid(60));
    if day(saved) == day(now) {
        return time;
    }
    // Days since 1 March of year 0, in years which begin with March.
    let z = day(saved) + 719_468;
    let of_era = z.rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let march = (5 * of_year + 2) / 153;
    let (month, date) = ((march + 2) % 12 + 1, of_year - (153 * march + 2) / 5 + 1);
    format!("{month}월 {date}일 {time}")
}

impl std::fmt::Debug for Simulation {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} {:?} {:.1} m {:.1} s", self.course.line.code, self.phase, self.position, self.elapsed)
    }
}
impl Simulation {
    /// Bring a new trip of the same choice to where the saved one was. The
    /// time of day goes on, unless another one was set since.
    pub fn resume(&mut self, saved: &Saved, clock: &str, preferences: &Preferences, wall: f64) -> Result<(), Unfit> {
        let (s, stations) = (&saved.sim, &self.course.stations);
        let known = self.calls.contains(&s.current) && self.calls.contains(&s.target) && s.target >= s.current;
        if !known || self.changeover.is_some() != s.changeover.is_some() {
            return Err(Unfit);
        }
        let (current, target) = (&stations[s.current], &stations[s.target]);
        if current.stop.name != saved.from || !saved.to.is_empty() && target.stop.name != saved.to {
            return Err(Unfit);
        }
        // Distances run along the line, which may have been measured anew.
        let [a, b] = s.marks;
        let scale = if b > a { (target.d - current.d) / (b - a) } else { 1. };
        let still = a == current.d && b == target.d;
        let from = current.d;
        let moved = |d: f64| if still { d } else { from + (d - a) * scale };
        let position = moved(s.position);
        if !(-200. ..=self.course.length + 200.).contains(&position) {
            return Err(Unfit);
        }
        let brakes = self.brakes.as_mut().filter(|b| b.cars.len() == s.brakes.cars.len()).ok_or(Unfit)?;
        if let (Some(c), Some(to)) = (&mut self.changeover, &s.changeover) {
            let section = to.active.then(|| c.sections.get(to.next)).flatten();
            if to.next > c.sections.len() || to.active && section.is_none() {
                return Err(Unfit);
            }
            c.notice = notice(&to.notice, section).ok_or(Unfit)?;
            c.location = section.map_or("", |s| s.location);
            (c.power, c.signal, c.automatic, c.neutral) = (to.power, to.signal, to.automatic, to.neutral);
            c.traction_blocked = to.traction_blocked;
            c.distance = to.distance.unwrap_or(f64::INFINITY);
            (c.next, c.active) = (to.next, to.active.then_some(to.next));
        }
        for (car, [bc, mr, regen]) in brakes.cars.iter_mut().zip(&s.brakes.cars) {
            (car.bc, car.mr, car.regen) = (*bc, *mr, *regen);
        }
        (brakes.cut_out, brakes.regen, brakes.air) = (s.brakes.cut_out, s.brakes.regen, s.brakes.air);
        (brakes.compressor, brakes.charging) = (s.brakes.compressor, s.brakes.charging);
        (self.mode, self.phase, self.current, self.target) = (s.mode, s.phase, s.current, s.target);
        self.results = s.results.clone();
        (self.position, self.reverse_boundary) = (position, moved(s.reverse_boundary));
        (self.speed, self.accel, self.notch) = (s.speed, s.accel, s.notch);
        self.reverser = match s.reverser {
            -1 => Reverser::Reverse,
            0 => Reverser::Neutral,
            _ => Reverser::Forward,
        };
        (self.headlight, self.foglight, self.auto_doors) = (s.headlight, s.foglight, s.auto_doors);
        (self.buzzer, self.doors, self.dwell) = (s.buzzer, s.doors, s.dwell);
        (self.elapsed, self.stage, self.ato) = (s.elapsed, s.stage, s.ato);
        (self.derail_risk, self.auto_braking, self.over_limit) = (s.derail_risk, s.auto_braking, s.over_limit);
        (self.distance_travelled, self.last_error) = (s.distance_travelled, s.last_error);
        (self.announcer, self.leg_time, self.maximum) = (s.announcer, s.leg_time, s.maximum);
        (self.sped, self.corrected, self.manual) = (s.sped, s.corrected, s.manual);
        (self.towing, self.terminal_brake) = (s.towing, s.terminal_brake);
        let booked = self.plan.service.as_ref().map(|s| s.start);
        self.environment_start =
            if saved.clock == clock { s.environment_start } else { environmental_start(preferences, s.elapsed, wall, booked) };
        self.events.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;
    use crate::oracle::{Value, check};
    use crate::session::Railway;
    use crate::simulation::tests::{control, row};
    use serde_json::Value as Json;

    /// Fields in the order of their names.
    fn sorted(v: &Json) -> Value {
        match v {
            Json::Null => Value::Null,
            Json::Bool(v) => (*v).into(),
            Json::Number(v) => v.as_f64().unwrap().into(),
            Json::String(v) => v.into(),
            Json::Array(v) => Value::List(v.iter().map(sorted).collect()),
            Json::Object(v) => {
                let mut all: Vec<_> = v.iter().map(|(k, v)| (k.clone(), sorted(v))).collect();
                all.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
                Value::Object(all)
            }
        }
    }
    fn trip(railway: &Railway, saved: &Saved, clock: &str, p: Preferences, wall: f64) -> Result<(Pick, Game), Unfit> {
        let runs = saved.timetable().map(|(key, day)| railway.runs(key, day).unwrap());
        let pick = saved.pick(runs)?;
        let mut game = railway.depart(&pick, saved.mode(), p, wall, None).map_err(|_| Unfit)?;
        game.resume_from(saved, clock, wall)?;
        Ok((pick, game))
    }
    #[test]
    fn same_as_web() {
        let railway = Railway::open().unwrap();
        let read = |text: &Value| Saved::read(text.text(), &railway.network);
        check("saved", |case, input| {
            if case == "broken" {
                let fits = |t: &Value| trip(&railway, &read(t).unwrap(), "real", Preferences::default(), 0.).is_ok();
                let all = |name: &str, ok: &dyn Fn(&Value) -> bool| Value::List(input[name].list().iter().map(|t| ok(t).into()).collect());
                return Value::object([("texts", all("texts", &|t| read(t).is_some())), ("unfit", all("unfit", &fits))]);
            }
            let wall = input["wall"].num();
            let go_on = |c: &Value| {
                let saved = read(&c["text"]).expect("a text of the web");
                let time = c["time"].text();
                let clock = format!("{time}real");
                // The web has no other trains and no radio.
                let p = Preferences { time: time.into(), trains: false, radio: false, ..Preferences::default() };
                let (pick, mut game) = trip(&railway, &saved, &clock, p, wall).unwrap();
                let sim = &mut game.sim;
                let text = Saved::new(sim, &pick, saved.look, &clock, wall).unwrap().write();
                let mut rows = row(sim).to_vec();
                let mut controls = c["controls"].list().iter().peekable();
                for t in 0..240 {
                    if sim.phase == Phase::End {
                        break;
                    }
                    while let Some(c) = controls.next_if(|c| c[0].num() == t as f64) {
                        control(sim, c[1].text(), &c.list()[2..]);
                    }
                    sim.step(0.5);
                    if t % 8 == 0 {
                        rows.extend(row(sim));
                    }
                }
                Value::object([
                    ("rewritten", sorted(&serde_json::from_str(&text).unwrap())),
                    ("place", saved.place().into()),
                    ("when", when(saved.saved, wall + 7e7).into()),
                    ("rows", Value::F64(rows)),
                ])
            };
            Value::List(input["cases"].list().iter().map(go_on).collect())
        });
    }
    #[test]
    fn dates_of_other_days() {
        // 2026-12-22 20:41 and later in Seoul.
        let at = 1_797_939_660_000.;
        assert_eq!(when(at, at + 3. * 3.6e6), "20:41 저장");
        assert_eq!(when(at, at + 4. * 3.6e6), "12월 22일 20:41 저장");
        // Around the end of a February of 29 days, and of a year.
        const D0: f64 = 1_835_362_800_000.;
        for (saved, text) in [(D0, "2월 29일 00:00"), (D0 + 864e5, "3월 1일 00:00"), (D0 - 60e3 - 59. * 864e5, "12월 31일 23:59")] {
            assert_eq!(when(saved, at), format!("{text} 저장"));
        }
    }
}
