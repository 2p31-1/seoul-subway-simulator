//! 움직임 흐림. 설정에서 켤 때만 만들고, 끄면 메모리도 놓는다.
//!
//! [`Moves`]의 벡터만큼 장면을 늘인다. 셔터는 보이는 한 장의 절반 동안 열려 있다. 사이에 만든 장을 넣으면 그린 장의
//! 4분의 1이다. 만든 장은 흐린 두 장을 보간한 것이라 같은 만큼 흐리다. 타고 있는 차의 안과 글자판, 신호기는
//! 붙잡아 둔다(`held`): 스스로 흐려지지 않고 둘레로 번지지도 않는다. 무엇을 붙잡을지는 재질의 이름으로
//! 정한다(`port/steady.rs`). 앞유리의 방울과 번짐, 화면의 버튼과 글자는 뒤에 그리므로 이 단계를 거치지 않는다.
use super::{
    film::HDR,
    gate::Gate,
    gloss::Lens,
    gpu::{Gpu, firm},
    motion::{FORMAT, Moves},
    profile::Stamp,
    scene::{PLACED, Placed},
};
use glam::DMat4;
use seoul_port::scene::world::cabin::Cabin;
use wgpu::{self as g, util::DeviceExt};

/// 셔터가 열려 있는 각도. 360도가 한 장이다.
const SHUTTER: f64 = 180.;
/// 가장 빠른 움직임을 모으는 칸의 한 변. 이웃한 칸까지만 보므로 이보다 길게 늘일 수 없다.
const TILE: u32 = 16;
const MOST: f64 = TILE as f64;
/// 키워 그린 렌즈가 등갓과 배경판에 닿는 깊이(m). 어림이다.
const HOUSING: f32 = 0.5;
/// 붙잡은 화소의 표시.
const MARK: g::TextureFormat = g::TextureFormat::R8Unorm;
const NUMBERS: usize = 48;
/// 물체 하나의 유니폼을 벌려 놓는 간격.
const APART: usize = 256;

/// 흐리지 않는 그리기 하나.
pub(super) struct Held {
    pub vertices: g::Buffer,
    pub stride: u32,
    pub base: u32,
    pub index: Option<(g::Buffer, g::IndexFormat, u32)>,
    /// 인스턴스의 버퍼와 첫 바이트. 없으면 하나뿐이다.
    pub placed: Option<(g::Buffer, u64)>,
    pub world: DMat4,
    /// 재질의 `steady`.
    pub steady: f64,
    pub runs: Vec<[(u32, u32); 2]>,
}

struct Tools {
    scene: g::BindGroupLayout,
    each: g::BindGroupLayout,
    cabin: g::RenderPipeline,
    /// 정점이 44바이트인 것과 40바이트인 것.
    signs: [g::RenderPipeline; 2],
    fastest: g::RenderPipeline,
    around: g::RenderPipeline,
    gather: g::RenderPipeline,
    /// 인스턴스가 없는 물체의 자리.
    one: g::Buffer,
}

struct Pictures {
    size: [u32; 2],
    held: g::TextureView,
    tiles: [g::TextureView; 2],
}

#[derive(Default)]
pub(super) struct Blur {
    tools: Option<Tools>,
    pictures: Option<Pictures>,
    /// 이번 장에 흐리지 않을 것.
    pub list: Vec<Held>,
    /// 그린 두 장 사이에 만든 장이 하나 들어간다.
    pub between: bool,
}

/// 장면의 깊이와 이만큼까지 달라도 붙잡는다(m).
fn slack(steady: f64) -> f32 {
    if steady > 1. { HOUSING } else { 0.03 }
}

/// 재질의 `steady`에서 이번에 붙잡을 배율. 음수는 사이의 장을 만들 때만 붙잡는 글자다(`port/steady.rs`).
pub(super) fn holds(steady: f64, between: bool) -> Option<f64> {
    (steady > 0. || between && steady < 0.).then_some(steady.abs())
}

/// 칸의 수.
fn tiles(size: [u32; 2]) -> [u32; 2] {
    size.map(|v| v.div_ceil(TILE).max(1))
}

/// 셰이더의 `Blur`.
fn numbers(lens: &Lens, cabin: Option<&Cabin>, size: [u32; 2], between: bool) -> Vec<f32> {
    // 원점에서 먼 좌표는 여기서 덜어 낸다.
    let car = cabin.map_or(DMat4::IDENTITY, |c| DMat4::from_cols_array(&c.car.elements).inverse() * lens.view.inverse());
    let [low, high] = cabin.map_or([[0.; 3]; 2], |c| [c.low, c.high]);
    let mut out: Vec<f64> = [lens.projection, car].iter().flat_map(|m| m.to_cols_array()).collect();
    out.extend([low[0], low[1], low[2], 0., high[0], high[1], high[2], 0.]);
    out.extend([f64::from(size[0]), f64::from(size[1]), lens.near, lens.far]);
    // 벡터는 그린 장에서 그린 장까지이고, 셔터는 보이는 장을 따른다.
    let shown = if between { 0.5 } else { 1. };
    // 셔터가 열린 동안의 가운데가 지금의 그림이다.
    out.extend([SHUTTER / 360. / 2. * shown, MOST, 0., 0.]);
    debug_assert_eq!(out.len(), NUMBERS);
    out.into_iter().map(|v| v as f32).collect()
}

