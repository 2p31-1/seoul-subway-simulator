//! Layout, text and painting shared by every screen.
#[cfg(test)]
pub mod check;
pub(crate) mod inline;
pub mod layout;
pub mod motion;
pub mod paint;
pub mod pan;
pub mod style;
pub mod widget;
pub(crate) mod write;
pub use layout::{Field, Fit, Node, Picture, Shape, Span, Stroke, Tree};
pub use pan::{Pan, Room, Trace, pulls};
pub use paint::{Glass, Painter, Patch, Shade};
pub use widget::{Hands, Ui};
