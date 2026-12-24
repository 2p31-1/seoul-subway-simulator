//! What a window tells the thread which runs the game.
use crate::ui::event::Event;

// Some only reach the web code, others only come from the iOS view.
#[allow(dead_code)]
pub enum Order {
    /// Input, as a JavaScript statement.
    Script(String),
    Event(Event),
    /// Safe area of a touch screen. The next size takes it up.
    Insets([f32; 4]),
    /// Whether the device plays, or a call has taken it.
    Audible(bool),
    /// Height of the system keyboard.
    Keyboard(f32),
    /// Whether updates list the elements of the page.
    Describe(bool),
    /// The user chose this file, or sent it to the app without being asked.
    File {
        path: std::path::PathBuf,
        asked: bool,
    },
    /// Scroll an element into view.
    Show(u32),
    Size {
        width: u32,
        height: u32,
        scale: f64,
    },
    /// Send the whole interface again.
    Repaint,
    /// Seconds of page time and the wall clock in milliseconds.
    Tick {
        dt: f64,
        wall: f64,
    },
    /// Like Tick, and the value of an expression afterwards.
    Ask(String),
}
