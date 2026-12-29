//! MetalFX의 공간 확대. 작게 그린 그림을 화면 크기로 늘리면서 윤곽을 살린다. 시간 방식은 `temporal.rs`에 있다.
//!
//! 프레임워크는 실행 중에 연다. 열리지 않거나 기기가 지원하지 않으면 없는 것으로 보고, 필름은 전처럼 선형으로
//! 늘린다. 서식은 MTLFXSpatialScaler.h(iOS 16, macOS 13부터)의 것이다.
use objc2::{
    Message, msg_send,
    rc::{Allocated, Retained, autoreleasepool},
    runtime::{AnyClass, AnyObject, ProtocolObject},
};
use objc2_metal::{MTLDevice, MTLTexture};
use std::{
    ffi::{CStr, c_char, c_int, c_void},
    sync::atomic::{AtomicBool, Ordering},
    sync::{Mutex, Once, PoisonError},
};
use wgpu as g;

pub use super::temporal::reach;

type Metal = g::hal::api::Metal;

/// 화면보다 작게 그린 그림을 늘리는 방법.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Upscale {
    /// 선형으로 늘린다.
    #[default]
    Off,
    /// 다 그린 그림 한 장만으로 늘린다.
    Spatial,
    /// 앞의 여러 장과 합쳐 늘린다. 표본 하나로 그린다.
    Temporal,
}

const DESCRIPTOR: &CStr = c"MTLFXSpatialScalerDescriptor";
/// `MTLPixelFormat`과 `MTLTextureUsage`의 값.
const RGBA8: usize = 70;
const RGBA16F: usize = 115;
pub(super) const SHADER_READ: usize = 1;
pub(super) const SHADER_WRITE: usize = 2;
pub(super) const RENDER_TARGET: usize = 4;
/// 부호화된 값, 그리고 1을 넘는 값.
const PERCEPTUAL: isize = 0;
const BEYOND_ONE: isize = 2;

/// `MTLCommandBufferStatus`의 값.
const COMPLETED: usize = 4;

/// 셰이더로 적는 확대기의 그림에 더할 쓰임. 이것이 있으면 Apple GPU가 그 그림을 압축하지 않는다.
pub const USAGE: g::TextureUsages = g::TextureUsages::STORAGE_BINDING;

pub(super) fn class(name: &CStr) -> Option<&'static AnyClass> {
    static OPEN: Once = Once::new();
    unsafe extern "C" {
        fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    }
    const LAZY: c_int = 1;
    const PATH: &CStr = c"/System/Library/Frameworks/MetalFX.framework/MetalFX";
    // SAFETY: OS에 든 공개 프레임워크를 열고 닫지 않는다. 없으면 널을 돌려주고 클래스도 찾지 못한다.
    OPEN.call_once(|| _ = unsafe { dlopen(PATH.as_ptr(), LAZY) });
    AnyClass::get(name)
}

/// 이 기기의 GPU가 지원하는지.
pub fn supported(device: &g::Device) -> bool {
    let Some(class) = class(DESCRIPTOR) else { return false };
    // SAFETY: 기기를 빌려 묻기만 한다. 공개된 클래스 메서드다.
    unsafe { device.as_hal::<Metal>().is_some_and(|d| msg_send![class, supportsDevice: &**d.raw_device()]) }
}

/// 시간을 재려고 붙잡아 둔 명령 버퍼.
struct Sent(Retained<AnyObject>);
// SAFETY: 보낸 뒤에는 상태와 시각만 읽는다. 둘 다 어느 스레드에서 읽어도 된다.
unsafe impl Send for Sent {}

/// 한 크기의 확대기. 텍스처를 함께 쥐고 있으므로 GPU가 끝낼 때까지 이것만 살려 두면 된다.
pub struct Upscaler {
    scaler: Retained<AnyObject>,
    _small: g::Texture,
    pub(super) output: g::Texture,
    /// wgpu는 제가 적지 않은 텍스처를 처음 읽을 때 지운다. 그 앞에 한 번 지워 둔다.
    cleared: AtomicBool,
    /// 재고 있는 명령과, 마지막으로 끝난 확대에 든 ms.
    spent: Mutex<(Option<Sent>, f64)>,
}
// SAFETY: 확대기는 필름을 가진 스레드에서만 쓰고, 다른 스레드로는 놓아 줄 때만 넘어간다. Metal 객체는
// 어느 스레드에서 놓아도 된다.
unsafe impl Send for Upscaler {}
unsafe impl Sync for Upscaler {}

