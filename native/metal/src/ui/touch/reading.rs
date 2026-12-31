//! Words and numbers of the touch controls: `Hud.update` of src/hud.ts as
//! far as the phone layout shows it.
use super::{
    guide::{self, Basis, round},
    orders::{self, Ask, Tone},
    trip::{Journey, LimitKind, Mode, Phase, Scene, Trip},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Power,
    Coast,
    Brake,
}
#[derive(Debug, Default, PartialEq)]
pub struct PassRow {
    pub name: String,
    pub distance: String,
    pub time: String,
    /// Close enough to show without a tap.
    pub near: bool,
}
#[derive(Debug, Default, PartialEq)]
pub struct LimitRow {
    pub kind: String,
    pub limit: String,
    pub notice: &'static str,
    pub distance: String,
    pub near: bool,
}
#[derive(Debug, PartialEq)]
pub struct Alert {
    pub location: String,
    pub distance: String,
    pub notice: String,
    pub blocked: bool,
}
#[derive(Debug, PartialEq)]
pub struct Reading {
    pub destination: String,
    /// Word before the next stop.
    pub when: &'static str,
    pub next: String,
    pub meters: String,
    pub guided: bool,
    pub pass: Option<PassRow>,
    pub limit_ahead: Option<LimitRow>,
    pub times: Option<Times>,
    pub progress: f64,
    pub speed: String,
    /// Filled share of the bar.
    pub gauge: f64,
    pub limit: String,
    pub overspeed: bool,
    pub approach: bool,
    pub ideal: String,
    pub braking: String,
    pub watch: String,
    pub notch: String,
    pub control: Control,
    pub state: String,
    pub alarm: bool,
    /// The lamp for wheels which spin or slide.
    pub slip: bool,
    /// `state` tells of the signals or the wheels.
    pub notable: bool,
    /// The hint is theirs, and what it asks for.
    pub ask: Option<Ask>,
    pub buzzing: bool,
    /// Share of the risk of derailment, when there is one.
    pub risk: f64,
    pub hint: String,
    /// The hint asks for the brake.
    pub brake: bool,
    /// The hint is only a time, which waits for a tap.
    pub timing: bool,
    pub alert: Option<Alert>,
    pub door: &'static str,
    pub door_icon: &'static str,
    pub door_enabled: bool,
    pub ato_enabled: bool,
    pub direction_locked: bool,
    pub power_enabled: bool,
    pub lever_enabled: bool,
    pub ride_info: String,
    pub regen_state: &'static str,
    pub regen_level: String,
    pub air_level: String,
}

