//! The driver calls control: questions, and reports of what went wrong. The
//! answers are read from the state of the trip when they are given. What
//! control cannot know it says it does not know. docs/driving-radio.md
use super::radio::{From, Kind, Order, Radio, Rule, station};
use super::signals::{Cause, Neighbour, Signals};
use crate::lines::clamp;
use crate::scene::intercity::gwangmyeong;
use crate::seoul::intercity_schedule::{IntercityKind, ROWS, intercity_paths};
use crate::simulation::{ARRIVAL_WINDOW, Mode, Phase, REVERSE_SPEED, Simulation};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ask {
    /// Where the train ahead is.
    Ahead,
    /// Why the signal is at stop.
    Signal,
    /// Which train is to pass, where and when.
    LetPass,
    Late,
    /// Why no faster.
    Limit,
    /// Platform of the next station and whether to stop.
    Track,
    /// Whether to leave.
    Leave,
    /// To be let past a stop signal.
    PassRed,
    /// Reports.
    Misplaced,
    Door,
    Patient,
    Debris,
}
impl Ask {
    pub const ALL: [Self; 12] = {
        use Ask::*;
        [Ahead, Signal, LetPass, Late, Limit, Track, Leave, PassRed, Misplaced, Door, Patient, Debris]
    };
    /// Short words for a button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Ahead => "앞 열차 위치",
            Self::Signal => "신호 정지 사유",
            Self::LetPass => "대피 여부",
            Self::Late => "지연 시간",
            Self::Limit => "제한속도 사유",
            Self::Track => "다음 역 승강장",
            Self::Leave => "발차 가부",
            Self::PassRed => "정지신호 통과 승인",
            Self::Misplaced => "정위치 벗어남",
            Self::Door => "출입문 고장",
            Self::Patient => "승객 구호",
            Self::Debris => "선로 이상",
        }
    }
    pub fn report(self) -> bool {
        matches!(self, Self::Misplaced | Self::Door | Self::Patient | Self::Debris)
    }
}

/// Seconds after the call when control answers, and how long it takes to find
/// out what it does not know at once.
const THINK: f64 = 14.5;
const LOOK_UP: f64 = 12.;
/// Seconds after an answer when the driver acknowledges it.
const HEARD: f64 = 6.;
/// Whether the driver may ask to be let past a stop signal. Off until its
/// tests (tests/driving/asking.rs) have passed.
pub(super) const PAST_SIGNALS: bool = false;
/// Seconds at a stop signal before the driver may ask to pass it.
const PATIENCE: f64 = 20.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Talk {
    pub ask: Ask,
    /// When control answers. None as long as the call has not begun.
    due: Option<f64>,
    looked: bool,
}
#[derive(Clone, Debug, PartialEq)]
enum Answer {
    Words(String),
    /// Control does not know. The words for when it finds nothing either.
    Unknown(String),
    /// What to do, the reply of the driver and what it changes.
    Order(String, String, Option<Rule>),
}
use Answer::{Unknown, Words};

/// Hours, minutes and seconds in words.
fn clock(t: f64) -> String {
    let s = t.rem_euclid(86400.) as u32;
    format!("{}시 {}분 {}초", s / 3600, s / 60 % 60, s % 60)
}
fn metres(d: f64) -> String {
    if d >= 1000. { format!("{:.1} km", d / 1000.) } else { format!("{:.0} m", (d / 10.).round() * 10.) }
}
fn span(t: f64) -> String {
    if t < 60. { format!("{:.0}초", (t / 10.).ceil().max(1.) * 10.) } else { format!("{:.0}분", (t / 60.).round()) }
}
fn kind_name(kind: IntercityKind) -> &'static str {
    match kind {
        IntercityKind::Ktx => "KTX",
        IntercityKind::Sancheon => "KTX-산천",
        IntercityKind::Eum => "KTX-이음",
        IntercityKind::Cheongryong => "KTX-청룡",
        IntercityKind::Mugunghwa => "무궁화호",
        IntercityKind::Itx => "ITX-새마을",
        IntercityKind::Srt => "SRT",
        IntercityKind::Cheongchun => "ITX-청춘",
        IntercityKind::Maeum => "ITX-마음",
    }
}