impl Upscaler {
    /// `small`을 `shown`으로 늘린다. 받을 그림은 확대기가 바라는 쓰임을 더해 `make`가 `small`과 같은 형식으로 만든다.
    /// 만들지 못하면 없다.
    pub fn new(device: &g::Device, small: &g::Texture, shown: [u32; 2], make: impl FnOnce(g::TextureUsages) -> g::Texture) -> Option<Self> {
        if !supported(device) {
            return None;
        }
        let format = match small.format() {
            g::TextureFormat::Rgba8Unorm => RGBA8,
            g::TextureFormat::Rgba16Float => RGBA16F,
            _ => return None,
        };
        let mode = if format == RGBA16F { BEYOND_ONE } else { PERCEPTUAL };
        // SAFETY: 머리 파일에 적힌 속성과 메서드를 그 형식대로 부른다. 텍스처는 같은 기기의 것이고
        // wgpu의 텍스처는 `MTLStorageModePrivate`다. 확대기가 텍스처를 붙잡는다.
        autoreleasepool(|_| unsafe {
            let raw: Allocated<AnyObject> = msg_send![class(DESCRIPTOR)?, alloc];
            let plan: Retained<AnyObject> = msg_send![raw, init];
            let _: () = msg_send![&plan, setColorTextureFormat: format];
            let _: () = msg_send![&plan, setOutputTextureFormat: format];
            let _: () = msg_send![&plan, setInputWidth: small.width() as usize];
            let _: () = msg_send![&plan, setInputHeight: small.height() as usize];
            let _: () = msg_send![&plan, setOutputWidth: shown[0] as usize];
            let _: () = msg_send![&plan, setOutputHeight: shown[1] as usize];
            let _: () = msg_send![&plan, setColorProcessingMode: mode];
            let metal = device.as_hal::<Metal>()?;
            let raw: &ProtocolObject<dyn MTLDevice> = metal.raw_device();
            let scaler: Option<Retained<AnyObject>> = msg_send![&plan, newSpatialScalerWithDevice: raw];
            let scaler = scaler?;
            let (read, write): (usize, usize) = (msg_send![&scaler, colorTextureUsage], msg_send![&scaler, outputTextureUsage]);
            let ours = SHADER_READ | RENDER_TARGET;
            if read & !ours != 0 || write & !(ours | SHADER_WRITE) != 0 {
                return None;
            }
            let output = make(if write & SHADER_WRITE != 0 { USAGE } else { g::TextureUsages::empty() });
            debug_assert_eq!((output.format(), [output.width(), output.height()]), (small.format(), shown));
            let (a, b) = (small.as_hal::<Metal>()?, output.as_hal::<Metal>()?);
            let (a, b): (&ProtocolObject<dyn MTLTexture>, &ProtocolObject<dyn MTLTexture>) = (a.raw_handle(), b.raw_handle());
            let _: () = msg_send![&scaler, setInputContentWidth: small.width() as usize];
            let _: () = msg_send![&scaler, setInputContentHeight: small.height() as usize];
            let _: () = msg_send![&scaler, setColorTexture: a];
            let _: () = msg_send![&scaler, setOutputTexture: b];
            Some(Self { scaler, _small: small.clone(), output, cleared: AtomicBool::new(false), spent: Mutex::new((None, 0.)) })
        })
    }

