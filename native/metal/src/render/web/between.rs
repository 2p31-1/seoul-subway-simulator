//! MetalFX의 프레임 보간. 이번 장과 앞 장의 가운데를 움직임 벡터와 깊이로 만든다. 서식은
//! MTLFXFrameInterpolator.h(iOS 26, macOS 26부터)의 것이다.
//!
//! 톤 곡선과 확대까지 마친 [`Film::output`](super::film::Film)을 받고, 버튼과 글자는 만든 장에도 따로 얹는다.
//! 깊이와 벡터는 장면을 그린 크기 그대로 준다. 켜지 않으면 아무것도 만들지 않는다.
use super::{
    film::HDR,
    gate::Gate,
    gloss::Lens,
    gpu::{DEPTH, firm},
    motion, upscale,
};
use glam::DMat4;
use objc2::{
    Message, msg_send,
    rc::{Allocated, Retained, autoreleasepool},
    runtime::{AnyObject, ProtocolObject},
};
use objc2_metal::{MTLDevice, MTLTexture};
use std::{ffi::CStr, sync::Arc};
use wgpu as g;

type Metal = g::hal::api::Metal;

const DESCRIPTOR: &CStr = c"MTLFXFrameInterpolatorDescriptor";
/// `MTLPixelFormat`의 값.
const RGBA8: usize = 70;
const RGBA16F: usize = 115;
const DEPTH32F: usize = 252;
const RG16F: usize = 65;
/// `MTLCommandBufferStatus`의 값.
const COMPLETED: usize = 4;
/// 두 장이 이보다 벌어지면(초) 멈췄다 이어진 것으로 보고 사이를 만들지 않는다. 어림이다.
const APART: f64 = 0.1;

/// 프레임 보간을 못 쓰는 까닭.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lack {
    /// OS에 없다.
    System,
    /// GPU가 지원하지 않는다.
    Device,
}

/// 쓸 수 있으면 없다.
pub fn lack(device: &g::Device) -> Option<Lack> {
    let Some(class) = upscale::class(DESCRIPTOR) else { return Some(Lack::System) };
    // SAFETY: 기기를 빌려 묻기만 한다. 공개된 클래스 메서드다.
    let able = unsafe { device.as_hal::<Metal>().is_some_and(|d| msg_send![class, supportsDevice: &**d.raw_device()]) };
    (!able).then_some(Lack::Device)
}

/// 앞 장에서 `seconds`초 뒤의 장이 앞 장과 이어지는지.
fn joined(seconds: f64) -> bool {
    seconds > 0. && seconds <= APART
}

/// 세로 시야각(도)과 가로세로비.
fn angles(projection: &DMat4) -> [f64; 2] {
    let (x, y) = (projection.x_axis.x.abs(), projection.y_axis.y.abs());
    [2. * (1. / y).atan().to_degrees(), y / x]
}

struct Engine {
    raw: Retained<AnyObject>,
    /// 다 그린 이번 장, 앞 장, 만든 장, 깊이. GPU가 끝낼 때까지 함께 살아 있어야 한다.
    colour: g::Texture,
    before: g::Texture,
    middle: g::Texture,
    depth: g::Texture,
}
// SAFETY: 보간기는 렌더러를 가진 스레드에서만 쓰고, 다른 스레드로는 놓아 줄 때만 넘어간다. Metal 객체는
// 어느 스레드에서 놓아도 된다.
unsafe impl Send for Engine {}
unsafe impl Sync for Engine {}

/// 시간을 재려고 붙잡아 둔 명령 버퍼.
struct Sent(Retained<AnyObject>);
// SAFETY: 보낸 뒤에는 상태와 시각만 읽는다. 둘 다 어느 스레드에서 읽어도 된다.
unsafe impl Send for Sent {}
unsafe impl Sync for Sent {}