/// What an answer is made from. The radio is not in the simulation meanwhile.
struct Facts<'a> {
    sim: &'a Simulation,
    radio: &'a Radio,
}
impl Facts<'_> {
    fn signals(&self) -> Option<&Signals> {
        self.sim.signals.as_ref()
    }
    fn name(&self, n: &Neighbour) -> String {
        let c = &self.sim.course;
        if n.intercity {
            let paths = intercity_paths(c, &ROWS, gwangmyeong(c));
            return paths.get(n.id).map_or_else(|| "일반열차".into(), |p| format!("{} 제{}열차", kind_name(p.kind), p.number));
        }
        let list = self.sim.plan.service.as_ref().and_then(|s| s.signal_trains.as_ref());
        list.and_then(|l| l.get(n.id)).map_or_else(|| "선행 열차".into(), |t| self.radio.train(&t.number))
    }
    /// The station where something is, or the two between which it is.
    fn place(&self, at: f64) -> String {
        let s = &self.sim.course.stations;
        let i = s.partition_point(|s| s.berth <= at + 40.).saturating_sub(1);
        let name = |i: usize| station(&s[i].stop.name);
        if (s[i].berth - at).abs() <= 40. || i + 1 >= s.len() { name(i) } else { format!("{}~{} 간", name(i), name(i + 1)) }
    }
    fn here(&self) -> String {
        station(&self.sim.current_platform().stop.name)
    }
    fn next(&self) -> String {
        station(&self.sim.target_platform().stop.name)
    }
    fn ahead(&self) -> Answer {
        let Some(signals) = self.signals() else { return Unknown("선행 열차 위치 확인되지 않습니다. 신호 현시 따라 운전하십시오.".into()) };
        let Some(n) = signals.next_ahead() else {
            // Without a timetable control sees the intercity trains only.
            return if self.sim.plan.service.is_some() {
                Words("종착역까지 전방에 운행 중인 열차 없습니다.".into())
            } else {
                Unknown("선행 열차 확인되지 않습니다. 신호 현시 따라 운전하십시오.".into())
            };
        };
        let what = if n.v < 0.5 { "정차 중" } else { "운행 중" };
        Words(format!("선행 {}, {} {what}입니다. 간격 {}입니다.", self.name(&n), self.place(n.at), metres(n.gap.max(0.))))
    }
    /// Why the way ahead is shut and until when. None if it is not.
    fn reason(&self) -> Option<String> {
        let s = self.signals().filter(|s| s.cab.free < f64::INFINITY)?;
        let who = s.blocker();
        let name = who.as_ref().map_or_else(|| "선행 열차".into(), |n| self.name(n));
        let place = who.as_ref().filter(|n| n.at.is_finite()).map(|n| self.place(n.at)).unwrap_or_default();
        Some(match s.cab.cause {
            Cause::Clear => return None,
            Cause::Fault => "전방 신호기 고장입니다. 폐색 구간에 열차 없습니다.".into(),
            Cause::Points => "진로 구성 중입니다. 분기기 전환 끝나면 개통됩니다.".into(),
            Cause::Train | Cause::Guest => match who.and_then(|n| n.leaves) {
                Some(t) if t > 0. => format!("{name}, {place} 정차 중입니다. 약 {} 뒤 출발하면 개통됩니다.", span(t)),
                _ => format!("{name}, {place}에 있습니다. 전방 구간 비는 대로 개통됩니다."),
            },
            Cause::Begins => match who.and_then(|n| n.leaves) {
                Some(t) if t > 0. => format!("{name}, {place}에서 먼저 출발합니다. 약 {} 뒤입니다.", span(t)),
                _ => format!("{name}, {place}에서 먼저 출발합니다."),
            },
            Cause::Leaves => format!("{name}, {place}에서 먼저 출발합니다. 출발 후 개통됩니다."),
            Cause::Passes | Cause::GuestPasses => match s.stop_to_let_pass() {
                Some((at, Some((_, t)))) if at == self.sim.current => format!("{name} 먼저 통과합니다. 약 {} 뒤입니다. 통과 후 개통됩니다.", span(t)),
                _ => format!("{name} 먼저 통과합니다. 통과 후 개통됩니다."),
            },
        })
    }
    fn signal(&self) -> Answer {
        let Some(s) = self.signals() else { return Unknown("신호 정지 사유 확인되지 않습니다. 신호 현시 따르십시오.".into()) };
        match self.reason() {
            Some(why) if s.cab.free < 60. => Words(format!("{why} 현 위치에서 신호 대기하십시오.")),
            Some(why) => Words(format!("전방 {} 지점까지 개통돼 있습니다. {why}", metres(s.cab.free))),
            None => Words("전방 진로 개통돼 있습니다. 신호 현시 확인하고 운전하십시오.".into()),
        }
    }
    fn let_pass(&self) -> Answer {
        if self.sim.plan.service.is_none() {
            return Unknown("시각표 없는 운행으로 대피 계획 확인되지 않습니다.".into());
        }
        let Some((s, who)) = self.signals().and_then(Signals::stop_to_let_pass) else {
            return Words("종착역까지 대피 계획 없습니다. 정상 운전하십시오.".into());
        };
        let at = station(&self.sim.course.stations[s].stop.name);
        match who {
            Some((n, t)) => Words(format!("{at} 대피입니다. {}, 약 {} 뒤 통과 예정입니다. 출발신호 확인 후 발차하십시오.", self.name(&n), span(t))),
            None => Unknown(format!("{at} 장시간 정차 계획이나 통과 열차는 확인되지 않습니다. 출발신호 현시 따르십시오.")),
        }
    }
    fn late(&self) -> Answer {
        let time = self.sim.plan.service.as_ref().and_then(|_| self.sim.timing()?.late);
        Words(match time {
            None => return Unknown("지연 시간 확인되지 않습니다.".into()),
            Some(t) if t >= 60. => {
                let blocked = self.signals().is_some_and(|s| s.cab.free < 900.);
                let what = if blocked { "선행 열차 있으니 신호 현시 따라 운전하십시오." } else { "제한속도 내에서 회복운전하십시오." };
                format!("현재 약 {} 지연입니다. {what}", span(t))
            }
            Some(t) if t <= -60. => format!("시각보다 약 {} 빠릅니다. 다음 역 출발 시각 지키십시오.", span(-t)),
            _ => "정시 운행 중입니다.".into(),
        })
    }
    fn limit(&self) -> Answer {
        let (sim, c) = (self.sim, &self.sim.course);
        let (at, line) = (sim.position, sim.course.limit(sim.position));
        let order = self.radio.limit(at);
        let signal = sim.signals.as_ref().map_or(f64::INFINITY, |s| if s.cab.special { Signals::SPECIAL } else { s.cab.limit });
        let mut text = if order < line.min(signal) {
            format!("관제 지시에 따른 서행 구간입니다. {order:.0} km 이하입니다.")
        } else if signal < line - 1. {
            if sim.signals.as_ref().is_some_and(|s| s.cab.special) {
                format!("정지신호 통과 후 주의운전 구간입니다. {signal:.0} km 이하입니다.")
            } else {
                format!("신호에 따른 제한 {signal:.0} km입니다. {}", self.reason().unwrap_or_default())
            }
        } else if line < c.line.max - 1. {
            let radius = 1. / c.curvature(at).abs().max(1e-6);
            if radius < 1500. {
                format!("반경 약 {:.0} m 곡선 구간으로 {line:.0} km 제한입니다.", (radius / 10.).round() * 10.)
            } else {
                format!("구간 제한속도 {line:.0} km입니다. 세부 사유는 확인되지 않습니다.")
            }
        } else {
            format!("노선 최고속도 {line:.0} km 구간입니다.")
        };
        let lower = (1..=80).map(|i| f64::from(i) * 10.).find(|d| at + d < c.length && c.limit(at + d) < line - 4.);
        if let Some(d) = lower {
            text = format!("{} 전방 {}부터 {:.0} km 제한입니다.", text.trim_end(), metres(d), c.limit(at + d));
        }
        Words(text.trim_end().into())
    }
    fn track(&self) -> Answer {
        let sim = self.sim;
        let Some(t) = sim.timing() else { return Unknown("다음 역 승강장 확인되지 않습니다.".into()) };
        let (s, name) = (&sim.course.stations[t.at], station(&t.station));
        if !t.stops {
            return Words(format!("{name} 통과입니다. 다음 정차역은 {}입니다.", self.next()));
        }
        match s.platform.as_deref().filter(|p| !p.is_empty()) {
            Some(p) => Words(format!("{name} {p}번 승강장 정차입니다.")),
            None => Unknown(format!("{name} 정차입니다. 승강장 번호는 확인되지 않습니다.")),
        }
    }
    fn leave(&self) -> Answer {
        let sim = self.sim;
        if !sim.stopped() {
            return Words("이미 발차한 상태입니다. 신호 현시 따라 운전하십시오.".into());
        }
        if self.radio.stay(sim.elapsed) {
            return Words("앞서 지시한 대기와 조치가 끝나지 않았습니다. 완료 후 발차하십시오.".into());
        }
        if let Some(why) = self.reason().filter(|_| self.signals().is_some_and(Signals::held)) {
            return Words(format!("발차 불가합니다. {why}"));
        }
        let wait = sim.departure_time().filter(|t| *t > 0. && *t - sim.service_time() > 10.);
        Words(match wait {
            Some(t) => format!("진로 개통돼 있습니다. 출발 시각 {}에 발차하십시오.", clock(t)),
            None => "발차 가능합니다. 출입문 닫힘과 출발신호 확인하고 발차하십시오.".into(),
        })
    }
    fn pass_red(&self) -> Answer {
        let Some(s) = self.signals().filter(|s| s.at_red()) else {
            return Words("전방 진로 개통됐습니다. 신호 현시 따라 운전하십시오.".into());
        };
        if s.section_free().is_some() {
            return Answer::Order(
                format!("다음 신호기까지 열차 없습니다. 정지신호 통과 승인합니다. {:.0} km 이하로 주의운전하고 다음 신호기 현시 따르십시오.", Signals::SPECIAL),
                format!("정지신호 통과 승인, 다음 신호기까지 {:.0} km 이하 주의운전,", Signals::SPECIAL),
                None,
            );
        }
        let why = self.reason().unwrap_or_default();
        Words(format!("{why} 정지신호 통과 승인할 수 없습니다. 현 위치에서 대기하십시오."))
    }
    fn misplaced(&self) -> Answer {
        let left = self.sim.remaining();
        if self.sim.stopped() || left.abs() <= ARRIVAL_WINDOW {
            Words("정위치 정차 확인됩니다. 출입문 취급하십시오.".into())
        } else if left < 0. {
            Answer::Order(
                format!("{} 퇴행 승인합니다. 후방 안전 확인하고 {:.0} km 이하로 퇴행, 정위치 확인 후 출입문 취급하십시오.", exact(-left), REVERSE_SPEED * 3.6),
                format!("{} 퇴행, 정위치 확인 후 출입문 취급,", exact(-left)),
                None,
            )
        } else {
            Answer::Order(
                format!("{} 전진해 정위치 맞추십시오. 정위치 확인 후 출입문 취급하십시오.", exact(left)),
                format!("{} 전진, 정위치 확인 후 출입문 취급,", exact(left)),
                None,
            )
        }
    }
    fn answer(&self, ask: Ask) -> Answer {
        let (sim, now) = (self.sim, self.sim.elapsed);
        match ask {
            Ask::Ahead => self.ahead(),
            Ask::Signal => self.signal(),
            Ask::LetPass => self.let_pass(),
            Ask::Late => self.late(),
            Ask::Limit => self.limit(),
            Ask::Track => self.track(),
            Ask::Leave => self.leave(),
            Ask::PassRed => self.pass_red(),
            Ask::Misplaced => self.misplaced(),
            Ask::Door if !sim.stopped() => Words("출입문 닫힘 확인되면 다음 역에서 점검하십시오. 이상 있으면 다시 보고하십시오.".into()),
            Ask::Door => Answer::Order(
                "출입문 재개폐하고 닫힘 확인 후 발차하십시오. 조치되지 않으면 다시 보고하십시오.".into(),
                "출입문 재개폐, 닫힘 확인 후 발차,".into(),
                Some(Rule::Doors { closed: false }),
            ),
            Ask::Patient if sim.stopped() => Answer::Order(
                format!("{} 역무원 출동시키겠습니다. 환자 하차 완료까지 출입문 열고 60초 대기하십시오.", self.here()),
                "환자 하차 확인 후 발차,".into(),
                Some(Rule::Stay { until: now + 60. }),
            ),
            Ask::Patient => {
                let v = sim.speed.max(8.);
                let until = now + sim.remaining().max(0.) / v + clamp(v, 8., 25.) + 60.;
                Answer::Order(
                    format!("{} 역무원 대기시키겠습니다. 도착 후 환자 하차 완료까지 출입문 열고 정차하십시오.", self.next()),
                    format!("{}에서 환자 하차 확인 후 발차,", self.next()),
                    Some(Rule::Stay { until }),
                )
            }
            Ask::Debris if sim.phase != Phase::Driving => Words("보고 접수했습니다. 발차 후 전방 주시하고 이상 있으면 다시 보고하십시오.".into()),
            Ask::Debris => {
                // Room to brake from here.
                let room = ((sim.speed * sim.speed / 1.2 + sim.speed * 8. + 50.) / 50.).ceil() * 50.;
                let from = sim.position + room;
                Answer::Order(
                    format!("전방 {room:.0} m부터 300 m 구간 25 km 이하로 서행하고, 지장 있으면 즉시 정차하십시오."),
                    format!("전방 {room:.0} m부터 25 km 이하 서행,"),
                    Some(Rule::Slow { from, to: from + 300., limit: 25. }),
                )
            }
        }
    }
    /// What the driver says after the call.
    fn question(&self, ask: Ask) -> String {
        let (here, next) = (self.here(), self.next());
        match ask {
            Ask::Ahead => "선행 열차 위치와 간격 확인 바랍니다.".into(),
            Ask::Signal => "신호 정지 사유 확인 바랍니다.".into(),
            Ask::LetPass => "대피역과 통과 열차 확인 바랍니다.".into(),
            Ask::Late => "현재 지연 시간 확인 바랍니다.".into(),
            Ask::Limit => "현 구간 제한속도 사유 확인 바랍니다.".into(),
            Ask::Track => "다음 역 승강장과 정차 여부 확인 바랍니다.".into(),
            Ask::Leave => format!("{here} 발차 가부 확인 바랍니다."),
            Ask::PassRed => format!("{} 방면 정지신호로 대기 중입니다. 정지신호 통과 승인 요청합니다.", next),
            Ask::Misplaced => {
                let left = self.sim.remaining();
                format!("{next} 정위치 {} {} 정차했습니다. 조치 지시 바랍니다.", exact(left.abs()), if left < 0. { "지나" } else { "못 미쳐" })
            }
            Ask::Door => format!("{here} 출입문 고장입니다. 조치 지시 바랍니다."),
            Ask::Patient => "객실 내 응급환자 발생했습니다. 조치 지시 바랍니다.".into(),
            Ask::Debris => format!("{next} 방면 선로 이상 발견했습니다. 조치 지시 바랍니다."),
        }
    }
}
fn exact(d: f64) -> String {
    format!("{:.0} m", d.max(1.))
}

