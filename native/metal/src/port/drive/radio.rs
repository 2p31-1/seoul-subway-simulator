//! Orders by radio from an imagined control room. The wording is our own and
//! follows no recording. docs/driving-radio.md
use super::fall::Fall;
use crate::lines::clamp;
use crate::seoul::environment::Weather;
use crate::simulation::{Mode, Phase, Simulation};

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
struct Order {
    kind: Kind,
    text: String,
    reply: String,
    called: f64,
    times: u32,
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
    number: String,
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

/// Seconds before control calls again, and how often it does.
const AGAIN: f64 = 14.;
const CALLS: u32 = 3;
/// Seconds between two orders that nothing in particular calls for.
const PAUSE: f64 = 45.;

/// 받침이 있으면 앞의 것, 없으면 뒤의 것.
fn particle<'a>(word: &str, with: &'a str, without: &'a str) -> &'a str {
    match word.chars().last() {
        Some(c @ '가'..='힣') if (c as u32 - '가' as u32) % 28 != 0 => with,
        _ => without,
    }
}
fn station(name: &str) -> String {
    if name.ends_with('역') { name.into() } else { format!("{name}역") }
}

impl Radio {
    pub fn new(sim: &Simulation, fall: Fall) -> Self {
        let number = sim.plan.train.as_ref().map_or_else(|| "당".into(), |t| t.number.clone());
        let mut seed = 0xcbf2_9ce4_8422_2325u64;
        for b in number.bytes().chain(sim.plan.line.code.bytes()).chain((sim.service_time() as u64).to_le_bytes()) {
            seed = (seed ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
        }
        Self {
            log: vec![],
            marks: Marks::default(),
            rules: vec![],
            waiting: None,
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
    }
    /// The order that waits for an answer.
    pub fn open(&self) -> Option<&str> {
        self.waiting.as_ref().map(|o| &*o.text)
    }
    /// 0 to 1, the same on every try of this trip.
    fn chance(&self, what: u64, station: usize) -> f64 {
        let mut x = self.seed ^ what.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (station as u64) << 40;
        for _ in 0..3 {
            x = (x ^ x >> 31).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        }
        (x >> 40) as f64 / f64::from(1 << 24)
    }
    fn say(&mut self, from: From, kind: Kind, text: String, at: f64) {
        self.log.push(Line { from, kind, text, at });
    }
    fn order(&mut self, now: f64, kind: Kind, text: &str, reply: &str, rule: Option<Rule>) {
        let text = format!("{} 열차, 관제입니다. {text}", self.number);
        self.say(From::Control, kind, text.clone(), now);
        self.leg.push(kind);
        self.trip.push(kind);
        // The rule holds from now on. Whoever says nothing is asked again.
        self.rules.extend(rule.map(|r| (kind, r)));
        self.waiting = Some(Order { kind, text, reply: reply.into(), called: now, times: 1 });
    }
    /// The driver repeats the order.
    fn answer(&mut self, now: f64) -> bool {
        let Some(order) = self.waiting.take() else { return false };
        let text = format!("{} 열차 기관사, {}", self.number, order.reply);
        self.say(From::Driver, order.kind, text, now);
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
    /// Whether the train must stay at the platform.
    pub fn stay(&self, now: f64) -> bool {
        self.rules.iter().any(|(_, r)| matches!(r, Rule::Stay { until } if now < *until) || matches!(r, Rule::Doors { .. }))
    }

    /// Rules that have run out, and how they were kept.
    fn settle(&mut self, sim: &Simulation) {
        let now = sim.elapsed;
        let left = sim.phase == Phase::Driving && self.phase != Phase::Driving;
        let arrived = sim.phase == Phase::Stopped && self.phase == Phase::Driving;
        if sim.mode == Mode::Drive && !sim.ato && sim.velocity() > self.limit(sim.position) + 3. {
            self.broken = true;
        }
        let mut marks = self.marks;
        let mut broken = self.broken;
        let doors = sim.phase == Phase::Opening;
        self.rules.retain_mut(|(_, rule)| {
            let kept = match rule {
                Rule::Slow { to, .. } if sim.position > *to => !std::mem::take(&mut broken),
                Rule::Stay { until } if left => now >= *until - 1.,
                Rule::Stay { until } if now >= *until && sim.phase != Phase::Driving => return true,
                Rule::Skip { station } if sim.current >= *station || sim.position > sim.course.stations[*station].d + 30. => {
                    sim.current != *station
                }
                Rule::NoRegen if arrived => true,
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
        if sim.phase == Phase::Driving && self.phase != Phase::Driving || sim.current != self.current {
            self.leg.clear();
        }
        self.still = if sim.speed == 0. && sim.phase == Phase::Driving { self.still + dt } else { 0. };
        let was = self.phase;
        (self.phase, self.current) = (sim.phase, sim.current);
        if sim.derailment.is_some() || sim.phase == Phase::End {
            self.waiting = None;
            if sim.derailment.is_none() {
                self.look(sim, was);
            }
            return;
        }
        let automatic = sim.mode == Mode::Ride || sim.ato;
        if let Some(order) = &mut self.waiting {
            // On a train that drives itself the crew answers without help.
            if automatic && now - order.called > 5. {
                self.answer(now);
            } else if now - order.called > AGAIN {
                if order.times < CALLS {
                    (order.called, order.times) = (now, order.times + 1);
                    let (kind, text) = (order.kind, format!("다시 부릅니다. {}", order.text));
                    self.say(From::Control, kind, text, now);
                } else {
                    self.marks.missed += 1;
                    self.waiting = None;
                    self.quiet = now + PAUSE;
                }
            }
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
        let dist = sim.target_platform().d - sim.position;
        let hour = sim.service_time() / 3600.;
        let timetable = sim.plan.service.is_some();
        let outside = !course.tunnel(sim.position) && !course.tunnel(sim.position + 300.);
        let (stops, passed, free, held) =
            sim.signals.as_ref().map_or((0, 0, f64::INFINITY, false), |s| (s.cab.stops, s.cab.passed, s.cab.free, s.held()));
        let ahead = sim.signals.as_ref().and_then(|s| s.ahead()).and_then(|(id, gap)| {
            let list = sim.plan.service.as_ref()?.signal_trains.as_ref()?;
            Some((list.get(id)?.number.clone(), gap))
        });
        let ahead_name = ahead.as_ref().map_or_else(|| "앞 열차".into(), |a| format!("앞 {} 열차", a.0));

        if passed > self.passed {
            self.passed = passed;
            self.stops = stops;
            return self.order(
                now,
                Kind::RedPassed,
                "정지신호를 지난 것으로 나옵니다. 정차한 상태를 확인하고, 제동을 푼 뒤 다음 신호기까지 시속 15 km 이하로 운전하세요.",
                "정차 확인, 다음 신호기까지 15 km 이하 운전, 알겠습니다.",
                None,
            );
        }
        if stops > self.stops && sim.speed == 0. {
            self.stops = stops;
            return self.order(
                now,
                Kind::WhyStopped,
                "비상제동이 걸렸습니다. 원인과 열차 상태를 알려 주세요.",
                "신호 속도 초과로 제동이 걸렸습니다. 이상 없습니다. 운전을 계속하겠습니다.",
                None,
            );
        }
        if sim.phase == Phase::End {
            if self.first(Kind::Finish) {
                let text = format!("{here} 도착을 확인했습니다. 승객이 모두 내렸는지 살피고, 열차를 기지로 들여보낼 준비를 하세요. 수고하셨습니다.");
                self.order(now, Kind::Finish, &text, "승객 하차 확인 후 입고 준비하겠습니다. 수고하셨습니다.", None);
                // Nothing runs on after the end, so nobody waits for it.
                self.answer(now);
            }
            return;
        }
        if self.first(Kind::Check) && standing {
            let text = format!("{here} 출발 전 통화 시험입니다. 감도가 어떻습니까?");
            return self.order(now, Kind::Check, &text, "감도 좋습니다. 출발 준비를 마쳤습니다.", None);
        }
        if sim.signals.as_ref().is_some_and(|s| s.at_fault()) && self.still > 6. && self.once(Kind::SignalFault) {
            sim.signals.as_mut().unwrap().allow_special();
            return self.order(
                now,
                Kind::SignalFault,
                "앞 신호기가 고장으로 정지를 나타내고 있습니다. 앞에 열차는 없습니다. 다음 신호기까지 시속 15 km 이하로 지나가세요.",
                "앞 신호기 고장, 다음 신호기까지 15 km 이하 운전, 알겠습니다.",
                None,
            );
        }
        if self.still > 8. && free < 60. && self.once(Kind::Wait) {
            let text = format!("{ahead_name}가 아직 {next} 쪽에 있습니다. 신호가 바뀔 때까지 그 자리에서 기다리세요.");
            return self.order(now, Kind::Wait, &text, "신호 대기, 알겠습니다.", None);
        }
        if self.still > 40. && !outside && self.once(Kind::TunnelStop) {
            return self.order(
                now,
                Kind::TunnelStop,
                "터널 안 정차가 길어지고 있습니다. 승객이 문을 열지 않도록 안내방송을 하세요.",
                "차내 안내방송을 하겠습니다.",
                None,
            );
        }
        if self.leg.contains(&Kind::Wait) && self.still == 0. && driving && free > 200. && self.once(Kind::Proceed) {
            return self.order(now, Kind::Proceed, "앞이 비었습니다. 신호에 따라 운전을 계속하세요.", "운전을 계속하겠습니다.", None);
        }
        if standing && held && sim.signals.as_ref().is_some_and(|s| s.waits()) && self.once(Kind::LetPass) {
            let text = format!("{here}에서 급행을 먼저 보냅니다. 출발신호가 바뀔 때까지 기다리세요.");
            return self.order(now, Kind::LetPass, &text, "급행 통과까지 대기하겠습니다.", None);
        }
        let zone = |r: &(Kind, Rule)| matches!(r.1, Rule::Slow { .. });
        if self.trip.last().is_some_and(|k| matches!(k, Kind::SlowZone | Kind::Debris)) && !self.rules.iter().any(zone) && driving {
            return self.order(now, Kind::ZoneEnd, "서행 구간을 벗어났습니다. 원래 속도로 운전하세요.", "서행 해제, 알겠습니다.", None);
        }
        if self.trip.last() == Some(&Kind::PowerOff) && !self.no_power(now) {
            return self.order(now, Kind::PowerOn, "전차선에 전기가 다시 들어왔습니다. 전압을 확인하고 운전을 계속하세요.", "전압 정상입니다. 운전을 계속하겠습니다.", None);
        }
        if now < self.quiet {
            return;
        }

        // The weather.
        let rate = self.fall.rate();
        let slow = |limit: f64| Some(Rule::Slow { from: sim.position + 150., to: course.length, limit });
        if outside && driving && dist > 500. {
            if self.fall.weather == Weather::Rain && rate >= 45. && self.first(Kind::Wind) {
                return self.order(
                    now,
                    Kind::Wind,
                    "지상 구간에 바람이 강합니다. 다음 지시까지 시속 45 km 이하로 운전하고 선로 옆을 살피세요.",
                    "강풍 구간 45 km 이하 운전, 알겠습니다.",
                    slow(45.),
                );
            }
            if self.fall.weather == Weather::Rain && rate >= 25. && self.first(Kind::Rain) && self.first(Kind::Wind) {
                return self.order(
                    now,
                    Kind::Rain,
                    "비가 많이 내리고 있습니다. 다음 지시까지 시속 60 km 이하로 운전하고 제동을 일찍 거세요.",
                    "강우로 60 km 이하 운전, 제동 일찍 걸겠습니다.",
                    slow(60.),
                );
            }
            if self.fall.weather == Weather::Snow && rate >= 3. && self.first(Kind::Snow) {
                return self.order(
                    now,
                    Kind::Snow,
                    "눈이 쌓이고 있습니다. 다음 지시까지 시속 50 km 이하로 운전하세요.",
                    "강설로 50 km 이하 운전, 알겠습니다.",
                    slow(50.),
                );
            }
        }
        if self.fall.weather == Weather::Snow && rate > 0. && standing && self.first(Kind::Ice) {
            let text = format!("{next} 쪽 레일이 얼어 있습니다. 미끄러질 수 있으니 역에 들어갈 때 제동을 나누어 거세요.");
            return self.order(now, Kind::Ice, &text, "결빙 주의, 제동 나누어 걸겠습니다.", None);
        }
        if !timetable {
            return;
        }

        // What the other trains do.
        if driving && free < 900. && ahead.is_some() && !self.trip.iter().rev().take(6).any(|k| matches!(k, Kind::AheadLate | Kind::Wait)) {
            let text = format!("{ahead_name}가 늦어지고 있습니다. 간격이 좁으니 신호를 보며 천천히 따라가세요.");
            return self.order(now, Kind::AheadLate, &text, "앞차 지연, 신호 주의하며 서행하겠습니다.", None);
        }
        let late = sim.departure_time().filter(|t| standing && *t > 0.).map_or(0., |t| sim.service_time() - t);
        if late > 120. && self.first(Kind::Late) {
            let text = format!("현재 {:.0}분 늦었습니다. 제한속도 안에서 정차 시간을 줄여 회복 운전하세요.", (late / 60.).floor());
            return self.order(now, Kind::Late, &text, "지연 회복 운전, 알겠습니다.", None);
        }
        // One leg in three brings something of its own.
        let arrived = sim.phase == Phase::Open && was == Phase::Opening;
        let leaves = driving && was != Phase::Driving;
        let entered = driving && dist > 0. && dist < 600.;
        let under_way = driving && (25. ..26.).contains(&sim.stage);
        if !(arrived || leaves || entered || under_way || standing && sim.stage > 4.) {
            return;
        }
        let moment = if standing { 1 } else if under_way { 5 } else { 2 };
        if self.chance(moment, sim.current) > 0.25 || sim.target == sim.last && driving {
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
            if self.first(kind) && self.call(sim, kind, hour, dist, &next, &here) {
                return;
            }
        }
    }
    /// One of the orders of chance, where it fits.
    fn call(&mut self, sim: &mut Simulation, kind: Kind, hour: f64, dist: f64, next: &str, here: &str) -> bool {
        let now = sim.elapsed;
        let rush = (7. ..9.5).contains(&hour) || (17.5..20.).contains(&hour);
        let driving = sim.phase == Phase::Driving;
        let position = sim.position;
        let course = sim.course.clone();
        match kind {
            Kind::Spacing if !sim.signals.as_ref().is_some_and(|s| s.waits()) => {
                let until = now + 20. + (20. * self.chance(9, sim.current)).round();
                let text = format!("앞뒤 열차의 간격을 맞춥니다. {here}에서 {:.0}초 더 서 있다가 출발하세요.", until - now);
                self.order(now, kind, &text, "운전 간격 조정, 대기 후 출발하겠습니다.", Some(Rule::Stay { until }));
            }
            Kind::Crowd if rush && sim.phase == Phase::Open => {
                let text = format!("{here} 승강장이 붐빕니다. 20초 더 서서 승객이 모두 탄 것을 보고 문을 닫으세요.");
                self.order(now, kind, &text, "정차 시간 20초 연장, 알겠습니다.", Some(Rule::Stay { until: now + 20. }));
            }
            Kind::Doors if sim.phase == Phase::Closed && sim.mode == Mode::Drive && !sim.ato => self.order(
                now,
                kind,
                "승강장에서 출입문에 물건이 끼었다고 합니다. 문을 다시 열었다 닫고, 표시등을 확인한 뒤 출발하세요.",
                "출입문 다시 열고 확인 후 출발하겠습니다.",
                Some(Rule::Doors { closed: false }),
            ),
            Kind::Lost => {
                let car = 1 + (self.chance(11, sim.current) * sim.plan.line.train.count) as u32;
                let text = format!("{car}호차에 가방을 두고 내렸다는 신고가 있습니다. 종착역에서 확인해 주세요.");
                self.order(now, kind, &text, &format!("종착역에서 {car}호차 유실물 확인하겠습니다."), None);
            }
            Kind::HandSignal if sim.phase == Phase::Open && !sim.signals.as_ref().is_some_and(|s| s.held()) => {
                let end = sim.current_platform().d + 250.;
                let text = format!("{here} 출발신호기가 고장입니다. 역 직원의 수신호를 보고 출발해, 역을 벗어날 때까지 시속 25 km 이하로 운전하세요.");
                let rule = Rule::Slow { from: position, to: end, limit: 25. };
                self.order(now, kind, &text, "수신호 확인 후 출발, 25 km 이하 운전, 알겠습니다.", Some(rule));
            }
            Kind::Fault if sim.brakes.as_ref().is_some_and(|b| !b.cut_out) => {
                let text = "회생제동 전압이 불안정하다는 신호가 올라왔습니다. 다음 역까지 회생제동을 끄고 공기제동으로 운전하세요.";
                self.order(now, kind, text, "회생제동 끄고 공기제동으로 운전하겠습니다.", Some(Rule::NoRegen));
            }
            Kind::LastTrain if hour >= 23.6 && sim.current_platform().stop.transfers.as_ref().is_some_and(|t| !t.is_empty()) => {
                let text = format!("{here}에서 갈아타는 막차 승객이 오고 있습니다. 40초 더 기다렸다가 출발하세요.");
                self.order(now, kind, &text, "막차 연결로 40초 대기하겠습니다.", Some(Rule::Stay { until: now + 40. }));
            }
            Kind::Turnback if sim.last - sim.current <= 3 => {
                let end = station(&sim.course.stations[sim.last].stop.name);
                let text = format!("{end} 도착 뒤 회차 선로가 바뀌었습니다. 도착하면 승객을 모두 내리게 하고 유도에 따르세요.");
                self.order(now, kind, &text, "종착 후 회차 선로 변경, 알겠습니다.", None);
            }
            Kind::Rescue if sim.signals.as_ref().is_some_and(|s| s.ahead().is_some_and(|a| a.1 < 6000.)) => {
                sim.signals.as_mut().unwrap().delay_ahead(150.);
                let text = format!("앞 열차가 고장으로 멈춰 구원 연결을 하고 있습니다. {here}에서 문을 열고 기다리세요.");
                self.order(now, kind, &text, "앞차 구원 완료까지 대기하겠습니다.", Some(Rule::Stay { until: now + 90. }));
            }
            Kind::SlowZone if driving && dist > 900. => {
                let (from, limit) = (position + 350., if self.chance(12, sim.current) < 0.5 { 30. } else { 45. });
                let text = format!("{next} 방면 선로 작업으로 앞 350 m부터 300 m 구간을 시속 {limit:.0} km 이하로 서행하세요.");
                let rule = Rule::Slow { from, to: from + 300., limit };
                self.order(now, kind, &text, &format!("앞 구간 {limit:.0} km 이하 서행, 알겠습니다."), Some(rule));
            }
            Kind::Debris if driving && dist > 800. && !course.tunnel(position + 400.) => {
                let from = position + 300.;
                let rule = Rule::Slow { from, to: from + 250., limit: 25. };
                self.order(
                    now,
                    kind,
                    "앞 300 m 부근 선로 옆에 비닐이 날린다는 연락이 있습니다. 시속 25 km 이하로 지나며 살펴 주세요.",
                    "25 km 이하로 지나며 확인하겠습니다.",
                    Some(rule),
                );
            }
            // The call follows once the train stands before the signal.
            Kind::SignalFault if driving && dist > 900. => return sim.signals.as_mut().is_some_and(|s| s.fail_signal(500.)),
            Kind::Patient if driving && dist < 600. => {
                let car = 1 + (self.chance(13, sim.current) * sim.plan.line.train.count) as u32;
                let v = sim.speed.max(8.);
                let until = now + dist / v + clamp(v, 8., 25.) + 60.;
                let text = format!("{car}호차에 몸이 불편한 승객이 있습니다. {next}에 역 직원이 나와 있으니, 내릴 때까지 문을 열고 기다리세요.");
                self.order(now, kind, &text, &format!("{next}에서 환자 하차 확인 후 출발하겠습니다."), Some(Rule::Stay { until }));
            }
            Kind::PowerOff if driving && sim.speed > 12. && dist > 700. => self.order(
                now,
                kind,
                "전차선 전기가 잠시 끊겼습니다. 역행하지 말고 타력으로 운전하며 다음 연락을 기다리세요.",
                "역행 중지, 타력 운전하겠습니다.",
                Some(Rule::NoPower { until: now + 25. }),
            ),
            Kind::Skip if driving && dist > 900. && sim.target != sim.last && sim.signals.as_ref().is_none_or(|s| s.cab.free > 1500.) => {
                let target = sim.target;
                if !sim.skip(target) {
                    return false;
                }
                let on = particle(next, "을", "를");
                let text = format!("{next} 승강장이 몹시 붐벼 승객 안전을 위해 {next}{on} 통과합니다. 안내방송을 하고 시속 45 km 이하로 지나가세요.");
                self.rules.push((kind, Rule::Slow { from: position + dist - 150., to: position + dist + 150., limit: 45. }));
                self.order(now, kind, &text, &format!("{next} 무정차 통과, 안내방송하겠습니다."), Some(Rule::Skip { station: target }));
            }
            Kind::Announce if driving && dist < 600. && rush => {
                let text = format!("{next} 승강장이 붐빕니다. 천천히 들어가고, 안쪽으로 들어가 달라는 안내방송을 하세요.");
                self.order(now, kind, &text, "진입 주의, 안내방송하겠습니다.", None);
            }
            Kind::Overtake if driving && sim.target_platform().siding.is_some() && dist < 600. => {
                let text = format!("{next}에서 뒤에 오는 급행이 앞질러 갈 수 있습니다. 정차한 뒤 출발신호를 꼭 확인하세요.");
                self.order(now, kind, &text, "출발신호 확인하고 출발하겠습니다.", None);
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
        } else if let Some(radio) = &mut self.radio {
            radio.set_fall(fall);
        } else {
            self.radio = Some(Radio::new(self, fall));
        }
    }
    /// One button repeats the order. False when nobody waits.
    pub fn answer_radio(&mut self) -> bool {
        let now = self.elapsed;
        self.radio.as_mut().is_some_and(|r| r.answer(now))
    }
    pub(crate) fn step_radio(&mut self, dt: f64) {
        let Some(mut radio) = self.radio.take() else { return };
        radio.step(self, dt);
        self.radio = Some(radio);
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
    fn particles_follow_the_last_letter() {
        assert_eq!(particle("강남역", "을", "를"), "을");
        assert_eq!(particle("종로", "을", "를"), "를");
        assert_eq!(station("서울역"), "서울역");
        assert_eq!(station("시청"), "시청역");
    }
    #[test]
    fn marks_count_answers_and_rules_alike() {
        assert_eq!(Marks::default().score(), None);
        assert_eq!(Marks { answered: 3, missed: 1, kept: 0, broken: 0 }.score(), Some(75.));
    }
}
