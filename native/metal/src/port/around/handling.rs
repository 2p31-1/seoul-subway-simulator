//! Wheels that slip on wet rail, and what the signal equipment says in the cab.

/// Creep is the speed of the rims over that of the train, in m/s: spinning
/// above 0, sliding below.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grip {
    /// Of the nearest motor car, whose motors turn with it.
    pub motor: f64,
    /// Of the listener's car.
    pub wheels: f64,
    /// Metres which locked wheels were dragged on this trip.
    pub flat: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Signal {
    /// Faster than allowed.
    pub alarm: bool,
    /// Allowed speed in km/h, 0 without such equipment.
    pub limit: f64,
    /// The cab shows it, and tells when it changes.
    pub shown: bool,
}

/// The wipers of the windscreen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wiper {
    /// Way of the blade: 0 where it rests, 1 where it turns back.
    pub at: f64,
    /// 0 on wet glass, 1 where nothing is left to wipe.
    pub dry: f64,
}
