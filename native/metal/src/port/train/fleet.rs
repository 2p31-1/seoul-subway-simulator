//! src/train/fleet.ts (only the type so far)

/// Metres. Pitch is the nominal space per car, width the bodyshell
/// (excluding marker lights), height the roof (excluding HVAC housings and
/// pantographs).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrainSpec {
    pub code: String,
    pub series: String,
    pub count: f64,
    pub length: f64,
    pub width: f64,
    pub height: f64,
    pub floor: f64,
    pub gauge: f64,
    pub wire: f64,
    pub doors: Vec<f64>,
    pub door_width: f64,
    /// Enamel, waist band, secondary stripe, seats, backrest, deck, grab handles.
    pub body: f64,
    pub band: f64,
    pub accent: f64,
    pub seat: f64,
    pub back: f64,
    pub deck: f64,
    pub grip: f64,
    pub number: String,
}
