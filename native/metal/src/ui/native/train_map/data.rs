//! Read-only traffic for a single pause. Indices into this snapshot, rather
//! than train numbers or labels, identify trains in all three views.

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    /// Indices into the existing Catalog, with the player's branch first.
    pub routes: Vec<usize>,
    /// Includes the day plan. Only trains with a position are on the map.
    pub trains: Vec<Train>,
    pub player: usize,
    /// Seconds since the start of the service date (may exceed 86400).
    pub now: f64,
    pub holiday: bool,
    /// Runs on this branch are estimated from intervals.
    pub estimated: bool,
    /// A published timetable could not be read. Do not invent headways.
    pub timetable_missing: bool,
    /// Only part of this trip has been observed, e.g. after loading a save.
    pub partial_history: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Role {
    Player,
    Ahead,
    Behind,
    Meeting,
    Passing,
    #[default]
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    Player,
    Signal,
    Scene,
    #[default]
    Timetable,
    Interval,
}

#[derive(Clone, Debug, Default)]
pub struct Train {
    pub route: usize,
    pub number: String,
    pub kind: String,
    pub dest: String,
    pub dir: i8,
    /// Metres east and south. None for a plan outside its operating hours.
    pub pos: Option<[f64; 2]>,
    /// Metres on the catalog route, in ascending station order.
    pub d: f64,
    /// Metres per second.
    pub speed: Option<f64>,
    /// Seconds. An unknown delay is not zero.
    pub delay: Option<f64>,
    /// The reference time or the signal's arrival prediction was inferred.
    pub delay_estimated: bool,
    /// Centre-to-centre metres, and planned seconds at a common stop.
    pub gap: Option<f64>,
    pub headway: Option<f64>,
    /// Next visit in calls, including passes.
    pub next: Option<usize>,
    pub role: Role,
    pub source: Source,
    /// Internal trajectory on a line without a timetable. Never a train number.
    pub interval_id: Option<usize>,
    pub calls: Vec<Call>,
    /// Actual [service second, route distance], separated by NaN at gaps.
    pub history: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, Default)]
pub struct Call {
    /// Zero-based stop in the catalog route. A stop can occur several times.
    pub stop: usize,
    pub d: f64,
    pub pass: bool,
    pub arr: Option<f64>,
    /// Departure, or time of passage for a through train.
    pub dep: Option<f64>,
    pub estimated: bool,
    pub actual_arr: Option<f64>,
    pub actual_dep: Option<f64>,
    pub platform: Option<String>,
    pub door: Option<String>,
    pub track: Option<String>,
    /// km/h on this road at this call.
    pub limit: Option<f64>,
    pub other: Option<String>,
}
