//! What assistive technology and interface tests see of the interface.
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Element {
    /// Stable while the element exists.
    pub id: u32,
    /// button, link, field, select, range, toggle or text.
    pub kind: &'static str,
    pub label: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// Left, top, width and height in points.
    pub rect: [f32; 4],
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
    /// Pressed, chosen or switched on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub on: bool,
    /// Has to be scrolled into view first.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

/// The text field which has the focus, for the system keyboard.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Field {
    /// text, search or time.
    pub kind: String,
    pub value: String,
    pub rect: [f32; 4],
}
