//! What a window tells the thread which runs the game.
use crate::ui::event::Event;

// They only come from the iOS view.
#[allow(dead_code)]
pub enum Order {
    Event(Event),
    /// Safe area of a touch screen. The next size takes it up.
    Insets([f32; 4]),
    /// Whether the device plays, or a call has taken it.
    Audible(bool),
    /// The system wants memory back.
    LowMemory,
    /// How many times as bright as white the display can be, now and at best.
    Headroom([f64; 2]),
    /// Height of the system keyboard.
    Keyboard(f32),
    /// Whether updates list the elements of the interface.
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
}