/// 한 크기의 보간기와 거기 드나드는 그림.
pub(super) struct Between {
    engine: Arc<Engine>,
    size: [u32; 2],
    deepen: g::RenderPipeline,
    /// 한 번이라도 적었다. 그 앞에는 앞 장이 없다.
    begun: bool,
    /// 앞 장이 새로 이은 첫 장이다. 보간기는 그다음 짝에서 이번 장을 그대로 내놓으므로 보이지 않는다.
    fresh: bool,
    /// 앞 장의 시각(초).
    last: f64,
    made: bool,
    sent: Option<Sent>,
}

impl Between {
    /// 그림과 보간기를 놓고 파이프라인만 남긴다.
    pub fn spare(self) -> g::RenderPipeline {
        self.deepen
    }

    /// `size`는 장면을, `colour`는 다 그린 화면을 담는 크기다. `old`는 [`Self::spare`]가 남긴 것이다. 만들지 못하면 없다.
    pub fn new(device: &g::Device, gate: &Gate, size: [u32; 2], colour: &g::Texture, old: Option<g::RenderPipeline>) -> Option<Self> {
        if lack(device).is_some() {
            return None;
        }
        let format = match colour.format() {
            g::TextureFormat::Rgba8Unorm => RGBA8,
            HDR => RGBA16F,
            _ => return None,
        };
        let shown = [colour.width(), colour.height()];
        let make = |[width, height]: [u32; 2], format, usage| {
            device.create_texture(&g::TextureDescriptor {
                label: Some("between"),
                size: g::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format,
                usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING | usage,
                view_formats: &[],
            })
        };
        let before = make(shown, colour.format(), g::TextureUsages::COPY_DST);
        let middle = make(shown, colour.format(), upscale::USAGE | g::TextureUsages::COPY_SRC);
        // 장면의 깊이는 표본이 넷일 수 있어, 하나로 줄인 값을 깊이 형식으로 옮겨 준다.
        let depth = make(size, DEPTH, g::TextureUsages::empty());
        // SAFETY: 머리 파일에 적힌 속성과 메서드를 그 형식대로 부른다. 텍스처는 같은 기기의 것이고
        // wgpu의 텍스처는 `MTLStorageModePrivate`다. 보간기가 텍스처를 붙잡는다.
        let raw = autoreleasepool(|_| unsafe {
            let raw: Allocated<AnyObject> = msg_send![upscale::class(DESCRIPTOR)?, alloc];
            let plan: Retained<AnyObject> = msg_send![raw, init];
            let _: () = msg_send![&plan, setColorTextureFormat: format];
            let _: () = msg_send![&plan, setOutputTextureFormat: format];
            let _: () = msg_send![&plan, setDepthTextureFormat: DEPTH32F];
            let _: () = msg_send![&plan, setMotionTextureFormat: RG16F];
            let _: () = msg_send![&plan, setInputWidth: size[0] as usize];
            let _: () = msg_send![&plan, setInputHeight: size[1] as usize];
            let _: () = msg_send![&plan, setOutputWidth: shown[0] as usize];
            let _: () = msg_send![&plan, setOutputHeight: shown[1] as usize];
            let metal = device.as_hal::<Metal>()?;
            let raw: &ProtocolObject<dyn MTLDevice> = metal.raw_device();
            let made: Option<Retained<AnyObject>> = msg_send![&plan, newFrameInterpolatorWithDevice: raw];
            let made = made?;
            let ours = upscale::SHADER_READ | upscale::RENDER_TARGET;
            let needs: [usize; 4] = [
                msg_send![&made, colorTextureUsage],
                msg_send![&made, depthTextureUsage],
                msg_send![&made, motionTextureUsage],
                msg_send![&made, outputTextureUsage],
            ];
            if needs[..3].iter().any(|n| n & !ours != 0) || needs[3] & !(ours | upscale::SHADER_WRITE) != 0 {
                return None;
            }
            let (a, b) = (colour.as_hal::<Metal>()?, before.as_hal::<Metal>()?);
            let (c, d) = (depth.as_hal::<Metal>()?, middle.as_hal::<Metal>()?);
            let [a, b, c, d]: [&ProtocolObject<dyn MTLTexture>; 4] = [a.raw_handle(), b.raw_handle(), c.raw_handle(), d.raw_handle()];
            let _: () = msg_send![&made, setColorTexture: a];
            let _: () = msg_send![&made, setPrevColorTexture: b];
            let _: () = msg_send![&made, setDepthTexture: c];
            let _: () = msg_send![&made, setOutputTexture: d];
            // 벡터는 이미 장면을 그린 크기의 화소 수이고 앞 장을 가리킨다. 깊이는 가까운 곳이 0이다.
            let _: () = msg_send![&made, setMotionVectorScaleX: 1f32];
            let _: () = msg_send![&made, setMotionVectorScaleY: 1f32];
            let _: () = msg_send![&made, setDepthReversed: false];
            Some(made)
        })?;
        Some(Self {
            engine: Arc::new(Engine { raw, colour: colour.clone(), before, middle, depth }),
            size,
            deepen: old.unwrap_or_else(|| deepen(device, gate)),
            begun: false,
            fresh: true,
            last: 0.,
            made: false,
            sent: None,
        })
    }

