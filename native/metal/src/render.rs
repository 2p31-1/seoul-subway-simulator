//! Where a picture goes. The renderer itself is the crate `seoul-render`.
pub mod web;

use std::{ffi::c_void, ptr::NonNull, sync::Arc};
use wgpu as g;
use winit::window::Window;

/// A window of the macOS app, a layer the iOS app has installed, or nothing
/// for captures and tests.
#[derive(Clone)]
pub enum SurfaceSource {
    Window(Arc<Window>),
    /// A `CAMetalLayer *`, used on the main thread only.
    #[allow(dead_code)]
    MetalLayer(NonNull<c_void>),
    Offscreen,
}

// SAFETY: only wgpu looks behind the pointer, on the thread which creates the
// surface. On iOS that is the main thread.
unsafe impl Send for SurfaceSource {}

impl SurfaceSource {
    /// # Safety
    /// `layer` is a live `CAMetalLayer *` that outlives the surface.
    #[allow(dead_code)]
    pub unsafe fn metal_layer(layer: *mut c_void) -> Option<Self> {
        NonNull::new(layer).map(Self::MetalLayer)
    }
    pub(crate) fn create(&self, instance: &g::Instance) -> Result<Option<g::Surface<'static>>, g::CreateSurfaceError> {
        match self {
            Self::Offscreen => Ok(None),
            Self::Window(w) => instance.create_surface(w.clone()).map(Some),
            Self::MetalLayer(layer) => {
                let target = g::SurfaceTargetUnsafe::CoreAnimationLayer(layer.as_ptr());
                // SAFETY: see `metal_layer`.
                unsafe { instance.create_surface_unsafe(target) }.map(Some)
            }
        }
    }
}
