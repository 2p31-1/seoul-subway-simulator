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
    /// The cab shows speed codes, and tells when another one comes.
    pub shown: bool,
}

/// The couplers met those of a train ahead, too slowly for an accident.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bump {
    /// Tells one blow from the next, in seconds.
    pub at: f64,
    /// In km/h.
    pub speed: f64,
    /// Between the front and the listener.
    pub cars: usize,
}

/// The screen doors beside the listener, while the train is being shut.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gate {
    /// Seconds since the doors were told to close.
    pub since: f64,
    /// They sound a note before they move and a reed when they have met.
    pub note: bool,
    /// 1 on the platform beside them, less in the train.
    pub near: f64,
}

/// The wipers of the windscreen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wiper {
    /// Way of the blade: 0 where it rests, 1 where it turns back.
    pub at: f64,
    /// 0 on wet glass, 1 where nothing is left to wipe.
    pub dry: f64,
}
