//! What the touch controls read from the simulation, once per update.
//! Lengths in metres, speeds in m/s unless noted.
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Ride,
    Drive,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Open,
    Closing,
    Closed,
    Driving,
    Stopped,
    Opening,
    Missed,
    Derailed,
    End,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LimitKind {
    Line,
    Curve,
    Stop,
}
/// A place where the limit changes.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Change {
    pub at: f64,
    /// km/h
    pub limit: f64,
    pub kind: LimitKind,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Line {
    pub name: String,
    /// Label of the badge.
    pub short: String,
    /// "#rrggbb"
    pub color: String,
    pub cars: u32,
    /// Separate power and brake handles.
    pub twin: bool,
    pub code: String,
    #[serde(default)]
    pub operator: String,
    /// Series of the train, "3000호대".
    #[serde(default)]
    pub model: String,
}
/// A station in travel order.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Station {
    /// Position in the order of the line, the key of the timetable.
    pub i: i32,
    pub name: String,
    pub d: f64,
    /// 1 right, -1 left
    pub door_side: i8,
    #[serde(default)]
    pub code: String,
    /// Below the ground, negative above.
    #[serde(default)]
    pub depth: Option<f64>,
    /// Height of the rails.
    #[serde(default)]
    pub level: f64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Call {
    pub arrive: f64,
    pub depart: f64,
    /// The train which overtakes here.
    pub other: Option<String>,
}
/// Seconds of the day by `Station::i`.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Service {
    pub times: std::collections::BTreeMap<i32, Call>,
    pub passes: std::collections::BTreeMap<i32, f64>,
}
/// Fixed for the length of a trip.
#[derive(Clone, Debug, Deserialize)]
pub struct Journey {
    pub line: Line,
    pub stations: Vec<Station>,
    /// Stations with a stop, as indices of `stations`.
    pub calls: Vec<usize>,
    pub service: Option<Service>,
    /// The route has an AC/DC or signalling boundary.
    pub changeover: bool,
    pub changes: Vec<Change>,
    /// Height of the rails at 181 places from the first stop to the last.
    #[serde(default)]
    pub levels: Vec<f64>,
    /// Name of the station where the trip began.
    #[serde(default)]
    pub origin: String,
    /// Number and kind of the train of the timetable.
    #[serde(default)]
    pub train: Option<String>,
    /// "내선순환" or "응암순환", of a train that goes on after the last call.
    #[serde(default)]
    pub round: Option<String>,
}
impl Journey {
    /// Where the train goes, as passengers say it.
    pub fn bound(&self) -> String {
        self.round.clone().unwrap_or_else(|| format!("{}행", self.stations[self.last()].name))
    }
    pub fn last(&self) -> usize {
        self.calls.last().copied().unwrap_or(0)
    }
    /// Lines 2 to 8 have the dispatch board in the cab.
    pub fn board(&self) -> bool {
        matches!(self.line.code.as_bytes(), [b'K', b'2'..=b'8', ..])
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Changeover {
    pub power: String,
    pub signal: String,
    pub neutral: bool,
    pub traction_blocked: bool,
    pub distance: Option<f64>,
    pub notice: String,
    pub location: String,
    pub can_switch_power: bool,
    pub can_switch_signal: bool,
}
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Brakes {
    /// Share of the maximum service brake.
    pub regen: f64,
    pub air: f64,
    pub cut_out: bool,
}
/// Protection before the buffer stop of a terminus.
#[derive(Clone, Debug, Deserialize)]
pub struct Terminal {
    pub system: String,
    /// km/h
    pub limit: f64,
    pub braking: bool,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Score {
    pub name: String,
    pub error: f64,
    pub score: f64,
    /// Stopped by the automatic operation.
    #[serde(default)]
    pub automatic: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cause {
    Overspeed,
    Buffer,
    Collision,
}
/// The accident which ended the trip.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Fault {
    pub cause: Cause,
    pub position: f64,
    /// km/h, like the limit.
    pub speed: f64,
    pub limit: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Signal {
    /// Allowed speed in km/h, none when the way is free, 0 for stop.
    pub limit: Option<f64>,
    /// The warning sounds. The driver must brake.
    pub alarm: bool,
    /// The equipment brakes: with the service brake, or until it is confirmed
    /// with the handle in emergency.
    pub braking: bool,
    pub emergency: bool,
    /// 15 km/h past a stop signal.
    pub special: bool,
    /// Lamps beside the track, else a speed in the cab.
    pub lamps: bool,
    /// Metres to the train ahead.
    pub ahead: Option<f64>,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Radio {
    /// What was said last, by whom, and seconds since then.
    pub text: String,
    pub driver: bool,
    pub since: f64,
    /// It waits for the driver to repeat it.
    pub open: bool,
    /// Lines so far, to tell a new one.
    pub count: usize,
    /// How the orders were kept, 0 to 100.
    pub score: Option<f64>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trip {
    pub mode: Mode,
    pub phase: Phase,
    pub position: f64,
    pub speed: f64,
    /// -9 emergency, -8 to -1 service brake, 0 coast, 1 to 5 power
    pub notch: i32,
    /// 1 forward, 0 neutral, -1 reverse
    pub reverser: i32,
    /// The simulation lets it move.
    #[serde(default = "free")]
    pub reverser_free: bool,
    pub auto_doors: bool,
    /// Seconds left of the door buzzer.
    pub buzzer: f64,
    pub dwell: f64,
    pub headlight: bool,
    pub foglight: bool,
    pub cab_lamp: bool,
    pub ato: bool,
    pub ato_available: bool,
    pub can_dispatch: bool,
    pub traction_ready: bool,
    pub auto_braking: bool,
    pub driver_assist: bool,
    pub over_limit: bool,
    pub at_reverse_boundary: bool,
    /// Limits and advisories in km/h.
    pub line_speed: f64,
    pub reference: f64,
    pub suggested: f64,
    pub derail_limit: f64,
    pub derail_risk: f64,
    pub braking_distance: f64,
    pub terminal: Option<Terminal>,
    /// Indices of `Journey::stations`.
    pub current: usize,
    pub target: usize,
    pub elapsed: f64,
    /// Milliseconds since 1970 at the start, outside and by the timetable.
    pub environment_start: f64,
    pub clock: f64,
    /// Seconds of the day.
    pub service_time: f64,
    pub changeover: Option<Changeover>,
    pub brakes: Brakes,
    /// The last one is shown after an arrival.
    pub results: Vec<Score>,
    /// m/s. How much faster than the train the wheels turn, on wet rail.
    #[serde(default)]
    pub creep: f64,
    /// Shares of the cars whose wheels spin and slide.
    #[serde(default)]
    pub slipping: [f64; 2],
    /// The signals for this train, with other trains on the line.
    #[serde(default)]
    pub signal: Option<Signal>,
    /// The order of the control room.
    #[serde(default)]
    pub radio: Option<Radio>,
    /// Travelled since the start.
    #[serde(default)]
    pub distance: f64,
    /// Rise per metre.
    #[serde(default)]
    pub grade: f64,
    /// Height of the rails at the train.
    #[serde(default)]
    pub level: f64,
    #[serde(default)]
    pub fault: Option<Fault>,
    /// The timetable at the next station, or at this one while standing.
    #[serde(default)]
    pub timing: Option<Timing>,
    /// What the driver can ask the control room now. None without a radio.
    #[serde(default)]
    pub talk: Option<Talk>,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Talk {
    /// The radio is in use, so that nothing can be asked for the moment.
    pub busy: bool,
    pub topics: Vec<Topic>,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Topic {
    /// The same for a topic as long as the application runs.
    pub id: u8,
    pub label: String,
    /// The driver tells of a problem instead of asking.
    pub report: bool,
}
impl Talk {
    /// Questions or reports, in their order.
    pub fn page(&self, reports: bool) -> impl Iterator<Item = &Topic> {
        self.topics.iter().filter(move |t| t.report == reports)
    }
    /// There is something on the other page.
    pub fn turns(&self, reports: bool) -> bool {
        self.page(!reports).next().is_some()
    }
    /// The button which leads to the other page.
    pub fn turn(reports: bool) -> &'static str {
        if reports { "묻기" } else { "보고하기" }
    }
}
/// Times are seconds of the day, beyond 86400 after midnight.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Timing {
    pub station: String,
    /// The train stops there.
    pub stops: bool,
    /// Also when it passes.
    pub arrive: Option<f64>,
    /// Seconds of the stop.
    pub dwell: Option<f64>,
    /// The doors have to begin to close.
    pub close: Option<f64>,
    pub depart: Option<f64>,
    /// Seconds behind the timetable, negative before it.
    pub late: Option<f64>,
    /// Made from usual running times, not from a timetable.
    pub estimated: bool,
}
/// Trips written down before it was told.
fn free() -> bool {
    true
}
impl Trip {
    /// km/h
    pub fn velocity(&self) -> f64 {
        self.speed * 3.6
    }
    pub fn stopped(&self) -> bool {
        !matches!(self.phase, Phase::Driving | Phase::Missed | Phase::Derailed)
    }
    pub fn remaining(&self, j: &Journey) -> f64 {
        j.stations[self.target].d - self.position
    }
    pub fn progress(&self, j: &Journey) -> f64 {
        let (a, b) = (j.stations[self.current].d, j.stations[self.target].d);
        let span = if b == a { 1. } else { b - a };
        ((self.position - a) / span).clamp(0., 1.)
    }
    fn call<'a>(&self, j: &'a Journey, at: usize) -> Option<&'a Call> {
        j.service.as_ref()?.times.get(&j.stations[at].i)
    }
    /// Zero in a timetable means no time.
    pub fn departure(&self, j: &Journey) -> Option<f64> {
        self.call(j, self.current).map(|c| c.depart).filter(|&t| t != 0.)
    }
    pub fn arrival(&self, j: &Journey) -> Option<f64> {
        self.call(j, self.target).map(|c| c.arrive).filter(|&t| t != 0.)
    }
    pub fn overtaker<'a>(&self, j: &'a Journey) -> Option<&'a str> {
        self.call(j, self.current)?.other.as_deref()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    Cab,
    Passenger,
    Window,
    Exterior,
    Front,
    Drone,
    Free,
    Glide,
    /// Only after a derailment: beside the line, above it, and with the
    /// emergency services.
    Side,
    Top,
    Scene,
}
impl View {
    pub fn flying(self) -> bool {
        matches!(self, Self::Drone | Self::Free | Self::Glide)
    }
    /// Inside the saloon, where the passenger can walk about.
    pub fn riding(self) -> bool {
        matches!(self, Self::Passenger | Self::Window)
    }
    /// On foot or in the air as a person.
    pub fn person(self) -> bool {
        matches!(self, Self::Free | Self::Glide)
    }
}
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub struct Glide {
    pub speed: f64,
    pub height: f64,
}
/// The windscreen wipers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Wiper {
    /// 0 off, 1 with pauses, 2 slow, 3 fast
    pub step: u8,
    /// It rains or snows.
    pub wet: bool,
}
impl Wiper {
    pub fn on(self) -> bool {
        self.step > 0
    }
    pub fn name(self) -> &'static str {
        ["와이퍼", "와이퍼 간헐", "와이퍼 저속", "와이퍼 고속"][usize::from(self.step.min(3))]
    }
    /// One word, for the narrowest buttons.
    pub fn short(self) -> &'static str {
        self.name().rsplit(' ').next().unwrap_or_default()
    }
}
/// Settings and the camera, which the application owns.
#[derive(Clone, Debug, Deserialize)]
pub struct Scene {
    pub view: View,
    /// The cab camera looks at the dispatch board.
    #[serde(default)]
    pub dispatch: bool,
    pub car: u32,
    pub seated: bool,
    pub glide: Glide,
    /// The speed to fly at which was chosen, in km/h.
    #[serde(default)]
    pub pace: f64,
    /// Speed-up of time: 1, 2 or 4.
    pub rate: u32,
    pub muted: bool,
    /// Frames per second, when the counter is on.
    pub fps: Option<String>,
    /// Readings for developers, one per line, while they are on.
    #[serde(default)]
    pub debug: Vec<String>,
    /// Only Android and desktop systems can leave the full screen.
    pub fullscreen: bool,
    /// The device can be turned, and the screen be held one way.
    #[serde(default)]
    pub turns: bool,
    pub lefty: bool,
    /// Pulling the lever gives power, and the keys follow it.
    #[serde(default)]
    pub pull_power: bool,
    /// Show `Trip::timing`.
    #[serde(default)]
    pub times: bool,
    /// Instruments are hidden.
    pub hidden: bool,
    /// Show the result of the last stop.
    pub score: bool,
    /// A passenger can go straight to another station.
    #[serde(default)]
    pub moves: bool,
    /// Other routes which start from this station.
    pub branches: Vec<String>,
    /// What the station says, while it has no voice. One line per language.
    #[serde(default)]
    pub caption: String,
    #[serde(default)]
    pub wiper: Wiper,
}
