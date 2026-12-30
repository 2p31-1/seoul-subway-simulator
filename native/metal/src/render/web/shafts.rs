//! 전조등이 터널의 먼지와 안개, 비에 드러나는 빛줄기. 설정에서 켤 때만 만들고, 끄면 메모리도 놓는다.
//!
//! 전조등의 원뿔은 열차 앞머리에서 시작하므로 운전실과 객실 안은 그 안에 들지 않는다. 그래도 시점에서
//! [`NEAR`]까지는 쌓지 않아 앞유리가 하얗게 뜨지 않게 한다. 벽에 드리운 등의 밝은 자리(`lamp_pools`)와
//! 합성의 번짐은 면과 렌즈의 빛이라 여기의 빛과 겹치지 않는다.
use super::{
    film::HDR,
    gate::Gate,
    gpu::{Gpu, firm},
    profile::Stamp,
    scene::shadow_view,
    scn::Pass,
};
use glam::{DMat4, DVec3};
use wgpu::{self as g, util::DeviceExt};

/// 걷는 그림의 가로세로는 화면의 이만큼이다. 셰이더도 같은 수를 쓴다.
const SMALL: u32 = 4;
/// 빛의 양과 깊이.
const LIGHT: g::TextureFormat = g::TextureFormat::Rg16Float;
const NUMBERS: usize = 48;
/// 시점에서 이만큼은 비우고(m), `FULL`에서 제 밝기가 된다. 어림이다.
const NEAR: f64 = 4.;
const FULL: f64 = 12.;
/// 등에서 이만큼까지 걷는다(m).
const RANGE: f64 = 120.;
/// 빛줄기가 더할 수 있는 가장 큰 밝기. 노출을 곱하기 전의 값이고 어림이다.
const MOST: f64 = 0.3;