    /// 이 크기와 이 그림에 맞춰 만든 것인지.
    pub fn fits(&self, size: [u32; 2], colour: &g::Texture) -> bool {
        self.size == size && self.engine.colour == *colour
    }

    /// 마지막으로 그린 장과 그 앞 장의 가운데. 둘이 이어지지 않으면 없다. 0행이 아래쪽이다.
    pub fn picture(&self) -> Option<&g::Texture> {
        self.made.then_some(&self.engine.middle)
    }

    /// GPU가 끝낼 때까지 붙잡아 둘 것.
    pub fn held(&self) -> Arc<dyn Send + Sync> {
        self.engine.clone()
    }

    /// 보간 한 번에 GPU가 쓴 ms. 끝난 것이 있을 때 한 번만 준다.
    pub fn took(&mut self) -> Option<f64> {
        let raw = &self.sent.as_ref()?.0;
        // SAFETY: MTLCommandBuffer.h의 속성을 그 형식대로 읽는다.
        let (status, from, to): (usize, f64, f64) = unsafe { (msg_send![raw, status], msg_send![raw, GPUStartTime], msg_send![raw, GPUEndTime]) };
        if status < COMPLETED {
            return None;
        }
        self.sent = None;
        (status == COMPLETED && to > from).then_some((to - from) * 1e3)
    }