    /// 확대를 적은 명령. `encoder`의 명령 바로 뒤에 보내야 한다.
    pub fn encode(&self, device: &g::Device, encoder: &mut g::CommandEncoder) -> g::CommandBuffer {
        if !self.cleared.swap(true, Ordering::Relaxed) {
            let view = self.output.create_view(&Default::default());
            encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("upscale"),
                color_attachments: &[Some(g::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: Default::default() })],
                ..Default::default()
            });
        }
        let mut own = device.create_command_encoder(&g::CommandEncoderDescriptor { label: Some("upscale") });
        // SAFETY: 이 묶음에는 wgpu의 명령을 섞지 않는다. 텍스처는 `self`가 쥐고 있다.
        let sent = unsafe {
            own.as_hal_mut::<Metal, _, _>(|raw| {
                let raw = raw.and_then(|e| e.raw_command_buffer()).expect("Metal command buffer");
                let _: () = msg_send![&self.scaler, encodeToCommandBuffer: raw];
                Retained::cast_unchecked::<AnyObject>(raw.retain())
            })
        };
        // 앞의 것이 끝나야 다음 것을 잰다.
        self.spent.lock().unwrap_or_else(PoisonError::into_inner).0.get_or_insert(Sent(sent));
        own.finish()
    }

    /// 마지막으로 끝난 확대에 GPU가 쓴 ms. 아직 없으면 0이다. 기다리지 않는다.
    pub fn took(&self) -> f64 {
        let mut spent = self.spent.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(Sent(raw)) = &spent.0 {
            // SAFETY: MTLCommandBuffer.h의 속성을 그 형식대로 읽는다.
            let (status, from, to): (usize, f64, f64) = unsafe { (msg_send![raw, status], msg_send![raw, GPUStartTime], msg_send![raw, GPUEndTime]) };
            if status >= COMPLETED {
                spent.0 = None;
                if status == COMPLETED && to > from {
                    spent.1 = (to - from) * 1e3;
                }
            }
        }
        spent.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{scene::Renderer, texture};

    /// 왼쪽은 어둡고 오른쪽은 밝은 그림이 자리와 밝기를 지킨 채 커진다. 1을 넘는 값도 남는다.
    #[test]
    #[ignore = "GPU가 필요하다"]
    fn a_small_picture_grows_and_keeps_its_light() {
        let renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
        let (device, queue) = (&renderer.gpu.device, &renderer.gpu.queue);
        assert!(supported(device));
        for (format, bright) in [(g::TextureFormat::Rgba8Unorm, 0.8), (g::TextureFormat::Rgba16Float, 3.)] {
            let make = |[w, h]: [u32; 2], more| {
                device.create_texture(&g::TextureDescriptor {
                    label: None,
                    size: g::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: g::TextureDimension::D2,
                    format,
                    usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_SRC | more,
                    view_formats: &[],
                })
            };
            let small = make([804, 1748], g::TextureUsages::COPY_DST);
            let shown = [1206, 2622];
            let wide = format == g::TextureFormat::Rgba16Float;
            let texel = |v: f64| -> Vec<u8> {
                let one = |v: f64| if wide { texture::to_half(v as f32).to_le_bytes().to_vec() } else { vec![(v * 255.).round() as u8] };
                [v, v, v, 1.].into_iter().flat_map(one).collect()
            };
            let row: Vec<u8> = (0..804).flat_map(|x| texel(if x < 402 { 0.2 } else { bright })).collect();
            let layout = g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row.len() as u32), rows_per_image: None };
            queue.write_texture(small.as_image_copy(), &row.repeat(1748), layout, small.size());
            let start = std::time::Instant::now();
            let scaler = Upscaler::new(device, &small, shown, |more| make(shown, more)).expect("scaler");
            println!("{format:?} 만들기 {:.1} ms", start.elapsed().as_secs_f64() * 1e3);
            for size in [[756, 1643], [707, 1538], [804, 1748]] {
                let start = std::time::Instant::now();
                Upscaler::new(device, &make(size, g::TextureUsages::empty()), shown, |more| make(shown, more)).expect("scaler");
                println!("  다시 {size:?} {:.1} ms", start.elapsed().as_secs_f64() * 1e3);
            }
            let mut encoder = device.create_command_encoder(&Default::default());
            let grown = scaler.encode(device, &mut encoder);
            assert_eq!(scaler.took(), 0.);
            queue.submit([encoder.finish(), grown]);
            let bytes = renderer.read(&scaler.output, if wide { 8 } else { 4 });
            renderer.wait();
            let took = scaler.took();
            println!("  늘리기 {took:.2} ms, 쓰임 {:?}", scaler.output.usage());
            // 다시 물어도 남아 있다.
            assert!(took > 0. && scaler.took() == took);
            let at = |x: usize, y: usize| {
                let i = (y * 1206 + x) * if wide { 8 } else { 4 };
                if wide { f64::from(texture::from_half(u16::from_le_bytes([bytes[i], bytes[i + 1]]))) } else { f64::from(bytes[i]) / 255. }
            };
            let (dark, light) = (at(300, 1300), at(900, 1300));
            println!("어두운 쪽 {dark:.3}, 밝은 쪽 {light:.3}");
            assert!((dark - 0.2).abs() < 0.02 && (light - bright).abs() < 0.05 * bright, "{format:?} {dark} {light}");
        }
    }
}