impl Radio {
    /// Goes on with the talk the driver began. True as long as it lasts.
    pub(super) fn attend(&mut self, sim: &Simulation) -> bool {
        let Some(mut talk) = self.talk else { return false };
        let now = sim.elapsed;
        let (kind, name) = (Kind::Asked(talk.ask), self.call_sign());
        match talk.due {
            None => {
                if self.busy() || self.log.last().is_some_and(|l| now - l.at < 2.) {
                    return true;
                }
                let question = Facts { sim, radio: self }.question(talk.ask);
                self.say(From::Driver, kind, format!("관제, {name} 이상."), now);
                self.later(From::Control, kind, format!("예, {name}, 관제입니다. 이상."), now + 4.);
                self.later(From::Driver, kind, format!("{question} 이상."), now + 8.8);
                talk.due = Some(now + THINK);
            }
            Some(due) if now >= due => {
                let answer = Facts { sim, radio: self }.answer(talk.ask);
                match answer {
                    Unknown(_) if !talk.looked => {
                        self.say(From::Control, kind, "확인 후 통보하겠습니다. 이상.".into(), now);
                        (talk.looked, talk.due) = (true, Some(now + LOOK_UP));
                    }
                    Unknown(text) | Words(text) => {
                        let call = if talk.looked { format!("{name}, ") } else { String::new() };
                        self.say(From::Control, kind, format!("{call}{text} 이상."), now);
                        self.later(From::Driver, kind, format!("수신 양호, {name} 이상."), now + HEARD);
                        self.talk = None;
                        return true;
                    }
                    Answer::Order(text, reply, rule) => {
                        let text = format!("{text} 이상.");
                        self.say(From::Control, kind, text.clone(), now);
                        self.rules.extend(rule.map(|r| (kind, r)));
                        self.put(Order { kind, text, reply: format!("{reply} {name} 이상."), called: now, times: 1, given: true });
                        self.talk = None;
                        return true;
                    }
                }
            }
            _ => {}
        }
        self.talk = Some(talk);
        true
    }
}

