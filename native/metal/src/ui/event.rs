//! Input from UIKit for the thread which runs the game.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
    Cancel,
}

/// System settings which change how the controls look and move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Comfort {
    /// Reduce motion.
    pub still: bool,
    /// A screen reader runs, so nothing may fade away.
    pub steady: bool,
    /// Increase contrast.
    pub contrast: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A finger. `seconds` is any monotonic clock.
    Touch {
        phase: Phase,
        id: u32,
        x: f32,
        y: f32,
        seconds: f64,
    },
    /// Down and right are positive.
    Wheel { x: f64, y: f64, dx: f64, dy: f64, modifiers: u8 },
    /// `code` is the physical key (KeyboardEvent.code), `name` its meaning
    /// (KeyboardEvent.key). Modifiers: shift 1, control 2, option 4, command 8.
    Key {
        code: String,
        name: String,
        down: bool,
        repeat: bool,
        modifiers: u8,
    },
    /// Text for the focused field, and a syllable still being composed.
    Text(String),
    Compose(String),
    /// What the system keyboard made of the whole field.
    Replace(String),
    /// Leave the focused field.
    Done,
    /// Held keys and buttons are released.
    Blur,
    Visible(bool),
    Comfort(Comfort),
}
