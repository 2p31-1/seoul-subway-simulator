//! Input for the page, independent of the window system and of what runs
//! the page. AppKit, UIKit and recorded sessions all produce these.
use super::gesture::Phase;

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
    /// Mouse or a synthesised pointer, in CSS pixels.
    Pointer {
        event: &'static str,
        x: f64,
        y: f64,
        buttons: u8,
        id: u32,
        kind: &'static str,
    },
    /// A finger. `seconds` is any monotonic clock.
    Touch {
        phase: Phase,
        id: u32,
        x: f32,
        y: f32,
        seconds: f64,
    },
    /// DOM deltas: down and right are positive.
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

pub fn quoted(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}

impl Event {
    /// The call on the page while the web code still runs it. Touches go
    /// through `Touches` first and, like the system settings, have none of
    /// their own.
    pub fn script(&self) -> String {
        match self {
            Self::Pointer { event, x, y, buttons, id, kind } => {
                format!("game.cursor=ui.pointer('{event}',{x},{y},{buttons},{id},'{kind}')")
            }
            Self::Touch { .. } | Self::Comfort(_) => String::new(),
            Self::Wheel { x, y, dx, dy, modifiers } => format!("ui.wheel({x},{y},{dx},{dy},{modifiers})"),
            Self::Key { code, name, down, repeat, modifiers } => {
                let code = quoted(code);
                if *down {
                    // Fields and open lists see a key first, then the game.
                    let name = quoted(name);
                    format!("ui.key({code},{name},{modifiers})||game.key({code},true,{repeat},{modifiers})")
                } else {
                    format!("game.key({code},false,false,{modifiers})")
                }
            }
            Self::Text(text) => format!("ui.text({})", quoted(text)),
            Self::Compose(text) => format!("ui.compose({})", quoted(text)),
            Self::Replace(text) => format!("ui.replace({})", quoted(text)),
            Self::Done => "ui.done()".into(),
            Self::Blur => "game.blur()".into(),
            Self::Visible(on) => format!("game.visibility({on})"),
        }
    }
}
