//! Where frames go: a winit window (macOS app), a host-owned UIKit view or
//! CAMetalLayer (iOS shell), or nothing (captures and tests).
// Public API for the iOS host; the desktop binary uses only part of it.
#![allow(dead_code)]

use std::{ffi::c_void, fmt, ptr::NonNull, sync::Arc, time::Duration};
use wgpu::{self as g, rwh};
use winit::window::Window;

#[derive(Clone)]
pub enum SurfaceSource {
    Window(Arc<Window>),
    /// A `UIView *`. wgpu adds a CAMetalLayer sublayer that follows the
    /// view's bounds and contentsScale.
    UiView(NonNull<c_void>),
    /// A `CAMetalLayer *` the host already installed.
    MetalLayer(NonNull<c_void>),
    Offscreen,
}

// The pointers are only dereferenced by wgpu, on the thread that creates the
// surface (the UIKit main thread, as `with_source`/`resume` document).
unsafe impl Send for SurfaceSource {}

impl SurfaceSource {
    /// # Safety
    /// `view` is a live `UIView *` that outlives every renderer surface made
    /// from it; create, resume and resize on the main thread.
    pub unsafe fn ui_view(view: *mut c_void) -> Option<Self> {
        NonNull::new(view).map(Self::UiView)
    }
    /// # Safety
    /// `layer` is a live `CAMetalLayer *` that outlives the renderer surface.
    pub unsafe fn metal_layer(layer: *mut c_void) -> Option<Self> {
        NonNull::new(layer).map(Self::MetalLayer)
    }
    pub fn window(&self) -> Option<&Arc<Window>> {
        match self {
            Self::Window(w) => Some(w),
            _ => None,
        }
    }
    pub fn is_offscreen(&self) -> bool {
        matches!(self, Self::Offscreen)
    }

    pub(crate) fn create(
        &self,
        instance: &g::Instance,
    ) -> Result<Option<g::Surface<'static>>, RenderError> {
        let surface = match self {
            Self::Offscreen => return Ok(None),
            Self::Window(w) => instance.create_surface(w.clone()),
            Self::UiView(view) => unsafe {
                instance.create_surface_unsafe(g::SurfaceTargetUnsafe::RawHandle {
                    raw_display_handle: Some(rwh::RawDisplayHandle::UiKit(
                        rwh::UiKitDisplayHandle::new(),
                    )),
                    raw_window_handle: rwh::RawWindowHandle::UiKit(rwh::UiKitWindowHandle::new(
                        *view,
                    )),
                })
            },
            Self::MetalLayer(layer) => unsafe {
                instance.create_surface_unsafe(g::SurfaceTargetUnsafe::CoreAnimationLayer(
                    layer.as_ptr(),
                ))
            },
        };
        surface
            .map(Some)
            .map_err(|e| RenderError::Surface(e.to_string()))
    }
}

#[derive(Debug, Clone)]
pub enum RenderError {
    NoAdapter(String),
    Device(String),
    Surface(String),
    UnsupportedSurface,
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NoAdapter(e) => write!(f, "Metal GPU unavailable: {e}"),
            Self::Device(e) => write!(f, "Metal device: {e}"),
            Self::Surface(e) => write!(f, "Metal surface: {e}"),
            Self::UnsupportedSurface => f.write_str("Unsupported Metal surface"),
        }
    }
}
impl std::error::Error for RenderError {}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SkipReason {
    /// `suspend` was called; no GPU work may be submitted in the background.
    Suspended,
    /// Window hidden or zero-sized.
    Occluded,
    /// No drawable in time; draw again on the next display tick.
    Timeout,
    /// The surface was lost or outdated and has been rebuilt.
    SurfaceRecreated,
    /// The host view is gone and the surface could not be recreated.
    NoSurface,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FrameOutcome {
    Presented,
    /// Rendered offscreen (captures, tests).
    Rendered,
    Saved,
    Skipped(SkipReason),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MemoryPressure {
    /// Free buffers the next frame does not need.
    Warning,
    /// Also drop the streamed scene; it is rebuilt on the next frame.
    Critical,
}

/// Measured on the CPU for the last presented or rendered frame, plus an
/// exponential average. No GPU timing is claimed here.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct FrameStats {
    /// Whole `draw` call, including the drawable wait.
    pub cpu_ms: f32,
    /// Time blocked in `get_current_texture` waiting for a drawable.
    pub acquire_ms: f32,
    pub avg_cpu_ms: f32,
    pub avg_acquire_ms: f32,
    pub frames: u64,
    pub skipped: u64,
}

impl FrameStats {
    pub(crate) fn record(&mut self, total: Duration, acquire: Duration) {
        let (cpu, wait) = (total.as_secs_f32() * 1e3, acquire.as_secs_f32() * 1e3);
        self.cpu_ms = cpu;
        self.acquire_ms = wait;
        if self.frames == 0 {
            (self.avg_cpu_ms, self.avg_acquire_ms) = (cpu, wait);
        } else {
            self.avg_cpu_ms += (cpu - self.avg_cpu_ms) * 0.1;
            self.avg_acquire_ms += (wait - self.avg_acquire_ms) * 0.1;
        }
        self.frames += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_host_pointers_are_rejected() {
        assert!(unsafe { SurfaceSource::ui_view(std::ptr::null_mut()) }.is_none());
        assert!(unsafe { SurfaceSource::metal_layer(std::ptr::null_mut()) }.is_none());
        assert!(SurfaceSource::Offscreen.is_offscreen());
    }

    #[test]
    fn stats_average_measured_frames() {
        let mut s = FrameStats::default();
        s.record(Duration::from_millis(10), Duration::from_millis(4));
        assert_eq!((s.avg_cpu_ms, s.frames), (10., 1));
        s.record(Duration::from_millis(20), Duration::ZERO);
        assert!((s.avg_cpu_ms - 11.).abs() < 1e-4);
        assert_eq!(s.acquire_ms, 0.);
    }
}