impl Blur {
    /// `scene`을 흐려 `out`에 채운다. 움직인 것이 없거나 앞 장과 이어지지 않으면 거짓을 돌려주고 아무것도 그리지 않는다.
    #[expect(clippy::too_many_arguments)]
    pub fn draw(
        &mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, scene: &g::TextureView, out: &g::TextureView, depth: &g::TextureView, moves: &Moves,
        size: [u32; 2], lens: &Lens, cabin: Option<&Cabin>,
    ) -> bool {
        let list = std::mem::take(&mut self.list);
        // 켜는 순간에 셰이더를 만들어 두어 달리다가 멈추지 않게 한다.
        let tools = self.tools.get_or_insert_with(|| Tools::new(&gpu.device, &gpu.gate));
        let Some(motion) = moves.view().filter(|_| !moves.cut && !moves.quiet) else { return false };
        if self.pictures.as_ref().is_none_or(|p| p.size != size) {
            self.pictures = Some(Pictures::new(&gpu.device, size));
        }
        let pictures = self.pictures.as_ref().unwrap();
        let device = gpu.device.clone();
        let uniform = |data: &[u8]| device.create_buffer_init(&g::util::BufferInitDescriptor { label: Some("motion blur"), contents: data, usage: g::BufferUsages::UNIFORM });
        let values = uniform(bytemuck::cast_slice(&numbers(lens, cabin, size, self.between)));
        let mut data: Vec<u8> = vec![];
        for h in &list {
            data.extend_from_slice(bytemuck::cast_slice(&h.numbers(&lens.view)));
            data.resize(data.len().next_multiple_of(APART), 0);
        }
        data.resize(data.len().max(APART), 0);
        let each = uniform(&data);
        let values = g::BindGroupEntry { binding: 0, resource: values.as_entire_binding() };
        let image = |binding, view| g::BindGroupEntry { binding, resource: g::BindingResource::TextureView(view) };
        let group = |layout: &g::BindGroupLayout, entries: &[g::BindGroupEntry]| device.create_bind_group(&g::BindGroupDescriptor { label: Some("motion blur"), layout, entries });
        let part = g::BufferBinding { buffer: &each, offset: 0, size: g::BufferSize::new(80) };
        let each = group(&tools.each, &[g::BindGroupEntry { binding: 0, resource: g::BindingResource::Buffer(part) }]);
        let marked = group(&tools.scene, &[values.clone(), image(1, depth)]);

        let stamp = gpu.stamp("움직임 흐림");
        let mut pass = begin(encoder, &pictures.held, &stamp);
        pass.set_bind_group(0, &marked, &[]);
        pass.set_bind_group(1, &each, &[0]);
        if cabin.is_some() {
            pass.set_pipeline(&tools.cabin);
            pass.draw(0..3, 0..1);
        }
        for (k, h) in list.iter().enumerate() {
            pass.set_pipeline(&tools.signs[usize::from(h.stride == 40)]);
            pass.set_bind_group(1, &each, &[(k * APART) as u32]);
            pass.set_vertex_buffer(0, h.vertices.slice(..));
            let (buffer, at) = h.placed.as_ref().map_or((&tools.one, 0), |p| (&p.0, p.1));
            pass.set_vertex_buffer(1, buffer.slice(at..));
            if let Some((buffer, format, _)) = &h.index {
                pass.set_index_buffer(buffer.slice(..), *format);
            }
            for [(a, z), (from, to)] in &h.runs {
                match &h.index {
                    Some((.., first)) => pass.draw_indexed(a + first..z + first, h.base as i32, *from..*to),
                    None => pass.draw(a + h.base..z + h.base, *from..*to),
                }
            }
        }
        drop(pass);

        let [fast, wide] = &pictures.tiles;
        let steps = [
            (&tools.fastest, fast, vec![values.clone(), image(2, motion), image(3, &pictures.held)]),
            (&tools.around, wide, vec![image(4, fast)]),
            (&tools.gather, out, vec![values, image(1, depth), image(2, motion), image(3, &pictures.held), image(4, wide), image(5, scene)]),
        ];
        for (pipeline, view, entries) in steps {
            let group = group(&pipeline.get_bind_group_layout(0), &entries);
            let stamp = gpu.stamp("움직임 흐림");
            let mut pass = begin(encoder, view, &stamp);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        true
    }
}

fn begin<'a>(encoder: &'a mut g::CommandEncoder, view: &g::TextureView, stamp: &Option<Stamp>) -> g::RenderPass<'a> {
    encoder.begin_render_pass(&g::RenderPassDescriptor {
        label: Some("motion blur"),
        color_attachments: &[Some(g::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: g::Operations { load: g::LoadOp::Clear(g::Color::TRANSPARENT), store: g::StoreOp::Store },
        })],
        timestamp_writes: stamp.as_ref().map(Stamp::writes),
        ..Default::default()
    })
}