/// 빛줄기가 보이는 정도. 0이면 그리지 않는다. 맑거나 흐린 낮과 해 질 녘의 바깥에서 0이고, 밤과 터널에서 1이다.
fn visible(intensity: f64, thick: f64) -> f64 {
    let x = ((intensity * thick - 0.012) / 0.018).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

/// 빗방울과 눈송이가 빛을 더 흩는 정도. 장면의 짙기는 먼 풍경이 흐려지는 정도라 가까운 빗속의 빛에는 모자란다.
/// `wet`는 비나 눈이 올 때 시점이 바깥에 있는 몫이고, 마른 날과 굴속에서는 0이다. 마른 역 안과 낮의 굴 어귀도 등의 세기와 짙기가 빗속의
/// 밤과 겹치므로 그 둘로는 가리지 못한다. 값은 추정이다.
fn drops(intensity: f64, thick: f64, wet: f64) -> f64 {
    let step = |a: f64, b: f64, v: f64| {
        let x = ((v - a) / (b - a)).clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    1. + 7. * step(0.6, 1., wet) * step(0.0014, 0.0026, thick) * (1. - step(0.004, 0.008, thick)) * step(10., 30., intensity) * (1. - step(45., 65., intensity))
}

/// 걷는 그림의 크기.
fn reduced(size: [u32; 2]) -> [u32; 2] {
    size.map(|v| v.div_ceil(SMALL).max(1))
}

/// 이번 프레임의 전조등.
pub struct Beam {
    /// 그림자 지도의 번호.
    pub map: u32,
    numbers: Vec<f32>,
}

impl Beam {
    /// 그림자가 있는 등은 전조등 하나다. 꺼졌거나 보일 만큼 공기가 짙지 않으면 없다. `wet`는 [`drops`]에 쓴다.
    pub fn new(p: &Pass, size: [u32; 2], wet: f64) -> Option<Self> {
        let l = p.lights.iter().find(|l| l.kind == "spot" && l.shadow.is_some())?;
        let s = l.shadow.as_ref()?;
        let thick = p.fog.as_ref()?.density;
        let bright = l.color.max_element();
        let power = l.intensity * bright * visible(l.intensity, thick) * drops(l.intensity, thick, wet);
        if power <= 0. {
            return None;
        }
        let eye = &p.camera;
        let at = eye.view.transform_point3(l.position);
        let axis = eye.view.transform_vector3(l.target - l.position).normalize_or_zero();
        let tint = l.color / bright;
        let v = shadow_view(l, s);
        let half = DMat4::from_translation(DVec3::splat(0.5)) * DMat4::from_scale(DVec3::splat(0.5));
        // 원점에서 먼 좌표는 여기서 덜어 낸다.
        let shadow = half * v.projection * v.view * eye.world;
        let [w, h] = size.map(f64::from);
        let numbers = [
            [eye.projection.x_axis.x, eye.projection.y_axis.y, eye.near, eye.far],
            [w, h, -eye.projection.z_axis.x * w / 2., -eye.projection.z_axis.y * h / 2.],
            [at.x, at.y, at.z, l.decay],
            [axis.x, axis.y, axis.z, l.distance],
            [l.angle.cos(), (l.angle * (1. - l.penumbra)).cos(), thick, power],
            [tint.x, tint.y, tint.z, 0.],
            [NEAR, FULL, RANGE, MOST],
            [f64::from(s.size[0]), f64::from(s.size[1]), s.bias, 0.],
        ]
        .concat();
        let numbers: Vec<f32> = numbers.into_iter().chain(shadow.to_cols_array()).map(|v| v as f32).collect();
        debug_assert_eq!(numbers.len(), NUMBERS);
        Some(Self { map: l.id, numbers })
    }
}

pub struct Shafts {
    /// 걷기, 고르기, 더하기.
    pipelines: [g::RenderPipeline; 3],
    values: g::Buffer,
    small: Option<([g::TextureView; 2], [u32; 2])>,
}

impl Shafts {
    pub fn new(device: &g::Device, gate: &Gate) -> Self {
        let module = device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("shafts"),
            source: g::ShaderSource::Wgsl(seoul_shaders::SHAFTS.into()),
        });
        let pipeline = |name: &'static str, target: g::ColorTargetState| {
            firm(device, gate, name, || {
                device.create_render_pipeline(&g::RenderPipelineDescriptor {
                    label: Some(name),
                    layout: None,
                    vertex: g::VertexState { module: &module, entry_point: Some("vertex"), buffers: &[], compilation_options: Default::default() },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(g::FragmentState {
                        module: &module,
                        entry_point: Some(name),
                        compilation_options: Default::default(),
                        targets: &[Some(target.clone())],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            })
        };
        let add = g::BlendComponent { src_factor: g::BlendFactor::One, dst_factor: g::BlendFactor::One, operation: g::BlendOperation::Add };
        // 장면의 알파에는 광택이 들어 있다.
        let over = g::ColorTargetState { format: HDR, blend: Some(g::BlendState { color: add, alpha: add }), write_mask: g::ColorWrites::COLOR };
        Self {
            pipelines: [pipeline("trace", LIGHT.into()), pipeline("calm", LIGHT.into()), pipeline("lay", over)],
            values: device.create_buffer(&g::BufferDescriptor {
                label: Some("shafts"),
                size: (NUMBERS * 4) as u64,
                usage: g::BufferUsages::UNIFORM | g::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            small: None,
        }
    }

    /// `scene`에 빛줄기를 더한다. `depth`는 표본을 하나로 줄인 깊이, `map`은 전조등의 그림자 지도다.
    #[expect(clippy::too_many_arguments)]
    pub fn draw(
        &mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, scene: &g::TextureView, depth: &g::TextureView, map: &g::TextureView, size: [u32; 2],
        beam: &Beam,
    ) {
        let wanted = reduced(size);
        if self.small.as_ref().is_none_or(|(_, old)| *old != wanted) {
            let views = std::array::from_fn(|_| {
                let texture = gpu.device.create_texture(&g::TextureDescriptor {
                    label: Some("shafts"),
                    size: g::Extent3d { width: wanted[0], height: wanted[1], depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: g::TextureDimension::D2,
                    format: LIGHT,
                    usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                });
                texture.create_view(&Default::default())
            });
            self.small = Some((views, wanted));
        }
        let Some(([raw, even], _)) = &self.small else { return };
        // 이 값은 프레임마다 한 번만 쓰고, 명령 버퍼는 그 뒤에 보낸다.
        let staged = gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("shafts"),
            contents: bytemuck::cast_slice(&beam.numbers),
            usage: g::BufferUsages::COPY_SRC,
        });
        encoder.copy_buffer_to_buffer(&staged, 0, &self.values, 0, (NUMBERS * 4) as u64);
        let values = g::BindGroupEntry { binding: 0, resource: self.values.as_entire_binding() };
        let image = |binding, view| g::BindGroupEntry { binding, resource: g::BindingResource::TextureView(view) };
        let clear = g::LoadOp::Clear(g::Color::TRANSPARENT);
        let steps = [
            (raw, clear, vec![values.clone(), image(1, depth), image(2, map)]),
            (even, clear, vec![image(3, raw)]),
            (scene, g::LoadOp::Load, vec![values, image(1, depth), image(3, even)]),
        ];
        for (pipeline, (view, load, entries)) in self.pipelines.iter().zip(steps) {
            let group = gpu.device.create_bind_group(&g::BindGroupDescriptor {
                label: Some("shafts"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &entries,
            });
            let stamp = gpu.stamp("빛줄기");
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("shafts"),
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: g::Operations { load, store: g::StoreOp::Store },
                })],
                timestamp_writes: stamp.as_ref().map(Stamp::writes),
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
#[path = "shafts_tests.rs"]
mod tests;
