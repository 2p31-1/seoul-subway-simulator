//! Orders by radio from an imagined control room. It calls the train, waits
//! for the answer and only then gives the order, which the driver repeats. The
//! wording is our own and follows no recording. docs/driving-radio.md
use super::asking::{Ask, Talk};
use super::fall::Fall;
use super::signals::Cause;
use crate::lines::clamp;
use crate::seoul::environment::Weather;
use crate::simulation::{Mode, Phase, Simulation};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Check,
    AheadLate,
    Wait,
    Proceed,
    Spacing,
    Crowd,
    Announce,
    SignalFault,
    HandSignal,
    SlowZone,
    ZoneEnd,
    Rain,
    Snow,
    Wind,
    Ice,
    WeatherEnd,
    Debris,
    Doors,
    Lost,
    Patient,
    PowerOff,
    PowerOn,
    Skip,
    Turnback,
    LetPass,
    Overtake,
    LastTrain,
    Fault,
    WhyStopped,
    RedPassed,
    Rescue,
    TunnelStop,
    Late,
    Finish,
    /// The driver called.
    Asked(Ask),
}
impl Kind {
    /// Something out of the ordinary, which the settings can keep away.
    pub fn incident(self) -> bool {
        use Kind::*;
        matches!(
            self,
            Crowd | Announce | SignalFault | HandSignal | SlowZone | Rain | Snow | Wind | Ice | Debris | Doors | Lost | Patient | PowerOff | Skip | Turnback | Fault | Rescue
        )
    }
}
/// What an order changes. Distances are those of the course.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    /// No faster than this many km/h from here to there.
    Slow { from: f64, to: f64, limit: f64 },
    /// Do not leave before this second of the trip.
    Stay { until: f64 },
    /// Run through this station.
    Skip { station: usize },
    /// Without electric braking up to the next stop.
    NoRegen,
    /// Open and close the doors again.
    Doors { closed: bool },
    /// No power until this second of the trip.
    NoPower { until: f64 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    Control,
    Driver,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub from: From,
    pub kind: Kind,
    pub text: String,
    /// Second of the trip.
    pub at: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Order {
    pub kind: Kind,
    pub text: String,
    pub reply: String,
    pub called: f64,
    pub times: u32,
    /// The order itself has been given, after the call.
    pub given: bool,
}
/// How the driver kept to the orders.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub answered: u32,
    pub missed: u32,
    pub kept: u32,
    pub broken: u32,
}
impl Marks {
    /// 100 when all orders were answered and kept.
    pub fn score(&self) -> Option<f64> {
        let all = self.answered + self.missed + self.kept + self.broken;
        (all > 0).then(|| (100. * f64::from(self.answered + self.kept) / f64::from(all)).round())
    }
}
#[derive(Clone, Debug)]
pub struct Radio {
    /// All that was said, the last at the end.
    pub log: Vec<Line>,
    pub marks: Marks,
    pub rules: Vec<(Kind, Rule)>,
    waiting: Option<Order>,
    /// Words still to be said.
    next: VecDeque<Line>,
    /// A talk that the driver began.
    pub(super) talk: Option<Talk>,
    /// The driver may ask to be let past a stop signal.
    pub(super) past_signals: bool,
    /// The driver has just repeated that the train may pass a stop signal.
    past: bool,
    /// Things out of the ordinary may happen.
    incidents: bool,
    /// How control calls the train, and how its driver answers.
    number: String,
    korail: bool,
    fall: Fall,
    seed: u64,
    /// Silence until this second.
    quiet: f64,
    /// What was said already on this leg, and on the whole trip.
    leg: Vec<Kind>,
    trip: Vec<Kind>,
    phase: Phase,
    current: usize,
    still: f64,
    stops: u32,
    passed: u32,
    broken: bool,
}

/// Orders to go slowly until told otherwise.
const WEATHER: [Kind; 3] = [Kind::Wind, Kind::Rain, Kind::Snow];
/// Seconds before control calls again, and how often it does.
const AGAIN: f64 = 14.;
const CALLS: u32 = 3;
/// Seconds from the call to the answer and to the order.
const ANSWER: f64 = 4.;
const LEAD: f64 = 7.5;
/// Seconds between two orders that nothing in particular calls for.
const PAUSE: f64 = 45.;

pub(super) fn station(name: &str) -> String {
    if name.ends_with('역') { name.into() } else { format!("{name}역") }
}

