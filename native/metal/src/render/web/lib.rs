//! 웹 장면을 그리는 렌더러. three.js의 WebGL 렌더러와 같은 규칙으로 그린다. 형상과 배치는
//! 웹 장면 묶음이나 이식한 Rust 장면에서 온다.
mod canvas;
mod environment;
mod film;
pub mod frame;
pub mod gate;
pub mod glsl;
pub mod gpu;
mod material;
mod native;
mod photos;
pub mod profile;
pub mod program;
pub mod scene;
pub mod scn;
pub mod skins;
#[cfg(feature = "oracle")]
pub mod swap;
#[cfg(feature = "oracle")]
pub mod swap_train;
pub mod texture;
pub mod tool;
pub mod warm;