impl Held {
    /// 셰이더의 `Held`.
    fn numbers(&self, view: &DMat4) -> [f32; 20] {
        let mut out = [0.; 20];
        for (to, v) in out.iter_mut().zip((*view * self.world).to_cols_array()) {
            *to = v as f32;
        }
        out[16] = self.steady as f32;
        out[17] = slack(self.steady);
        out
    }
}

impl Pictures {
    fn new(device: &g::Device, size: [u32; 2]) -> Self {
        let make = |[width, height]: [u32; 2], format| {
            let texture = device.create_texture(&g::TextureDescriptor {
                label: Some("motion blur"),
                size: g::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format,
                usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            texture.create_view(&Default::default())
        };
        Self { size, held: make(size, MARK), tiles: std::array::from_fn(|_| make(tiles(size), FORMAT)) }
    }
}

impl Tools {
    fn new(device: &g::Device, gate: &Gate) -> Self {
        let module = device.create_shader_module(g::ShaderModuleDescriptor { label: Some("motion blur"), source: g::ShaderSource::Wgsl(seoul_shaders::BLUR.into()) });
        let uniform = |has_dynamic_offset| g::BindGroupLayoutEntry {
            binding: 0,
            visibility: g::ShaderStages::VERTEX_FRAGMENT,
            ty: g::BindingType::Buffer { ty: g::BufferBindingType::Uniform, has_dynamic_offset, min_binding_size: None },
            count: None,
        };
        let depth = g::BindGroupLayoutEntry {
            binding: 1,
            visibility: g::ShaderStages::FRAGMENT,
            ty: g::BindingType::Texture { sample_type: g::TextureSampleType::Float { filterable: false }, view_dimension: g::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let group = |entries: &[g::BindGroupLayoutEntry]| device.create_bind_group_layout(&g::BindGroupLayoutDescriptor { label: Some("motion blur"), entries });
        let scene = group(&[uniform(false), depth]);
        let each = group(&[uniform(true)]);
        let layout = device.create_pipeline_layout(&g::PipelineLayoutDescriptor { label: Some("motion blur"), bind_group_layouts: &[Some(&scene), Some(&each)], immediate_size: 0 });
        let field = |shader_location: u32, offset: u64| g::VertexAttribute { format: g::VertexFormat::Float32x3, offset, shader_location };
        let columns = [0u32, 1, 2, 3].map(|k| field(1 + k, u64::from(k) * 12));
        let position = [field(0, 0)];
        let build = |vertex: &str, fragment: &str, layout: Option<&g::PipelineLayout>, buffers: &[Option<g::VertexBufferLayout>], format: g::TextureFormat| {
            firm(device, gate, "motion blur", || {
                device.create_render_pipeline(&g::RenderPipelineDescriptor {
                    label: Some("motion blur"),
                    layout,
                    vertex: g::VertexState { module: &module, entry_point: Some(vertex), buffers, compilation_options: Default::default() },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(g::FragmentState { module: &module, entry_point: Some(fragment), compilation_options: Default::default(), targets: &[Some(format.into())] }),
                    multiview_mask: None,
                    cache: None,
                })
            })
        };
        let sign = |stride: u64| {
            let corner = Some(g::VertexBufferLayout { array_stride: stride, step_mode: g::VertexStepMode::Vertex, attributes: &position });
            let placed = Some(g::VertexBufferLayout { array_stride: size_of::<Placed>() as u64, step_mode: g::VertexStepMode::Instance, attributes: &columns });
            build("board", "hold", Some(&layout), &[corner, placed], MARK)
        };
        Self {
            cabin: build("cover", "cabin", Some(&layout), &[], MARK),
            signs: [sign(44), sign(40)],
            fastest: build("cover", "fastest", None, &[], FORMAT),
            around: build("cover", "around", None, &[], FORMAT),
            gather: build("cover", "gather", None, &[], HDR),
            one: device.create_buffer_init(&g::util::BufferInitDescriptor { label: Some("motion blur"), contents: bytemuck::cast_slice(&PLACED), usage: g::BufferUsages::VERTEX }),
            scene,
            each,
        }
    }
}

#[cfg(test)]
#[path = "blur_tests.rs"]
mod tests;