impl Radio {
    pub fn new(sim: &Simulation, fall: Fall) -> Self {
        let number = sim.plan.train.as_ref().map_or_else(|| "임시".into(), |t| t.number.clone());
        let mut seed = 0xcbf2_9ce4_8422_2325u64;
        for b in number.bytes().chain(sim.plan.line.code.bytes()).chain((sim.service_time() as u64).to_le_bytes()) {
            seed = (seed ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
        }
        Self {
            log: vec![],
            marks: Marks::default(),
            rules: vec![],
            waiting: None,
            next: VecDeque::new(),
            talk: None,
            past_signals: super::asking::PAST_SIGNALS,
            past: false,
            incidents: true,
            korail: matches!(sim.plan.line.code.get(..2), Some("K1" | "Kc" | "Kd" | "Kf" | "Kh" | "Ki")),
            number,
            fall,
            seed,
            quiet: sim.elapsed + 3.,
            leg: vec![],
            // A trip that goes on has been greeted before.
            trip: if sim.elapsed > 30. { vec![Kind::Check] } else { vec![] },
            phase: sim.phase,
            current: sim.current,
            still: 0.,
            stops: sim.signals.as_ref().map_or(0, |s| s.cab.stops),
            passed: sim.signals.as_ref().map_or(0, |s| s.cab.passed),
            broken: false,
        }
    }
    pub fn set_fall(&mut self, fall: Fall) {
        self.fall = fall;
        // What the weather asked for ends with it.
        let still = |weather: Weather, rate: f64| fall.weather == weather && fall.rate() >= rate;
        self.rules.retain(|(kind, _)| match kind {
            Kind::Wind => still(Weather::Rain, 45.),
            Kind::Rain => still(Weather::Rain, 25.),
            Kind::Snow => still(Weather::Snow, 3.),
            _ => true,
        });
    }
    /// On Line 2 distances and stations are counted anew after `length` metres.
    pub(crate) fn go_round(&mut self, length: f64) {
        for (kind, rule) in &mut self.rules {
            if let Rule::Slow { from, to, .. } = rule {
                // The orders of the weather have no end.
                (*from, *to) = (*from - length, if WEATHER.contains(kind) { length } else { *to - length });
            }
        }
        self.rules.retain(|(_, r)| !matches!(r, Rule::Skip { .. }));
        self.current = 0;
        self.leg.clear();
    }
    /// The train has another number from here on.
    pub(crate) fn rename(&mut self, number: &str) {
        number.clone_into(&mut self.number);
    }
    /// Whether trains go slowly in this weather.
    fn rough(&self) -> bool {
        let least = match self.fall.weather {
            Weather::Rain => 25.,
            Weather::Snow => 3.,
            _ => return false,
        };
        self.fall.rate() >= least
    }
    /// The order that waits for an answer.
    pub fn open(&self) -> Option<&str> {
        self.waiting.as_ref().filter(|o| o.given).map(|o| &*o.text)
    }
    /// 0 to 1, the same on every try of this trip.
    fn chance(&self, what: u64, station: usize) -> f64 {
        let mut x = self.seed ^ what.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (station as u64) << 40;
        for _ in 0..3 {
            x = (x ^ x >> 31).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        }
        (x >> 40) as f64 / f64::from(1 << 24)
    }
    pub(super) fn say(&mut self, from: From, kind: Kind, text: String, at: f64) {
        self.log.push(Line { from, kind, text, at });
    }
    pub(super) fn later(&mut self, from: From, kind: Kind, text: String, at: f64) {
        self.next.push_back(Line { from, kind, text, at });
    }
    /// Say what is due by now.
    fn speak(&mut self, now: f64) {
        while let Some(line) = self.next.pop_front_if(|l| l.at <= now) {
            if let Some(order) = self.waiting.as_mut().filter(|o| line.from == From::Control && o.text == line.text) {
                (order.given, order.called) = (true, now);
            }
            self.say(line.from, line.kind, line.text, now);
        }
    }
    /// 코레일의 규정은 열차번호 앞에 "제"를 붙이고 "기관사 이상"으로 맺는다.
    pub(super) fn call_sign(&self) -> String {
        if self.korail { format!("{} 기관사", self.train(&self.number)) } else { self.train(&self.number) }
    }
    pub(super) fn train(&self, number: &str) -> String {
        // "임시" is no number.
        let ordinal = if self.korail && number.contains(|c: char| c.is_ascii_digit()) { "제" } else { "" };
        format!("{ordinal}{number}열차")
    }
    pub(super) fn put(&mut self, order: Order) {
        self.waiting = Some(order);
    }
    /// Somebody still has to speak.
    pub(super) fn busy(&self) -> bool {
        self.waiting.is_some() || !self.next.is_empty()
    }
    /// The question whose last words are still to come.
    pub(super) fn asked(&self) -> Option<Ask> {
        let kind = self.waiting.as_ref().map(|o| o.kind).or(self.next.front().map(|l| l.kind))?;
        if let Kind::Asked(ask) = kind { Some(ask) } else { None }
    }
    /// Seconds at a stand on the way.
    pub(super) fn still(&self) -> f64 {
        self.still
    }
    fn order(&mut self, now: f64, kind: Kind, text: &str, reply: &str, rule: Option<Rule>) {
        let name = self.call_sign();
        let text = format!("{text} 이상.");
        self.say(From::Control, kind, format!("{name}, 관제 이상."), now);
        self.later(From::Driver, kind, format!("예, {name}입니다."), now + ANSWER);
        self.later(From::Control, kind, text.clone(), now + LEAD);
        self.leg.push(kind);
        self.trip.push(kind);
        // The rule holds from the call on. Whoever says nothing is asked again.
        self.rules.extend(rule.map(|r| (kind, r)));
        self.waiting = Some(Order { kind, text, reply: format!("{reply} {name} 이상."), called: now + LEAD, times: 1, given: false });
    }
    /// The driver repeats the order.
    fn answer(&mut self, now: f64) -> bool {
        let Some(order) = self.waiting.take_if(|o| o.given) else { return false };
        self.say(From::Driver, order.kind, order.reply, now);
        self.past = order.kind == Kind::Asked(Ask::PassRed);
        if self.rules.iter().any(|r| r.0 == order.kind) {
            self.later(From::Control, order.kind, "수신 양호, 관제 이상.".into(), now + ANSWER);
        }
        self.marks.answered += 1;
        self.quiet = now + PAUSE;
        true
    }
    fn once(&self, kind: Kind) -> bool {
        !self.leg.contains(&kind)
    }
    fn first(&self, kind: Kind) -> bool {
        !self.trip.contains(&kind)
    }

    /// km/h at a place by the orders in force.
    pub fn limit(&self, d: f64) -> f64 {
        let slow = self.rules.iter().filter_map(|(_, r)| match *r {
            Rule::Slow { from, to, limit } if d >= from && d <= to => Some(limit),
            _ => None,
        });
        slow.fold(f64::INFINITY, f64::min)
    }
    /// km/h at which to go now so as to be slow enough where it begins.
    pub fn advice(&self, d: f64, brake: f64) -> f64 {
        let slow = self.rules.iter().filter_map(|(_, r)| match *r {
            Rule::Slow { from, to, limit } if d <= to => {
                let v = (limit - 2.) / 3.6;
                Some((v * v + 2. * brake.min(0.55) * (from - d).max(0.)).sqrt() * 3.6)
            }
            _ => None,
        });
        slow.fold(f64::INFINITY, f64::min)
    }
    pub fn no_power(&self, now: f64) -> bool {
        self.rules.iter().any(|(_, r)| matches!(r, Rule::NoPower { until } if now < *until))
    }
    /// Whether one of `begins` was the matter and nobody has told of its `end` since.
    fn untold(&self, begins: &[Kind], end: Kind) -> bool {
        self.trip.iter().rposition(|k| begins.contains(k)) > self.trip.iter().rposition(|k| *k == end)
    }
    /// Whether the train must stay at the platform.
    pub fn stay(&self, now: f64) -> bool {
        self.rules.iter().any(|(_, r)| matches!(r, Rule::Stay { until } if now < *until) || matches!(r, Rule::Doors { closed: false }))
    }

    /// Rules that have run out, and how they were kept.
    fn settle(&mut self, sim: &Simulation) {
        let now = sim.elapsed;
        // Backing up to the mark after a missed stop is no departure.
        let left = sim.phase == Phase::Driving && self.phase == Phase::Closed;
        let arrived = sim.phase == Phase::Stopped && self.phase == Phase::Driving;
        // The rules of the weather have no end at which they are scored.
        let over = |(kind, rule): &(Kind, Rule)| match *rule {
            Rule::Slow { from, to, limit } => {
                let weather = WEATHER.contains(kind);
                !weather && sim.position >= from && sim.position <= to && sim.velocity() > limit + 3.
            }
            _ => false,
        };
        if sim.mode == Mode::Drive && !sim.ato && self.rules.iter().any(over) {
            self.broken = true;
        }
        let mut marks = self.marks;
        let mut broken = self.broken;
        let doors = sim.phase == Phase::Opening;
        self.rules.retain_mut(|(kind, rule)| {
            let kept = match rule {
                Rule::Slow { to, .. } if sim.position > *to => !std::mem::take(&mut broken),
                // However late the train comes, the passenger has to be helped off.
                Rule::Stay { until } if arrived && *kind == Kind::Patient => {
                    *until = until.max(now + 60.);
                    return true;
                }
                Rule::Stay { until } if left => now >= *until - 1.,
                Rule::Stay { until } if now >= *until && sim.phase != Phase::Driving => return true,
                Rule::Skip { station } if sim.current >= *station || sim.position > sim.course.stations[*station].berth + 30. => {
                    sim.current != *station
                }
                // By itself the train has no hand on the switch. The arrival
                // has ended its automatic running, but tells of it.
                Rule::NoRegen if arrived => {
                    sim.results.last().is_some_and(|r| r.automatic) || sim.brakes.as_ref().is_some_and(|b| b.cut_out)
                }
                Rule::Doors { closed } => {
                    if doors {
                        *closed = true;
                    }
                    if *closed && sim.phase == Phase::Closed {
                        true
                    } else if left {
                        false
                    } else {
                        return true;
                    }
                }
                Rule::NoPower { until } if now >= *until => return false,
                _ => return true,
            };
            if kept {
                marks.kept += 1;
            } else {
                marks.broken += 1;
            }
            false
        });
        (self.marks, self.broken) = (marks, broken);
    }

    /// Listen, look around and call when there is something to say.
    fn step(&mut self, sim: &mut Simulation, dt: f64) {
        self.settle(sim);
        let now = sim.elapsed;
        self.speak(now);
        if sim.phase == Phase::Driving && self.phase == Phase::Closed || sim.current != self.current {
            self.leg.clear();
        }
        self.still = if sim.speed == 0. && sim.phase == Phase::Driving { self.still + dt } else { 0. };
        let was = self.phase;
        (self.phase, self.current) = (sim.phase, sim.current);
        if sim.derailment.is_some() || sim.phase == Phase::End {
            (self.waiting, self.talk) = (None, None);
            self.next.clear();
            if sim.derailment.is_none() {
                self.look(sim, was);
            }
            return;
        }
        let automatic = sim.mode == Mode::Ride || sim.ato;
        if automatic {
            // Nobody is there to open and close them by hand.
            self.rules.retain(|r| !matches!(r.1, Rule::Doors { .. }));
        }
        if let Some(order) = &mut self.waiting {
            if !order.given {
                return;
            }
            // On a train that drives itself the crew answers without help.
            if automatic && now - order.called > 5. {
                self.answer(now);
            } else if now - order.called > AGAIN {
                if order.times < CALLS {
                    (order.called, order.times) = (now, order.times + 1);
                    let (kind, text) = (order.kind, order.text.clone());
                    let text = format!("{} 나오십시오. {text}", self.call_sign());
                    self.say(From::Control, kind, text, now);
                } else {
                    self.marks.missed += 1;
                    self.waiting = None;
                    self.quiet = now + PAUSE;
                }
            }
            return;
        }
        if self.attend(sim) || !self.next.is_empty() {
            return;
        }
        self.look(sim, was);
    }

    /// Things that come of the trip itself go before those of chance.
    fn look(&mut self, sim: &mut Simulation, was: Phase) {
        let now = sim.elapsed;
        let course = sim.course.clone();
        let next = station(&sim.target_platform().stop.name);
        let here = station(&sim.current_platform().stop.name);
        let standing = matches!(sim.phase, Phase::Open | Phase::Closed | Phase::Closing);
        let driving = sim.phase == Phase::Driving;
        let dist = sim.target_platform().berth - sim.position;
        let hour = sim.service_time() / 3600.;
        let timetable = sim.plan.service.is_some();
        let outside = !course.tunnel(sim.position) && !course.tunnel(sim.position + 300.);
        let (stops, passed, free, held) =
            sim.signals.as_ref().map_or((0, 0, f64::INFINITY, false), |s| (s.cab.stops, s.cab.passed, s.cab.free, s.held()));
        let ahead = sim.signals.as_ref().and_then(|s| s.ahead()).and_then(|(id, gap)| {
            let list = sim.plan.service.as_ref()?.signal_trains.as_ref()?;
            Some((list.get(id)?.number.clone(), gap))
        });
        let ahead_name = ahead.as_ref().map_or_else(|| "선행 열차".into(), |a| format!("선행 {}열차", a.0));

        // New signals count from nought.
        (self.passed, self.stops) = (self.passed.min(passed), self.stops.min(stops));
        if passed > self.passed {
            self.passed = passed;
            self.stops = stops;
            return self.order(
                now,
                Kind::RedPassed,
                "정지신호 통과, 비상제동 동작 확인됩니다. 정차 상태 확인하고 비상제동 복귀 후 다음 신호기까지 15 km 이하 주의운전하십시오.",
                "정차 상태 이상 없습니다. 비상제동 복귀 후 다음 신호기까지 15 km 이하 주의운전,",
                None,
            );
        }
        if stops > self.stops && sim.speed == 0. {
            self.stops = stops;
            return self.order(
                now,
                Kind::WhyStopped,
                "비상제동 동작 사유와 열차 상태 보고하십시오.",
                "신호 속도 초과로 비상제동 동작했습니다. 차량 이상 없습니다. 복귀 후 운전 계속하겠습니다.",
                None,
            );
        }
        if sim.phase == Phase::End {
            if self.first(Kind::Finish) {
                let text = format!("{here} 도착 확인했습니다. 승객 하차 확인하고 입고 준비하십시오. 수고하셨습니다.");
                self.order(now, Kind::Finish, &text, "승객 하차 확인 후 입고 준비,", None);
                // Nothing runs on after the end, so nobody waits for it.
                self.next.iter_mut().for_each(|l| l.at = now);
                self.speak(now);
                self.answer(now);
            }
            return;
        }
        if self.first(Kind::Check) && standing {
            let text = format!("{here} 무선 감도 점검입니다. 감도 어떻습니까?");
            return self.order(now, Kind::Check, &text, "감도 양호합니다. 출발 준비 완료,", None);
        }
        if sim.signals.as_ref().is_some_and(|s| s.at_fault()) && self.still > 6. && self.once(Kind::SignalFault) {
            sim.signals.as_mut().unwrap().allow_special();
            return self.order(
                now,
                Kind::SignalFault,
                "전방 신호기 고장으로 정지 현시 중입니다. 폐색 구간에 열차 없습니다. 정지신호 통과 승인합니다. 다음 신호기까지 15 km 이하 주의운전하십시오.",
                "정지신호 통과 승인, 다음 신호기까지 15 km 이하 주의운전,",
                None,
            );
        }
        if self.still > 8. && free < 60. && self.once(Kind::Wait) {
            let text = format!("{ahead_name} {next} 방면에 있습니다. 현 위치에서 신호 대기하십시오.");
            return self.order(now, Kind::Wait, &text, "현 위치 신호 대기,", None);
        }
        if self.still > 40. && !outside && self.once(Kind::TunnelStop) {
            return self.order(
                now,
                Kind::TunnelStop,
                "터널 내 정차 길어집니다. 승객이 출입문 열지 않도록 안내방송 시행하십시오.",
                "안내방송 시행,",
                None,
            );
        }
        if self.leg.contains(&Kind::Wait) && self.still == 0. && driving && free > 200. && self.once(Kind::Proceed) {
            return self.order(now, Kind::Proceed, "전방 진로 개통됐습니다. 신호 현시 확인하고 운전 계속하십시오.", "신호 확인 후 운전 계속,", None);
        }
        let guest = sim.signals.as_ref().is_some_and(|s| s.cab.cause == Cause::GuestPasses);
        if standing && held && (guest || sim.signals.as_ref().is_some_and(|s| s.waits())) && self.once(Kind::LetPass) {
            let (who, repeat) = if guest { ("후속 열차", "후속 열차 대피, 출발신호 확인 후 발차,") } else { ("급행열차", "급행 대피, 출발신호 확인 후 발차,") };
            let text = format!("{here}에서 대피합니다. {who} 먼저 통과합니다. 출발신호 진행 현시까지 대기하십시오.");
            return self.order(now, Kind::LetPass, &text, repeat, None);
        }
        let zone = |r: &(Kind, Rule)| matches!(r.0, Kind::SlowZone | Kind::Debris);
        if self.untold(&[Kind::SlowZone, Kind::Debris], Kind::ZoneEnd) && !self.rules.iter().any(zone) && driving {
            return self.order(now, Kind::ZoneEnd, "서행 구간 통과 확인했습니다. 서행 해제합니다.", "서행 해제,", None);
        }
        if self.untold(&WEATHER, Kind::WeatherEnd) && !self.rough() && !self.rules.iter().any(|r| WEATHER.contains(&r.0)) {
            return self.order(now, Kind::WeatherEnd, "기상 호전으로 지상 구간 서행 해제합니다. 제한속도 확인하고 운전하십시오.", "지상 구간 서행 해제,", None);
        }
        if self.untold(&[Kind::PowerOff], Kind::PowerOn) && !self.no_power(now) {
            return self.order(now, Kind::PowerOn, "전차선 급전됐습니다. 전압 확인하고 운전 계속하십시오.", "전차선 전압 정상, 운전 계속,", None);
        }
        if now < self.quiet {
            return;
        }

        // The weather.
        let rate = if self.incidents { self.fall.rate() } else { 0. };
        let slow = |limit: f64| Some(Rule::Slow { from: sim.position + sim.speed * LEAD + 150., to: course.length, limit });
        if outside && driving && dist > 500. {
            if self.fall.weather == Weather::Rain && rate >= 45. && self.first(Kind::Wind) {
                return self.order(
                    now,
                    Kind::Wind,
                    "강풍으로 지상 구간 서행합니다. 별도 지시까지 45 km 이하로 운전하십시오.",
                    "강풍, 45 km 이하 서행,",
                    slow(45.),
                );
            }
            if self.fall.weather == Weather::Rain && (25. ..45.).contains(&rate) && self.first(Kind::Rain) && !self.rules.iter().any(|r| r.0 == Kind::Wind) {
                return self.order(
                    now,
                    Kind::Rain,
                    "집중호우로 지상 구간 서행합니다. 별도 지시까지 60 km 이하로 운전하고 활주 주의하십시오.",
                    "호우, 60 km 이하 서행, 활주 주의,",
                    slow(60.),
                );
            }
            if self.fall.weather == Weather::Snow && rate >= 3. && self.first(Kind::Snow) {
                return self.order(
                    now,
                    Kind::Snow,
                    "강설로 지상 구간 서행합니다. 별도 지시까지 50 km 이하로 운전하십시오.",
                    "강설, 50 km 이하 서행,",
                    slow(50.),
                );
            }
        }
        if self.fall.weather == Weather::Snow && rate > 0. && standing && self.first(Kind::Ice) {
            let text = format!("{next} 방면 레일 결빙 보고 있습니다. 진입 시 활주 주의하고 제동 여유 두십시오.");
            return self.order(now, Kind::Ice, &text, &format!("{next} 결빙, 활주 주의,"), None);
        }
        if !timetable {
            return;
        }

        // What the other trains do.
        if driving && free < 900. && ahead.is_some() && !self.trip.iter().rev().take(6).any(|k| matches!(k, Kind::AheadLate | Kind::Wait)) {
            let text = format!("{ahead_name} 지연으로 간격 좁습니다. 신호 현시 주의하십시오.");
            return self.order(now, Kind::AheadLate, &text, "선행 열차 지연, 신호 주의,", None);
        }
        let late = sim.departure_time().filter(|t| standing && *t > 0.).map_or(0., |t| sim.service_time() - t);
        if late > 120. && self.first(Kind::Late) {
            let text = format!("현재 {:.0}분 지연입니다. 제한속도 내에서 회복운전하십시오.", (late / 60.).floor());
            return self.order(now, Kind::Late, &text, "회복운전,", None);
        }
        // One leg in three brings something of its own.
        let arrived = sim.phase == Phase::Open && was == Phase::Opening;
        let leaves = driving && was == Phase::Closed;
        let entered = driving && dist > 0. && dist < 600.;
        let under_way = driving && (25. ..26.).contains(&sim.stage);
        if !(arrived || leaves || entered || under_way || standing && sim.stage > 4.) {
            return;
        }
        let moment = if standing { 1 } else if under_way { 5 } else { 2 };
        if self.chance(moment, sim.current) > 0.25 || sim.target == sim.last && driving && !sim.goes_round() {
            return;
        }
        let pick = self.chance(moment + 2, sim.current);
        let list: &[Kind] = if standing {
            &[Kind::Spacing, Kind::Crowd, Kind::Doors, Kind::Lost, Kind::HandSignal, Kind::Fault, Kind::LastTrain, Kind::Turnback, Kind::Rescue]
        } else {
            &[Kind::SlowZone, Kind::Debris, Kind::SignalFault, Kind::Patient, Kind::PowerOff, Kind::Skip, Kind::Announce, Kind::Overtake]
        };
        for k in 0..list.len() {
            let kind = list[(pick * list.len() as f64) as usize % list.len()..].iter().chain(list).nth(k).copied().unwrap();
            if (self.incidents || !kind.incident()) && self.first(kind) && self.call(sim, kind, hour, dist, &next, &here) {
                return;
            }
        }
    }
    /// One of the orders of chance, where it fits.
    fn call(&mut self, sim: &mut Simulation, kind: Kind, hour: f64, dist: f64, next: &str, here: &str) -> bool {
        let now = sim.elapsed;
        let rush = (7. ..9.5).contains(&hour) || (17.5..20.).contains(&hour);
        let driving = sim.phase == Phase::Driving;
        // Where it is when the order is given.
        let position = sim.position + sim.speed * LEAD;
        let course = sim.course.clone();
        match kind {
            Kind::Spacing if !sim.signals.as_ref().is_some_and(|s| s.waits()) => {
                let until = now + LEAD + 20. + (20. * self.chance(9, sim.current)).round();
                let text = format!("간격 조정합니다. {here}에서 {:.0}초 대기 후 발차하십시오.", until - now - LEAD);
                self.order(now, kind, &text, "간격 조정, 대기 후 발차,", Some(Rule::Stay { until }));
            }
            Kind::Crowd if rush && sim.phase == Phase::Open => {
                let text = format!("{here} 승강장 혼잡합니다. 20초 연장 정차하고 승하차 완료 확인 후 출입문 닫으십시오.");
                self.order(now, kind, &text, "20초 연장 정차, 승하차 확인 후 발차,", Some(Rule::Stay { until: now + LEAD + 20. }));
            }
            Kind::Doors if sim.phase == Phase::Closed && sim.mode == Mode::Drive && !sim.ato => self.order(
                now,
                kind,
                "출입문 이물질 끼임 신고 있습니다. 출입문 재개폐하고 닫힘 확인 후 발차하십시오.",
                "출입문 재개폐, 닫힘 확인 후 발차,",
                Some(Rule::Doors { closed: false }),
            ),
            Kind::Lost if !sim.goes_round() => {
                let car = 1 + (self.chance(11, sim.current) * sim.plan.line.train.count) as u32;
                let text = format!("{car}호차 유실물 신고 있습니다. 종착역 도착 후 확인하십시오.");
                self.order(now, kind, &text, &format!("종착역에서 {car}호차 유실물 확인,"), None);
            }
            Kind::HandSignal if sim.phase == Phase::Open && !sim.signals.as_ref().is_some_and(|s| s.held()) => {
                let end = sim.current_platform().berth + 250.;
                let text = format!("{here} 출발신호기 고장입니다. 역장 진행 수신호 확인하고 발차, 역 진출까지 25 km 이하 주의운전하십시오.");
                let rule = Rule::Slow { from: position, to: end, limit: 25. };
                self.order(now, kind, &text, "진행 수신호 확인 후 발차, 25 km 이하 주의운전,", Some(rule));
            }
            Kind::Fault if sim.brakes.as_ref().is_some_and(|b| !b.cut_out) => {
                let text = "회생제동 이상 검지됐습니다. 다음 역까지 회생제동 차단하고 공기제동으로 운전하십시오.";
                self.order(now, kind, text, "회생제동 차단, 공기제동 운전,", Some(Rule::NoRegen));
            }
            Kind::LastTrain if hour >= 23.6 && sim.current_platform().stop.transfers.as_ref().is_some_and(|t| !t.is_empty()) => {
                let text = format!("{here} 막차 환승 승객 있습니다. 40초 대기 후 발차하십시오.");
                self.order(now, kind, &text, "막차 연결, 40초 대기 후 발차,", Some(Rule::Stay { until: now + LEAD + 40. }));
            }
            Kind::Turnback if !sim.goes_round() && sim.last - sim.current <= 3 => {
                let end = station(&sim.course.stations[sim.last].stop.name);
                let text = format!("{end} 회차선 변경됐습니다. 도착 후 승객 하차 완료하고 유도에 따라 회차하십시오.");
                self.order(now, kind, &text, "회차선 변경, 도착 후 유도에 따라 회차,", None);
            }
            Kind::Rescue if sim.signals.as_ref().is_some_and(|s| s.ahead().is_some_and(|a| a.1 < 6000.)) => {
                sim.signals.as_mut().unwrap().delay_ahead(150.);
                let text = format!("선행 열차 차량 고장으로 구원열차 연결 중입니다. {here}에서 출입문 열고 대기하십시오.");
                self.order(now, kind, &text, &format!("구원 완료까지 {here} 대기,"), Some(Rule::Stay { until: now + LEAD + 90. }));
            }
            Kind::SlowZone if driving && dist > 1050. => {
                let (from, limit) = (position + 350., if self.chance(12, sim.current) < 0.5 { 30. } else { 45. });
                let text = format!("{next} 방면 선로 작업 개소 있습니다. 전방 350 m부터 300 m 구간, {limit:.0} km 이하 서행하십시오.");
                let rule = Rule::Slow { from, to: from + 300., limit };
                self.order(now, kind, &text, &format!("전방 작업 구간 {limit:.0} km 이하 서행,"), Some(rule));
            }
            Kind::Debris if driving && dist > 950. && !course.tunnel(position + 400.) => {
                let from = position + 300.;
                let rule = Rule::Slow { from, to: from + 250., limit: 25. };
                self.order(
                    now,
                    kind,
                    "전방 300 m 부근 선로변 비닐 날림 신고 있습니다. 25 km 이하 주의운전하십시오.",
                    "전방 25 km 이하 주의운전,",
                    Some(rule),
                );
            }
            // The call follows once the train stands before the signal.
            Kind::SignalFault if driving && dist > 900. => return sim.signals.as_mut().is_some_and(|s| s.fail_signal(500.)),
            Kind::Patient if driving && dist < 600. => {
                let car = 1 + (self.chance(13, sim.current) * sim.plan.line.train.count) as u32;
                let v = sim.speed.max(8.);
                let until = now + dist / v + clamp(v, 8., 25.) + 60.;
                let text = format!("{car}호차 응급환자 신고 있습니다. {next} 역무원 대기 중입니다. 환자 하차 완료까지 출입문 열고 정차하십시오.");
                self.order(now, kind, &text, &format!("{next}에서 환자 하차 확인 후 발차,"), Some(Rule::Stay { until }));
            }
            Kind::PowerOff if driving && sim.speed > 12. && dist > 700. => self.order(
                now,
                kind,
                "전차선 단전입니다. 역행 중지하고 급전 통보까지 타력 운전하십시오.",
                "단전, 역행 중지, 타력 운전,",
                Some(Rule::NoPower { until: now + LEAD + 25. }),
            ),
            Kind::Skip if driving && dist > 900. && sim.target != sim.last && !sim.renames(sim.target) && sim.signals.as_ref().is_none_or(|s| s.cab.free > 1500. && !s.lets_pass(sim.target)) => {
                let target = sim.target;
                if !sim.skip(target) {
                    return false;
                }
                let text = format!("{next} 승강장 혼잡으로 무정차 통과합니다. 안내방송 시행하고 45 km 이하로 통과하십시오.");
                self.rules.push((kind, Rule::Slow { from: sim.position + dist - 150., to: sim.position + dist + 150., limit: 45. }));
                self.order(now, kind, &text, &format!("{next} 무정차 통과, 안내방송 시행,"), Some(Rule::Skip { station: target }));
            }
            Kind::Announce if driving && dist < 600. && rush => {
                let text = format!("{next} 승강장 혼잡합니다. 주의운전으로 진입하고 안내방송 시행하십시오.");
                self.order(now, kind, &text, &format!("{next} 주의운전 진입, 안내방송 시행,"), None);
            }
            Kind::Overtake if driving && dist < 600. && sim.signals.as_ref().is_some_and(|s| s.lets_pass(sim.target)) => {
                let text = format!("{next}에서 대피합니다. 급행열차 먼저 통과합니다. 정차 후 출발신호 확인하고 발차하십시오.");
                self.order(now, kind, &text, &format!("{next} 대피, 출발신호 확인 후 발차,"), None);
            }
            _ => return false,
        }
        true
    }
}

impl Simulation {
    pub fn set_radio(&mut self, on: bool, fall: Fall) {
        if !on || self.brakes.is_none() {
            self.radio = None;
            self.clear_incidents();
        } else if let Some(radio) = &mut self.radio {
            radio.set_fall(fall);
        } else {
            self.radio = Some(Radio::new(self, fall));
        }
    }
    /// Whether things out of the ordinary may happen. Without them the
    /// ordinary calls are left, and what has happened already is over.
    pub fn set_incidents(&mut self, on: bool) {
        let Some(radio) = &mut self.radio else { return };
        if std::mem::replace(&mut radio.incidents, on) == on || on {
            return;
        }
        radio.next.retain(|l| !l.kind.incident());
        radio.waiting.take_if(|o| o.kind.incident());
        let skipped = radio.rules.iter().find_map(|(_, r)| if let Rule::Skip { station } = r { Some(*station) } else { None });
        let rescue = radio.rules.iter().any(|r| r.0 == Kind::Rescue);
        radio.rules.retain(|r| !r.0.incident());
        // Nobody has to be told of the end of what is no more. One who has not
        // been called yet still is.
        for (begins, end) in [(&[Kind::SlowZone, Kind::Debris][..], Kind::ZoneEnd), (&[Kind::PowerOff], Kind::PowerOn), (&WEATHER, Kind::WeatherEnd)] {
            if radio.untold(begins, end) {
                radio.trip.push(end);
            }
        }
        if rescue && let Some(signals) = &mut self.signals {
            signals.hurry_ahead();
        }
        // The station it was to run through, if there is still room to stop.
        if let Some(s) = skipped.filter(|&s| self.phase == Phase::Driving && s < self.target && self.course.stations[s].berth - self.position > 900.) {
            self.calls.push(s);
            self.calls.sort_unstable();
            self.target = s;
        }
        self.clear_incidents();
    }
    fn clear_incidents(&mut self) {
        if let Some(signals) = &mut self.signals {
            signals.mend();
        }
    }
    /// One button repeats the order. False when nobody waits.
    pub fn answer_radio(&mut self) -> bool {
        let now = self.elapsed;
        let answered = self.radio.as_mut().is_some_and(|r| r.answer(now));
        self.after_answer();
        answered
    }
    fn after_answer(&mut self) {
        if self.radio.as_mut().is_some_and(|r| std::mem::take(&mut r.past)) {
            self.let_past();
        }
    }
    pub(crate) fn step_radio(&mut self, dt: f64) {
        let Some(mut radio) = self.radio.take() else { return };
        radio.step(self, dt);
        self.radio = Some(radio);
        self.after_answer();
    }
    /// Take a station out of the calls of this trip.
    fn skip(&mut self, station: usize) -> bool {
        if station >= self.last || self.phase != Phase::Driving {
            return false;
        }
        let Some(next) = self.calls.iter().copied().find(|&s| s > station) else { return false };
        self.calls.retain(|&s| s != station);
        self.target = next;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stations_are_called_by_name() {
        assert_eq!(station("서울역"), "서울역");
        assert_eq!(station("시청"), "시청역");
    }
    #[test]
    fn marks_count_answers_and_rules_alike() {
        assert_eq!(Marks::default().score(), None);
        assert_eq!(Marks { answered: 3, missed: 1, kept: 0, broken: 0 }.score(), Some(75.));
    }
}