    /// 가운데 장을 만드는 명령. 화면을 다 그린 명령의 바로 뒤에 이 차례로 보낸다. `flat`은 표본을 하나로 줄인
    /// 깊이, `lens`는 밀지 않은 시점이고 `nudge`는 그림을 밀어 그린 화소 수다. `now`는 이 장의 시각(초)이다.
    /// `cut`이면 이 장부터 새로 잇는다.
    #[expect(clippy::too_many_arguments)]
    pub fn encode(&mut self, device: &g::Device, flat: &g::TextureView, motion: &g::Texture, lens: &Lens, nudge: [f64; 2], now: f64, cut: bool) -> Vec<g::CommandBuffer> {
        debug_assert_eq!(motion.format(), motion::FORMAT);
        let Engine { raw, colour, before, middle, depth } = &*self.engine;
        let seconds = now - self.last;
        let cut = cut || !self.begun || !joined(seconds);
        let encoder = || device.create_command_encoder(&g::CommandEncoderDescriptor { label: Some("between") });
        let keep = |encoder: &mut g::CommandEncoder| encoder.copy_texture_to_texture(colour.as_image_copy(), before.as_image_copy(), colour.size());

        let mut first = encoder();
        let group = device.create_bind_group(&g::BindGroupDescriptor {
            label: Some("between"),
            layout: &self.deepen.get_bind_group_layout(0),
            entries: &[g::BindGroupEntry { binding: 0, resource: g::BindingResource::TextureView(flat) }],
        });
        {
            let mut pass = first.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("between"),
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view: &depth.create_view(&Default::default()),
                    depth_ops: Some(g::Operations { load: g::LoadOp::Clear(1.), store: g::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.deepen);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        // wgpu는 제가 적지 않은 텍스처를 처음 읽을 때 지운다. 그 앞에 한 번 지워 둔다.
        if !self.begun {
            first.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("between"),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: &middle.create_view(&Default::default()),
                    depth_slice: None,
                    resolve_target: None,
                    ops: Default::default(),
                })],
                ..Default::default()
            });
        }
        // 끊긴 장도 보간기에 넣어야 다음 장이 이 장을 앞 장으로 삼을 수 있다. 그 결과는 보이지 않는다.
        if cut {
            keep(&mut first);
        }

        let mut own = encoder();
        let [angle, aspect] = angles(&lens.projection);
        let delta = if cut { 1. / 60. } else { seconds as f32 };
        // SAFETY: 이 묶음에는 wgpu의 명령을 섞지 않는다. 보간기가 텍스처를 붙잡고, 보간기는 `held`가 붙잡는다.
        let sent = unsafe {
            {
                let motion = motion.as_hal::<Metal>().expect("Metal texture");
                let texture: &ProtocolObject<dyn MTLTexture> = motion.raw_handle();
                let _: () = msg_send![raw, setMotionTexture: texture];
            }
            let _: () = msg_send![raw, setDeltaTime: delta];
            let _: () = msg_send![raw, setNearPlane: lens.near as f32];
            let _: () = msg_send![raw, setFarPlane: lens.far as f32];
            let _: () = msg_send![raw, setFieldOfView: angle as f32];
            let _: () = msg_send![raw, setAspectRatio: aspect as f32];
            let _: () = msg_send![raw, setJitterOffsetX: nudge[0] as f32];
            let _: () = msg_send![raw, setJitterOffsetY: nudge[1] as f32];
            let _: () = msg_send![raw, setShouldResetHistory: cut];
            own.as_hal_mut::<Metal, _, _>(|encoder| {
                let buffer = encoder.and_then(|e| e.raw_command_buffer()).expect("Metal command buffer");
                let _: () = msg_send![raw, encodeToCommandBuffer: buffer];
                Retained::cast_unchecked::<AnyObject>(buffer.retain())
            })
        };
        // 앞의 것이 끝나야 다음 것을 잰다.
        self.sent.get_or_insert(Sent(sent));
        let mut all = vec![first.finish(), own.finish()];
        if !cut {
            let mut last = encoder();
            keep(&mut last);
            all.push(last.finish());
        }
        self.made = !cut && !self.fresh;
        (self.begun, self.fresh, self.last) = (true, cut, now);
        all
    }
}

/// 표본을 하나로 줄인 깊이를 깊이 형식으로 옮긴다.
fn deepen(device: &g::Device, gate: &Gate) -> g::RenderPipeline {
    let module = device.create_shader_module(g::ShaderModuleDescriptor {
        label: Some("between"),
        source: g::ShaderSource::Wgsl(
            "@group(0) @binding(0) var flat_depth: texture_2d<f32>;
            @vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
                return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
            }
            @fragment fn deepen(@builtin(position) at: vec4f) -> @builtin(frag_depth) f32 {
                return textureLoad(flat_depth, vec2u(at.xy), 0).x;
            }"
            .into(),
        ),
    });
    firm(device, gate, "between", || {
        device.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: Some("between"),
            layout: None,
            vertex: g::VertexState { module: &module, entry_point: Some("vertex"), buffers: &[], compilation_options: Default::default() },
            primitive: Default::default(),
            depth_stencil: Some(g::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(g::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(g::FragmentState { module: &module, entry_point: Some("deepen"), compilation_options: Default::default(), targets: &[] }),
            multiview_mask: None,
            cache: None,
        })
    })
}

#[cfg(test)]
#[path = "between_tests.rs"]
mod tests;
