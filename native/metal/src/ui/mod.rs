//! What a window or a view passes to the interface, and how the interface
//! comes on top of the scene. The interface itself is the crate `seoul-ui`.
pub mod access;
pub mod event;
pub mod pass;
#[allow(unused_imports)] // only the iOS view
pub use seoul_ui::touch;
