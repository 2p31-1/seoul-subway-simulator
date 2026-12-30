//! 창의 다음 그림을 직접 받아, 앞의 그림이 정한 만큼 보인 뒤에 나오게 한다.
//!
//! 프레임 보간은 두 장을 함께 끝내므로 그냥 내면 만든 장이 한 갱신만 보인다. wgpu 30은 `presentDrawable:`만 부르고
//! 받은 그림을 내주지 않아, 이때만 레이어에서 받는다. 그리기와 제출은 그대로 wgpu가 한다. Apple의 보간 예제도
//! `presentDrawable:afterMinimumDuration:`을 쓴다(WWDC25 211).
use objc2::{
    msg_send,
    rc::{Retained, autoreleasepool},
    runtime::{AnyObject, ProtocolObject},
};
use objc2_metal::{MTLTexture, MTLTextureType};
use wgpu as g;

type Metal = g::hal::api::Metal;

/// 창에 나갈 그림 하나.
pub struct Drawable {
    raw: Retained<AnyObject>,
    pub texture: g::Texture,
}

impl Drawable {
    /// `surface`는 `config`로 맞춰 둔 것이고, 그 전에 받은 그림은 이미 냈어야 한다. 빈 그림이 생길 때까지 기다린다.
    pub fn next(surface: &g::Surface<'_>, device: &g::Device, config: &g::SurfaceConfiguration) -> Option<Self> {
        // SAFETY: CAMetalLayer.h와 CAMetalDrawable의 메서드를 그 형식대로 부른다. 레이어는 `surface`가 붙잡고 있다.
        let (raw, texture) = autoreleasepool(|_| unsafe {
            let surface = surface.as_hal::<Metal>()?;
            let layer = surface.render_layer().lock();
            let raw: Option<Retained<AnyObject>> = msg_send![&**layer, nextDrawable];
            let raw = raw?;
            let texture: Option<Retained<ProtocolObject<dyn MTLTexture>>> = msg_send![&raw, texture];
            Some((raw, texture?))
        })?;
        let (width, height) = (config.width, config.height);
        // SAFETY: 이 기기의 레이어가 `config`의 크기와 형식으로 만든 그림이다. 그리는 쪽이 먼저 모두 지운다.
        let texture = unsafe {
            let texture = g::hal::metal::Device::texture_from_raw(texture, config.format, MTLTextureType::Type2D, 1, 1, g::hal::CopyExtent { width, height, depth: 1 }, None);
            let plan = g::TextureDescriptor {
                label: Some("drawable"),
                size: g::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format: config.format,
                usage: g::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            };
            device.create_texture_from_hal::<Metal>(texture, &plan, g::TextureUses::UNINITIALIZED)
        };
        Some(Self { raw, texture })
    }

    /// 앞의 그림이 `seconds`초 넘게 보인 뒤에 이것을 내는 명령. 이 그림에 그린 명령의 뒤에 보낸다.
    pub fn show(self, device: &g::Device, seconds: f64) -> g::CommandBuffer {
        let mut own = device.create_command_encoder(&g::CommandEncoderDescriptor { label: Some("present") });
        // SAFETY: 이 묶음에는 wgpu의 명령을 섞지 않는다. 명령 버퍼가 낼 때까지 그림을 붙잡는다.
        unsafe {
            own.as_hal_mut::<Metal, _, _>(|encoder| {
                let buffer = encoder.and_then(|e| e.raw_command_buffer()).expect("Metal command buffer");
                let _: () = msg_send![buffer, presentDrawable: &*self.raw, afterMinimumDuration: seconds];
            });
        }
        own.finish()
    }
}