impl Simulation {
    /// What the driver can ask or report now, the most urgent first: no more
    /// than six questions, then the reports.
    pub fn asks(&self) -> Vec<Ask> {
        let Some(radio) = &self.radio else { return vec![] };
        if self.derailment.is_some() || self.phase == Phase::End {
            return vec![];
        }
        let (driving, standing) = (self.phase == Phase::Driving, self.stopped());
        let timetable = self.plan.service.is_some();
        let signals = self.signals.as_ref();
        let shut = signals.is_some_and(|s| s.cab.free < if standing { 60. } else { 900. });
        let to_pass = signals.and_then(Signals::stop_to_let_pass).is_some_and(|p| p.0 <= if standing { self.current } else { self.target });
        let own = self.mode == Mode::Drive && !self.ato;
        let left = self.remaining();
        let list = [
            (Ask::PassRed, radio.past_signals && own && driving && radio.still() > PATIENCE && signals.is_some_and(Signals::at_red)),
            (Ask::Signal, shut),
            (Ask::Leave, matches!(self.phase, Phase::Open | Phase::Closing | Phase::Closed) && self.current != self.last),
            (Ask::LetPass, timetable && to_pass),
            (Ask::Ahead, signals.is_some()),
            (Ask::Track, driving),
            (Ask::Limit, driving && self.speed > 0.),
            (Ask::Late, timetable),
        ];
        let mut out: Vec<Ask> = list.into_iter().filter(|a| a.1).map(|a| a.0).take(6).collect();
        let short = driving && self.speed == 0. && left > ARRIVAL_WINDOW && left < self.target_platform().half;
        let reports = [
            (Ask::Misplaced, own && (self.phase == Phase::Missed && self.speed == 0. || short)),
            (Ask::Door, own && matches!(self.phase, Phase::Open | Phase::Closed) && self.current != self.last),
            (Ask::Patient, (standing && self.phase == Phase::Open || driving) && self.current != self.last),
            (Ask::Debris, own && driving && self.speed > 0.),
        ];
        out.extend(reports.into_iter().filter(|a| a.1).map(|a| a.0));
        out
    }
    /// The driver calls control. False if that is not possible now or another
    /// talk of the driver's goes on.
    pub fn ask(&mut self, what: Ask) -> bool {
        let fits = self.asking().is_none() && self.asks().contains(&what);
        if let Some(radio) = self.radio.as_mut().filter(|_| fits) {
            radio.talk = Some(Talk { ask: what, due: None, looked: false });
        }
        fits
    }
    /// Let the driver ask to be let past a stop signal, or not.
    pub fn set_past_signals(&mut self, on: bool) {
        if let Some(radio) = &mut self.radio {
            radio.past_signals = on;
        }
    }
    /// What waits for its turn or is being talked about.
    pub fn asking(&self) -> Option<Ask> {
        let radio = self.radio.as_ref()?;
        radio.talk.map(|t| t.ask).or_else(|| radio.asked())
    }
    /// The driver has repeated the permission to pass a stop signal.
    pub(super) fn let_past(&mut self) {
        let (at, half) = (self.position, self.course.half_train);
        let next = self.signals.as_mut().and_then(Signals::grant);
        if let Some((next, radio)) = next.zip(self.radio.as_mut()) {
            radio.rules.push((Kind::Asked(Ask::PassRed), Rule::Slow { from: at, to: next - half, limit: Signals::SPECIAL }));
        }
    }
}
