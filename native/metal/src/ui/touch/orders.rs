//! What the signals, the wheels and the control room ask for, in words for
//! small and large windows.
use super::trip::{Mode, Phase, Trip};

/// What the driver should do now, for the key beside the hint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Nothing but waiting or holding the speed.
    Heed,
    Brake,
    /// The handle in emergency, which confirms a stop by the signals.
    Confirm,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// The signals allow less than the track.
    Calm,
    /// Wheels spin or slide.
    Slip,
    Alarm,
}
#[derive(Debug, PartialEq)]
pub struct Notice {
    pub state: String,
    pub hint: String,
    pub tone: Tone,
    pub ask: Ask,
}

/// Past a stop signal, in km/h.
const SPECIAL: f64 = 15.;

/// Allowed by the signals in whole km/h, so that a curve of braking does not
/// show decimals.
pub fn allowed(t: &Trip) -> Option<f64> {
    let s = t.signal.as_ref().filter(|_| t.mode == Mode::Drive)?;
    let limit = s.limit.map(f64::floor);
    if s.special { Some(limit.map_or(SPECIAL, |l| l.min(SPECIAL))) } else { limit }
}

pub fn notice(t: &Trip) -> Option<Notice> {
    let say = |state: String, hint: &str, tone, ask| Some(Notice { state, hint: hint.into(), tone, ask });
    let still = t.speed < 0.035;
    let signal = t.signal.as_ref();
    if t.mode == Mode::Ride {
        // Passengers only wonder why they stand between stations.
        let waits = still && t.phase == Phase::Driving && signal.is_some_and(|s| s.limit == Some(0.));
        return if waits { say("신호 대기".into(), "", Tone::Calm, Ask::Heed) } else { None };
    }
    if signal.is_some_and(|s| s.emergency) {
        let (hint, ask) = if still { ("노치를 비상 위치에 놓아 비상제동을 푸세요", Ask::Confirm) } else { ("정차 후 비상 위치로 해제", Ask::Heed) };
        return say("신호 비상제동".into(), hint, Tone::Alarm, ask);
    }
    if !matches!(t.phase, Phase::Closed | Phase::Driving) {
        return None;
    }
    let limit = allowed(t);
    if let Some(s) = signal.filter(|s| s.braking || s.alarm) {
        let to = match limit {
            Some(l) if l > 0. => format!("신호 허용 {l} km/h"),
            _ => "정지 신호".into(),
        };
        return if s.braking { say("신호 제동".into(), &to, Tone::Alarm, Ask::Heed) } else { say("신호 경보".into(), &format!("제동하세요 · {to}"), Tone::Alarm, Ask::Brake) };
    }
    let [spin, slide] = t.slipping;
    if t.phase == Phase::Driving && (spin > 0. || slide > 0.) {
        // The automatic operation and the emergency brake take no advice.
        let own = !t.ato && !t.auto_braking && t.notch != -9;
        return if spin >= slide {
            say("공전".into(), if own && t.notch > 0 { "바퀴가 헛돕니다 · 노치를 낮추세요" } else { "" }, Tone::Slip, Ask::Heed)
        } else {
            say("활주".into(), if own && t.notch < 0 { "바퀴가 미끄러집니다 · 제동을 한 단계 늦추세요" } else { "" }, Tone::Slip, Ask::Heed)
        };
    }
    let signal = signal?;
    if signal.special {
        return say(format!("특수 운전 {SPECIAL} km/h"), "다음 신호까지 15 km/h 이하로 운전하세요", Tone::Calm, Ask::Heed);
    }
    let limit = limit.filter(|&l| l < t.line_speed)?;
    let place = if signal.lamps { "신호" } else { "차내 신호" };
    let ahead = signal.ahead.map_or_else(String::new, |m| {
        if m >= 1000. { format!(" · 앞차 {:.1} km", m / 1000.) } else { format!(" · 앞차 {} m", (m / 10.).round() * 10.) }
    });
    if limit > 0. {
        return say(format!("{place} {limit} km/h{ahead}"), "", Tone::Calm, Ask::Heed);
    }
    say(format!("정지 신호{ahead}"), if still { "신호가 바뀔 때까지 기다리세요" } else { "" }, Tone::Calm, Ask::Heed)
}

/// The last words on the radio.
#[derive(Debug, PartialEq)]
pub struct Call<'a> {
    pub who: &'static str,
    pub text: &'a str,
    /// The driver has to repeat it.
    pub open: bool,
}
/// `rate` is the speed-up of time: the words stay as long as it takes to read
/// them.
pub fn call(t: &Trip, rate: u32) -> Option<Call<'_>> {
    let r = t.radio.as_ref().filter(|r| !r.text.is_empty())?;
    let stay = (3. + 0.09 * r.text.chars().count() as f64).min(10.) * f64::from(rate.max(1));
    let who = if r.driver { "기관사" } else { "관제" };
    (r.open || r.since < stay).then_some(Call { who, text: &r.text, open: asks(t) })
}
/// The button to repeat an order is there. For passengers the driver answers.
pub fn asks(t: &Trip) -> bool {
    t.mode == Mode::Drive && t.radio.as_ref().is_some_and(|r| r.open)
}