/// The timetable at the next station in words, at most two lines.
#[derive(Clone, Debug, PartialEq)]
pub struct Times {
    /// Names, which may be empty, with their values.
    pub first: Vec<(&'static str, String)>,
    pub second: Vec<(&'static str, String)>,
    pub late: Option<(String, Punctual)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Punctual {
    Early,
    OnTime,
    Late,
}
impl Punctual {
    pub fn color(self) -> crate::canvas::color::Color {
        super::draw::rgb(match self {
            Self::Early => 0xc4e2ff,
            Self::OnTime => 0x85e5d3,
            Self::Late => 0xffc371,
        })
    }
}
fn lasting(seconds: f64) -> String {
    match round(seconds) as i64 {
        s if s < 60 => format!("{s}초"),
        s if s % 60 == 0 => format!("{}분", s / 60),
        s => format!("{}분 {}초", s / 60, s % 60),
    }
}
/// `next` is written large already, `distance` belongs to the station to pass.
fn times(t: &Trip, next: &str, distance: Option<&str>) -> Option<Times> {
    let w = t.timing.as_ref()?;
    let mut first = vec![];
    if w.estimated {
        first.push(("", "추정".to_owned()));
    }
    let named = w.station != next;
    if !w.stops {
        first.push(("통과", w.station.clone()));
        first.extend(distance.map(|d| ("", d.to_owned())));
        first.extend(w.arrive.map(|a| ("", clock(a))));
    } else if t.stopped() {
        first.extend(named.then(|| ("정차 중", w.station.clone())));
    } else {
        first.extend(named.then(|| ("정차", w.station.clone())));
        first.extend(w.arrive.map(|a| ("도착", clock(a))));
    }
    let mut second = vec![];
    if w.stops {
        second.extend(w.dwell.filter(|&d| d > 0.).map(|d| ("정차", lasting(d))));
        second.extend(w.close.map(|c| ("문 닫기", clock(c))));
        second.extend(w.depart.map(|d| ("출발", clock(d))));
    }
    let late = w.late.filter(|l| l.is_finite()).map(|l| match round(l) {
        0. => ("정시".to_owned(), Punctual::OnTime),
        s if s > 0. => (lasting(s) + " 늦음", Punctual::Late),
        s => (lasting(-s) + " 빠름", Punctual::Early),
    });
    let some = late.is_some() || !second.is_empty() || first.len() > usize::from(w.estimated);
    some.then_some(Times { first, second, late })
}

/// `toFixed`: ties go away from zero.
pub fn fixed(v: f64, digits: usize) -> String {
    let scale = 10f64.powi(digits as i32);
    let scaled = v.abs() * scale;
    // Rust rounds exact ties to even. They only exist in binary fractions.
    let tie = scaled.fract() == 0.5 && scaled / scale == v.abs();
    let size = if tie { (scaled + 0.5).floor() / scale } else { v.abs() };
    format!("{}{size:.digits$}", if v < 0. { "-" } else { "" })
}
fn whole(v: f64) -> String {
    format!("{}", round(v) as i64)
}
/// "12:34:56" of seconds of the day.
pub fn clock(seconds: f64) -> String {
    let s = ((seconds * 1000.).trunc() / 1000.).floor().rem_euclid(86400.) as u32;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
fn ahead(m: f64) -> String {
    if m >= 1000. {
        fixed(m / 1000., 2) + " km"
    } else if m < 10. {
        fixed(m, 1) + " m"
    } else {
        format!("{} m", m.ceil() as i64)
    }
}
fn km(m: f64) -> String {
    if m >= 1000. { fixed(m / 1000., 1) + " km" } else { whole(m) + " m" }
}
fn share(v: f64) -> String {
    if v > 0. && v < 0.01 { "<1%".into() } else { whole(v * 100.) + "%" }
}
/// A limit prints without decimals it does not have.
fn plain(v: f64) -> String {
    format!("{v}")
}
/// km/h in reverse
const REVERSE: f64 = 25.;

fn missed_hint(ato: bool, notch: i32, reverser: i32) -> String {
    if ato {
        return "ATO · 후진 가능 여부 확인 중".into();
    }
    let coast = if notch > 0 { "노치 N → " } else { "" };
    let back = if reverser == -1 { "" } else { "역전기 후진 → " };
    format!("{coast}{back}역행으로 정차 위치까지 이동하세요")
}

#[test]
fn overrun_ato_does_not_ask_for_a_manual_reversal() {
    assert_eq!(missed_hint(true, -9, 1), "ATO · 후진 가능 여부 확인 중");
    assert_eq!(missed_hint(false, 4, 1), "노치 N → 역전기 후진 → 역행으로 정차 위치까지 이동하세요");
    assert_eq!(missed_hint(false, 0, -1), "역행으로 정차 위치까지 이동하세요");
}

fn direction(j: &Journey, t: &Trip) -> Option<String> {
    if t.mode != Mode::Drive {
        return None;
    }
    let cue = |s: &str| Some(s.to_owned());
    if t.buzzer > 0. {
        return cue("문 닫힘 부저가 끝나면 출발하세요");
    }
    if t.auto_doors && t.phase == Phase::Open {
        return cue("자동문 · 닫힘 대기");
    }
    if (t.auto_doors || t.ato) && t.phase == Phase::Stopped {
        return cue("자동문 · 열림 대기");
    }
    if t.phase == Phase::Missed {
        return Some(missed_hint(t.ato, t.notch, t.reverser));
    }
    if !matches!(t.phase, Phase::Closed | Phase::Driving) {
        return None;
    }
    if t.phase == Phase::Closed && t.notch > 0 {
        return cue("노치를 N으로 되돌린 뒤 출발하세요");
    }
    if t.reverser == 0 {
        return cue("운전 방향을 선택하세요");
    }
    if t.reverser != -1 {
        return None;
    }
    if t.at_reverse_boundary {
        let why = if t.position <= j.stations[t.current].d {
            "출발역 뒤로 이동할 수 없습니다"
        } else {
            "더 후진할 수 없습니다"
        };
        return Some(format!("{why} · 전진을 선택하세요"));
    }
    Some(format!("후진 중 · 제한 {REVERSE} km/h"))
}

/// Seconds of the day on the clock of the trip.
pub fn now(j: &Journey, t: &Trip) -> f64 {
    let origin = if j.service.is_none() { t.environment_start } else { t.clock };
    origin / 1000. + 32400. + t.elapsed
}
pub fn read(j: &Journey, t: &Trip, scene: &Scene) -> Reading {
    let (d, v) = (t.remaining(j), t.velocity());
    let ride = t.mode == Mode::Ride;
    let now = now(j, t);
    let guide = (!ride).then(|| guide::read(j, t, now));
    let signal = t.terminal.as_ref().filter(|_| !ride);
    let stopped = t.stopped();
    let current = &j.stations[t.current];
    let destination = if guide.is_some() && stopped {
        format!("{} 정차 중", current.name)
    } else {
        j.bound()
    };
    let reversing = t.reverser == -1 && t.phase == Phase::Driving;
    let risk = guide.as_ref().map_or(0., |g| g.risk);
    let limit = if reversing { REVERSE } else { guide.as_ref().map_or(t.line_speed, |g| g.limit) };
    let limit = orders::allowed(t).map_or(limit, |l| l.min(limit));
    let ideal = round(limit.min(t.reference));
    let arrived = t.current == j.last();
    let target = if arrived { current } else { &j.stations[t.target] };
    let shown = if stopped && guide.is_none() { current } else { target };
    // Passengers go on where it goes round. For a driver the trip ends there.
    let ends = !ride || j.round.is_none();
    let when = if arrived && ends {
        "종착역"
    } else if guide.is_some() {
        "정차 목표"
    } else if stopped || arrived {
        "정차 중"
    } else if d < 160. {
        "잠시 후"
    } else {
        "다음"
    };
    let meters = if arrived {
        "도착".into()
    } else if guide.is_some() {
        ahead(d.abs()) + if d < 0. { " 초과" } else { "" }
    } else if stopped {
        format!("다음 · {}", target.name)
    } else {
        km(d.abs())
    };
    let pass = guide.as_ref().and_then(|g| g.pass.as_ref()).map(|p| PassRow {
        name: p.name.to_owned(),
        distance: ahead(p.distance),
        time: match p.basis {
            Basis::Timetable => "목표 ",
            Basis::Estimate => "추정 목표 ",
            Basis::Forecast => "도달 예상 ",
        }
        .to_owned()
            + &clock(p.time),
        near: p.distance < 1500.,
    });
    let passed = |p: &PassRow| t.timing.as_ref().is_some_and(|w| !w.stops && w.station == p.name);
    let times = scene.times.then(|| times(t, &shown.name, pass.as_ref().filter(|p| passed(p)).map(|p| p.distance.as_str()))).flatten();
    // Both tell of the station to pass.
    let pass = pass.filter(|p| times.is_none() || !passed(p));
    let limit_ahead = guide.as_ref().and_then(|g| g.next.as_ref()).map(|n| {
        let notice = if signal.is_some_and(|s| s.braking) {
            "신호 제동"
        } else if n.decelerate {
            "감속 예고"
        } else {
            ""
        };
        LimitRow {
            kind: match signal {
                Some(s) => format!("{} 정지", s.system),
                None if n.kind == LimitKind::Curve => "곡선 제한".into(),
                None => "다음 제한".into(),
            },
            limit: plain(n.limit) + " km/h",
            notice,
            distance: if signal.is_some() { String::new() } else { ahead(n.distance) + " 앞" },
            near: !notice.is_empty() || n.distance < 700.,
        }
    });
    let notice = orders::notice(t);
    let overspeed = risk > 0.
        || t.speed > 0. && t.signal.as_ref().is_some_and(|s| !ride && (s.alarm || s.braking))
        || t.phase == Phase::Driving && if signal.is_some() { v > limit } else { t.over_limit };

    let buzzing = t.buzzer > 0.;
    let side = match (t.phase, current.door_side > 0) {
        (Phase::Open | Phase::Opening, true) => "오른쪽 ",
        (Phase::Open | Phase::Opening, false) => "왼쪽 ",
        _ => "",
    };
    let state = if risk > 0. {
        "감속 · 탈선 위험".into()
    } else if buzzing {
        format!("{side}문 닫힘 부저 {}초", fixed((t.buzzer * 10.).ceil() / 10., 1))
    } else if let Some(n) = &notice {
        n.state.clone()
    } else {
        let label = if reversing {
            if t.at_reverse_boundary { "후진 한계" } else { "후진 중" }
        } else if t.ato {
            match (t.phase, t.auto_braking) {
                (Phase::Closed, _) => "ATO 출발 대기",
                (_, true) => "ATO 제동",
                _ => "ATO 운전",
            }
        } else {
            match t.phase {
                Phase::Driving if t.auto_braking => "자동 제동",
                Phase::Driving if ride => "자동 운전",
                Phase::Driving => "수동 운전",
                Phase::Open => "출입문 열림",
                Phase::Closing => "출입문 닫는 중",
                Phase::Closed => "출발 준비 완료",
                Phase::Stopped => "정차",
                Phase::Opening => "출입문 여는 중",
                Phase::Missed => "정차 위치 초과",
                Phase::Derailed => "Derailed",
                Phase::End if !ends => "정차",
                Phase::End => "종착역",
            }
        };
        format!("{side}{label}")
    };

    let blocked = t.changeover.as_ref().filter(|c| c.traction_blocked && !c.neutral);
    let brake = t.phase == Phase::Driving
        && v > ideal + 2.
        && !t.driver_assist
        && !t.ato
        && !signal.is_some_and(|s| s.braking);
    let due = if stopped { t.departure(j) } else { t.arrival(j) };
    let timing = due.map_or_else(String::new, |due| {
        let other = t.overtaker(j).filter(|o| stopped && !o.is_empty());
        let late = if t.service_time > due {
            format!(" · {}초 지연", (t.service_time - due).floor() as i64)
        } else {
            String::new()
        };
        format!(
            "{}{}{}{late}",
            other.map_or_else(String::new, |o| format!("{o} 대피 · ")),
            if stopped { "출발 " } else { "도착 " },
            clock(due)
        )
    });
    // Emergency braking comes before the direction, the rest after it.
    let wanted = notice.as_ref().filter(|n| !n.hint.is_empty());
    let first = wanted.is_some() && t.signal.as_ref().is_some_and(|s| s.emergency);
    let direction = direction(j, t).filter(|_| !first);
    let ask = wanted.filter(|_| direction.is_none()).map(|n| n.ask);
    let hint = direction.or_else(|| wanted.map(|n| n.hint.clone())).unwrap_or_else(|| match t.phase {
        _ if ride => timing.clone(),
        Phase::Open => "출입문을 닫아 주세요".into(),
        Phase::Closing => "출입문 닫는 중".into(),
        Phase::Closed => blocked.map_or_else(|| "가속해 출발하세요".into(), |c| c.notice.clone()),
        Phase::Stopped => "출입문을 열어 주세요".into(),
        Phase::Driving if t.speed < 0.035 && d < 20. => format!("정차 위치까지 {} m", fixed(d, 1)),
        Phase::Driving if brake => format!("제동 목표 {ideal} km/h"),
        _ => timing.clone(),
    });

    let missed = t.phase == Phase::Missed;
    let available = t.phase != Phase::End;
    // The power side also releases the brake one notch at a time.
    let inhibited = t.notch >= 0
        && (blocked.is_some()
            || t.reverser == 0
            || t.at_reverse_boundary
            || missed && t.reverser != -1
            || !t.traction_ready);
    let alert = t.changeover.as_ref().filter(|c| !c.notice.is_empty()).map(|c| Alert {
        location: c.location.clone(),
        distance: if blocked.is_some() {
            "역행 차단".into()
        } else {
            c.distance.filter(|&d| d > 0.).map_or_else(String::new, |d| format!("{} m", d.ceil() as i64))
        },
        notice: c.notice.clone(),
        blocked: blocked.is_some(),
    });
    Reading {
        destination,
        when,
        next: shown.name.clone(),
        meters,
        guided: guide.is_some(),
        pass,
        limit_ahead,
        times,
        progress: if arrived { 1. } else { t.progress(j) },
        speed: whole(v + t.creep * 3.6),
        gauge: ((v + t.creep * 3.6) / limit.max(80.)).min(1.),
        limit: plain(limit),
        overspeed,
        approach: !ride && t.phase == Phase::Driving && d < t.braking_distance * 1.6 + 60.,
        ideal: whole(ideal),
        braking: format!("제동 거리 {} m", whole(t.braking_distance)),
        watch: clock(now),
        notch: match t.notch {
            -9 => "EB".into(),
            0 => "N".into(),
            n if n < 0 => format!("B{}", -n),
            n => format!("P{n}"),
        },
        control: match t.notch {
            0 => Control::Coast,
            n if n < 0 => Control::Brake,
            _ => Control::Power,
        },
        state,
        alarm: missed || overspeed || notice.as_ref().is_some_and(|n| n.tone == Tone::Alarm),
        slip: notice.as_ref().is_some_and(|n| n.tone == Tone::Slip),
        notable: notice.is_some(),
        ask,
        buzzing,
        risk,
        timing: hint == timing,
        brake,
        hint,
        alert,
        door: match t.phase {
            Phase::Open => "문 닫기",
            Phase::Driving | Phase::Missed => "출입문 잠김",
            Phase::Closing => "닫는 중",
            Phase::Opening => "여는 중",
            _ => "문 열기",
        },
        door_icon: if t.phase == Phase::Open { "DoorClosed" } else { "DoorOpen" },
        door_enabled: matches!(t.phase, Phase::Open | Phase::Closed | Phase::Stopped),
        ato_enabled: t.ato || t.can_dispatch && !buzzing,
        direction_locked: !t.reverser_free,
        power_enabled: available && !inhibited,
        lever_enabled: available,
        ride_info: if t.phase == Phase::Open {
            format!("출발까지 {}초", (t.dwell.max(0.) + 4.5).ceil() as i64)
        } else {
            "정차역 보기".into()
        },
        regen_state: if t.brakes.cut_out {
            "개방"
        } else if t.brakes.regen > 0. {
            "작동"
        } else {
            "대기"
        },
        regen_level: share(t.brakes.regen),
        air_level: share(t.brakes.air),
    }
    .for_scene(scene)
}
impl Reading {
    /// The sky is free of hints while gliding.
    fn for_scene(mut self, scene: &Scene) -> Self {
        if scene.view == super::trip::View::Glide {
            self.hint.clear();
            self.ask = None;
        }
        self
    }
}
