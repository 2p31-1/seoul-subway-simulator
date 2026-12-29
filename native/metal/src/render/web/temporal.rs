//! MetalFX의 시간 방식 확대. 장마다 화소 안의 다른 자리를 찍은 작은 그림을 움직임 벡터로 이어 모아, 다중 표본
//! 없이 화면 크기의 그림을 만든다. 서식은 MTLFXTemporalScaler.h(iOS 16, macOS 13부터)의 것이다.
//!
//! 그늘까지 넣은 선형 장면을 톤 곡선 앞에서 늘린다. 앞유리의 방울, 번짐, 톤 곡선, 디더는 늘린 뒤에 화면 크기로
//! 그린다. 방울은 유리에 붙어 있어 뒤에 비친 것의 움직임으로 이을 수 없고, 디더는 여러 장을 섞으면 지워진다.
//! 비와 눈도 제 벡터가 없어 섞으면 지워지므로 [`Gather::over`]로 늘린 뒤에 그린다.
use super::{
    film::HDR,
    gate::Gate,
    gpu::{DEPTH, firm},
    motion,
    profile::Stamp,
    upscale,
};
use objc2::{
    msg_send,
    rc::{Allocated, Retained, autoreleasepool},
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_metal::{MTLDevice, MTLTexture};
use std::{ffi::CStr, sync::Arc};
use wgpu::{self as g, util::DeviceExt};

type Metal = g::hal::api::Metal;

const DESCRIPTOR: &CStr = c"MTLFXTemporalScalerDescriptor";
/// `MTLPixelFormat`의 값. 차례대로 `HDR`, `DEPTH`, `motion::FORMAT`이다.
const RGBA16F: usize = 115;
const DEPTH32F: usize = 252;
const RG16F: usize = 65;
/// 기기가 답하지 않을 때 늘릴 수 있다고 보는 배율. 어림이다.
const USUAL: f64 = 2.;

/// 이 기기가 한 변을 몇 배까지 늘릴 수 있는지. 시간 방식을 못 쓰면 없다.
pub fn reach(device: &g::Device) -> Option<f64> {
    let class = upscale::class(DESCRIPTOR)?;
    // SAFETY: 기기를 빌려 묻기만 한다. 배율을 묻는 메서드는 iOS 17과 macOS 14부터라 있을 때만 부른다.
    unsafe {
        let metal = device.as_hal::<Metal>()?;
        let raw: &ProtocolObject<dyn MTLDevice> = metal.raw_device();
        let able: bool = msg_send![class, supportsDevice: raw];
        if !able {
            return None;
        }
        if class.class_method(sel!(supportedInputContentMaxScaleForDevice:)).is_none() {
            return Some(USUAL);
        }
        let most: f32 = msg_send![class, supportedInputContentMaxScaleForDevice: raw];
        Some(if most >= 1. { f64::from(most) } else { USUAL })
    }
}

/// 밑이 `base`인 Halton 수열. 0과 1 사이를 고르게 채운다.
fn halton(mut k: u32, base: u32) -> f64 {
    let (mut part, mut out) = (1., 0.);
    while k > 0 {
        part /= f64::from(base);
        out += part * f64::from(k % base);
        k /= base;
    }
    out
}

/// 몇 장을 한 바퀴로 도는지. 늘린 화소 하나에 표본이 여덟 개쯤 들게 한다.
fn round(size: [u32; 2], shown: [u32; 2]) -> u32 {
    let area = |s: [u32; 2]| f64::from(s[0]) * f64::from(s[1]);
    ((8. * area(shown) / area(size)).ceil() as u32).clamp(8, 64)
}

/// `turn`번째 장을 밀어 그리는 화소 수. 가로와 세로 모두 반 화소 안이다.
fn nudge(turn: u32, round: u32) -> [f64; 2] {
    let k = turn % round + 1;
    [2, 3].map(|base| halton(k, base) - 0.5)
}

struct Scaler {
    raw: Retained<AnyObject>,
    /// GPU가 끝낼 때까지 함께 살아 있어야 한다.
    _textures: [g::Texture; 4],
}
// SAFETY: 확대기는 필름을 가진 스레드에서만 쓰고, 다른 스레드로는 놓아 줄 때만 넘어간다. Metal 객체는
// 어느 스레드에서 놓아도 된다.
unsafe impl Send for Scaler {}
unsafe impl Sync for Scaler {}

/// 한 크기의 확대기와 거기 드나드는 그림. 앞 장까지 모은 그림은 확대기 안에 있어, 이것을 놓으면 함께 없어진다.
pub struct Gather {
    scaler: Arc<Scaler>,
    /// 그늘까지 넣은 작은 장면.
    pub lit: g::TextureView,
    /// 화면 크기로 늘린 선형 장면. 알파는 쓰지 않는다.
    pub grown: g::TextureView,
    exposure: g::TextureView,
    round: u32,
    turn: u32,
    /// 앞 장들을 버린 뒤로 그린 장 수.
    since: u32,
    /// 비나 눈이 처음 올 때 만든다.
    veil: Option<Veil>,
}

/// 늘린 장면 위에 더 그릴 때 쓰는 것.
struct Veil {
    deepen: g::RenderPipeline,
    /// 화면 크기의 깊이. 패스 안에서만 쓰므로 Apple GPU에서는 메모리를 차지하지 않는다.
    depth: g::TextureView,
}

impl Gather {
    /// `depth`는 장면을 그리는 표본 하나의 깊이다. 만들지 못하면 없다.
    pub fn new(device: &g::Device, depth: &g::Texture, shown: [u32; 2]) -> Option<Self> {
        let class = upscale::class(DESCRIPTOR)?;
        let most = reach(device)?;
        let size = [depth.width(), depth.height()];
        let fits = |k: usize| shown[k] >= size[k] && f64::from(shown[k]) <= most * f64::from(size[k]);
        if depth.format() != DEPTH || depth.sample_count() != 1 || !fits(0) || !fits(1) {
            return None;
        }
        let make = |[width, height]: [u32; 2], format, more| {
            device.create_texture(&g::TextureDescriptor {
                label: Some("gather"),
                size: g::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format,
                usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING | more,
                view_formats: &[],
            })
        };
        let none = g::TextureUsages::empty();
        // 시험은 그림을 바로 써 넣는다.
        let lit = make(size, HDR, if cfg!(test) { g::TextureUsages::COPY_DST } else { none });
        let grown = make(shown, HDR, upscale::USAGE | g::TextureUsages::COPY_SRC);
        let exposure = make([1; 2], g::TextureFormat::R16Float, none);
        // SAFETY: 머리 파일에 적힌 속성과 메서드를 그 형식대로 부른다. 텍스처는 같은 기기의 것이고
        // wgpu의 텍스처는 `MTLStorageModePrivate`다. 확대기가 텍스처를 붙잡는다.
        let raw = autoreleasepool(|_| unsafe {
            let raw: Allocated<AnyObject> = msg_send![class, alloc];
            let plan: Retained<AnyObject> = msg_send![raw, init];
            let _: () = msg_send![&plan, setColorTextureFormat: RGBA16F];
            let _: () = msg_send![&plan, setDepthTextureFormat: DEPTH32F];
            let _: () = msg_send![&plan, setMotionTextureFormat: RG16F];
            let _: () = msg_send![&plan, setOutputTextureFormat: RGBA16F];
            let _: () = msg_send![&plan, setInputWidth: size[0] as usize];
            let _: () = msg_send![&plan, setInputHeight: size[1] as usize];
            let _: () = msg_send![&plan, setOutputWidth: shown[0] as usize];
            let _: () = msg_send![&plan, setOutputHeight: shown[1] as usize];
            // 노출은 장면이 정한 값을 준다. 크기가 바뀌면 확대기를 새로 만든다.
            let _: () = msg_send![&plan, setAutoExposureEnabled: false];
            let _: () = msg_send![&plan, setInputContentPropertiesEnabled: false];
            let metal = device.as_hal::<Metal>()?;
            let raw: &ProtocolObject<dyn MTLDevice> = metal.raw_device();
            let scaler: Option<Retained<AnyObject>> = msg_send![&plan, newTemporalScalerWithDevice: raw];
            let scaler = scaler?;
            let ours = upscale::SHADER_READ | upscale::RENDER_TARGET;
            let needs: [usize; 4] = [
                msg_send![&scaler, colorTextureUsage],
                msg_send![&scaler, depthTextureUsage],
                msg_send![&scaler, motionTextureUsage],
                msg_send![&scaler, outputTextureUsage],
            ];
            if needs[..3].iter().any(|n| n & !ours != 0) || needs[3] & !(ours | upscale::SHADER_WRITE) != 0 {
                return None;
            }
            let (a, b) = (lit.as_hal::<Metal>()?, depth.as_hal::<Metal>()?);
            let (c, d) = (exposure.as_hal::<Metal>()?, grown.as_hal::<Metal>()?);
            let [a, b, c, d]: [&ProtocolObject<dyn MTLTexture>; 4] = [a.raw_handle(), b.raw_handle(), c.raw_handle(), d.raw_handle()];
            let _: () = msg_send![&scaler, setInputContentWidth: size[0] as usize];
            let _: () = msg_send![&scaler, setInputContentHeight: size[1] as usize];
            let _: () = msg_send![&scaler, setColorTexture: a];
            let _: () = msg_send![&scaler, setDepthTexture: b];
            let _: () = msg_send![&scaler, setExposureTexture: c];
            let _: () = msg_send![&scaler, setOutputTexture: d];
            // 벡터는 이미 작은 그림의 화소 수이고 앞 장을 가리킨다. 깊이는 가까운 곳이 0이다.
            let _: () = msg_send![&scaler, setMotionVectorScaleX: 1f32];
            let _: () = msg_send![&scaler, setMotionVectorScaleY: 1f32];
            let _: () = msg_send![&scaler, setDepthReversed: false];
            Some(scaler)
        })?;
        let view = |t: &g::Texture| t.create_view(&Default::default());
        Some(Self {
            lit: view(&lit),
            grown: view(&grown),
            exposure: view(&exposure),
            scaler: Arc::new(Scaler { raw, _textures: [lit, depth.clone(), exposure, grown] }),
            round: round(size, shown),
            turn: 0,
            since: 0,
            veil: None,
        })
    }

    /// 이번 장을 밀어 그릴 화소 수.
    pub fn step(&mut self) -> [f64; 2] {
        self.turn = (self.turn + 1) % self.round;
        self.nudge()
    }

    /// 이번 장을 밀어 그린 화소 수. [`Self::step`]이 마지막으로 준 값이다.
    pub fn nudge(&self) -> [f64; 2] {
        nudge(self.turn, self.round)
    }

    /// 아직 한 바퀴를 모으지 못해, 멈춘 화면도 더 그려야 고와진다.
    pub fn settling(&self) -> bool {
        self.since < self.round
    }

    /// GPU가 끝낼 때까지 붙잡아 둘 것.
    pub fn held(&self) -> Arc<dyn Send + Sync> {
        self.scaler.clone()
    }

    /// 확대를 적은 명령. `encoder`의 명령 바로 뒤에 보내야 한다. `cut`이면 앞 장들을 버린다.
    /// `nudge`는 [`Self::step`]이 준 값이다.
    pub fn encode(&mut self, device: &g::Device, encoder: &mut g::CommandEncoder, motion: &g::Texture, nudge: [f64; 2], exposure: f64, cut: bool) -> g::CommandBuffer {
        debug_assert_eq!(motion.format(), motion::FORMAT);
        let mut fill = |view, color| {
            encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("gather"),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: g::Operations { load: g::LoadOp::Clear(color), store: g::StoreOp::Store },
                })],
                ..Default::default()
            });
        };
        fill(&self.exposure, g::Color { r: exposure, ..g::Color::BLACK });
        // wgpu는 제가 적지 않은 텍스처를 처음 읽을 때 지운다. 그 앞에 한 번 지워 둔다.
        if self.since == 0 {
            fill(&self.grown, g::Color::BLACK);
        }
        let cut = cut || self.since == 0;
        self.since = if cut { 1 } else { self.since.saturating_add(1) };
        let mut own = device.create_command_encoder(&g::CommandEncoderDescriptor { label: Some("gather") });
        let scaler = &self.scaler.raw;
        // SAFETY: 이 묶음에는 wgpu의 명령을 섞지 않는다. 확대기가 텍스처를 붙잡고, 확대기는 `held`가 붙잡는다.
        unsafe {
            {
                let motion = motion.as_hal::<Metal>().expect("Metal texture");
                let raw: &ProtocolObject<dyn MTLTexture> = motion.raw_handle();
                let _: () = msg_send![scaler, setMotionTexture: raw];
            }
            // 그림을 민 만큼이 곧 찍은 자리에서 화소의 가운데로 돌아가는 거리다.
            let _: () = msg_send![scaler, setJitterOffsetX: nudge[0] as f32];
            let _: () = msg_send![scaler, setJitterOffsetY: nudge[1] as f32];
            let _: () = msg_send![scaler, setReset: cut];
            own.as_hal_mut::<Metal, _, _>(|raw| {
                let raw = raw.and_then(|e| e.raw_command_buffer()).expect("Metal command buffer");
                let _: () = msg_send![scaler, encodeToCommandBuffer: raw];
            });
        }
        own.finish()
    }

    /// 늘린 장면 위에 이번 장의 것만 더 그리는 패스. 가까운 것에 가리도록 장면을 그린 크기의 깊이 `flat`을 화면
    /// 크기로 옮겨 둔다. 밀지 않은 시점으로 그리고, [`Self::encode`]의 명령 뒤에 보낸다.
    pub fn over<'a>(&mut self, device: &g::Device, gate: &Gate, stamp: Option<&Stamp>, encoder: &'a mut g::CommandEncoder, flat: &g::TextureView) -> g::RenderPass<'a> {
        let shown = self.grown.texture().size();
        let nudge = self.nudge();
        let veil = self.veil.get_or_insert_with(|| Veil::new(device, gate, shown));
        let small = flat.texture().size();
        let part = |a: u32, b: u32| a as f32 / b as f32;
        let place = [part(small.width, shown.width), part(small.height, shown.height), nudge[0] as f32, nudge[1] as f32];
        let place = device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("veil"),
            contents: bytemuck::cast_slice(&place),
            usage: g::BufferUsages::UNIFORM,
        });
        let group = device.create_bind_group(&g::BindGroupDescriptor {
            label: Some("veil"),
            layout: &veil.deepen.get_bind_group_layout(0),
            entries: &[
                g::BindGroupEntry { binding: 0, resource: g::BindingResource::TextureView(flat) },
                g::BindGroupEntry { binding: 1, resource: place.as_entire_binding() },
            ],
        });
        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: Some("veil"),
            color_attachments: &[Some(g::RenderPassColorAttachment {
                view: &self.grown,
                depth_slice: None,
                resolve_target: None,
                ops: g::Operations { load: g::LoadOp::Load, store: g::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                view: &veil.depth,
                depth_ops: Some(g::Operations { load: g::LoadOp::Clear(1.), store: g::StoreOp::Discard }),
                stencil_ops: None,
            }),
            timestamp_writes: stamp.map(Stamp::writes),
            ..Default::default()
        });
        pass.set_pipeline(&veil.deepen);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        pass
    }
}

