//! src/seoul/dynamics.ts
//!
//! The web steps with the WebAssembly build of `native/core`, so this is the
//! same code. Speeds in m/s, ratings in km/h/s.
pub use rail_core::{acceleration, resistance, rolling, slew, traction, travel, velocity};
