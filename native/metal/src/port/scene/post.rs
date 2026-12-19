//! src/scene/post.ts
//!
//! `Film` only drives the GPU, so it lives with the renderer: the passes in
//! `render/web/film.rs` and the cross-fade of reflections (`blendProbe`) in
//! `render/web/environment.rs`. Both run the GLSL of post.ts, translated
//! when the app is built. The scene side sets exposure and daylight alone.