impl Veil {
    fn new(device: &g::Device, gate: &Gate, size: g::Extent3d) -> Self {
        let module = device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("veil"),
            source: g::ShaderSource::Wgsl(
                "struct Place { scale: vec2f, nudge: vec2f };
                struct Out { @location(0) colour: vec4f, @builtin(frag_depth) away: f32 };
                @group(0) @binding(0) var flat_depth: texture_2d<f32>;
                @group(0) @binding(1) var<uniform> place: Place;
                @vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
                    return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
                }
                // 늘린 그림은 밀리지 않았고 깊이는 밀려 있다. 색은 파이프라인이 쓰지 않는다.
                @fragment fn deepen(@builtin(position) at: vec4f) -> Out {
                    let last = vec2i(textureDimensions(flat_depth)) - 1;
                    let spot = vec2i(floor(at.xy * place.scale + place.nudge));
                    return Out(vec4f(0.), textureLoad(flat_depth, clamp(spot, vec2i(0), last), 0).x);
                }"
                .into(),
            ),
        });
        let deepen = firm(device, gate, "veil", || {
            device.create_render_pipeline(&g::RenderPipelineDescriptor {
                label: Some("veil"),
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
                fragment: Some(g::FragmentState {
                    module: &module,
                    entry_point: Some("deepen"),
                    compilation_options: Default::default(),
                    targets: &[Some(g::ColorTargetState { format: HDR, blend: None, write_mask: g::ColorWrites::empty() })],
                }),
                multiview_mask: None,
                cache: None,
            })
        });
        let depth = device.create_texture(&g::TextureDescriptor {
            label: Some("veil"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format: DEPTH,
            usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TRANSIENT_ATTACHMENT,
            view_formats: &[],
        });
        Self { deepen, depth: depth.create_view(&Default::default()) }
    }
}

#[cfg(test)]
#[path = "temporal_tests.rs"]
mod tests;
