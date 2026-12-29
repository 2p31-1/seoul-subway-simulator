//! 레이트레이싱을 켠 동안의 반사. 열차 옆면과 안전문 유리에서 `gloss.rs`가 화면에서 비칠 것을 찾지 못한 화소만
//! 광선을 쏜다. 닿은 자리가 화면에 보이면 그 색을 읽고, 보이지 않으면 물체의 평균색에 환경광을 곱해 옅게 섞는다.
//!
//! 재질의 그림은 광선에 묶여 있지 않다. 그래서 물체마다 꼭짓점 몇십 개의 색과 그림의 가장 작은 밉을 곱해 한 화소에
//! 모아 둔다. 표지와 빛나는 것, 셰이더가 색을 정하는 것은 평균색이 맞지 않으므로 전의 반사를 그대로 둔다.
use super::{
    film::HDR,
    gate::Gate,
    gpu::{Map, firm},
    material::Material,
    msl,
    rays::Key,
    scene::{COMMON, Renderer},
    scn::Light,
};
use glam::{DMat4, DVec3, DVec4};
use std::collections::HashMap;
use wgpu::{self as g, util::DeviceExt};

/// 평균색을 담는 그림의 한 변과 담는 수.
const SIDE: u32 = 64;
const SLOTS: u32 = SIDE * SIDE;
/// 물체 하나에서 색을 뽑는 꼭짓점.
const POINTS: u32 = 96;
/// 달리는 동안 한 프레임에 색을 뽑는 물체.
const AT_ONCE: usize = 48;
/// 셰이더가 받는 등과 차의 수.
const LAMPS: usize = 8;
const CARS: usize = 8;
/// 이보다 먼 차의 옆면은 비추지 않는다(m).
const FAR: f64 = 30.;
/// 셰이더의 `Around`에 든 실수.
const NUMBERS: usize = (4 + 2 * LAMPS + 3 * CARS) * 4;
/// 물체마다 네 실수인 표.
const TABLE: u64 = SLOTS as u64 * 16;
/// 여기서 쓰는 메모리. 평균색의 그림 하나, 표와 유니폼 하나씩, 올리는 버퍼가 프레임마다 하나씩이다.
pub(super) const BYTES: u64 = SLOTS as u64 * 8 + 4 * (TABLE + NUMBERS as u64 * 4);

/// 물체 하나의 색을 어떻게 셈하는지.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Paint {
    /// 재질과 인스턴스의 색.
    colour: [f32; 3],
    /// 평균색을 믿을 수 있다.
    known: bool,
    /// 색에 곱하는 그림.
    map: Option<u32>,
    /// 정점에도 색이 있다.
    mottled: bool,
}

impl Paint {
    /// `common`은 객차가 아닌 흔한 정점 배치인지다.
    pub fn of(m: &Material, common: bool) -> Self {
        let most = |name: &str| m.values.get(name).map_or(0., |v| v.iter().fold(0f64, |a, v| a.max(*v)));
        // 때나 비를 입히는 셰이더 말고는 색을 스스로 정한다.
        let own = m.program.is_some() && !["built-surface", "-weather"].iter().any(|name| m.key.starts_with(name));
        let glows = most("emissive") > 0.02 || m.maps.contains_key("emissiveMap");
        let known = common && m.kind == "MeshStandardMaterial" && !own && !glows && most("metalness") < 0.5;
        let at = |k: usize| m.values.get("diffuse").and_then(|v| v.get(k)).map_or(1., |v| *v as f32);
        Self { colour: [0, 1, 2].map(at), known, map: m.maps.get("map").copied(), mottled: m.vertex_colors }
    }
    #[cfg(test)]
    pub fn known(colour: [f32; 3]) -> Self {
        Self { colour, known: true, map: None, mottled: true }
    }
    pub fn times(self, tint: [f32; 3]) -> Self {
        Self { colour: std::array::from_fn(|k| self.colour[k] * tint[k]), ..self }
    }
}

/// 가까이 있는 차 한 칸. 옆면의 자리만 쓴다.
#[derive(Clone, Copy, Debug)]
pub(super) struct Car {
    world: DMat4,
    /// 너비의 반, 길이의 반, 높이.
    size: [f64; 3],
    away: f64,
}

impl Car {
    /// 객차의 재질이 아니거나 멀거나 눈이 그 안에 있으면 없다.
    pub fn of(m: &Material, world: &DMat4, eye: DVec3) -> Option<Self> {
        let [wide, _, long, high] = m.values.get("railSize")?[..] else { return None };
        if world.determinant().abs() < 1e-12 {
            return None;
        }
        let at = world.inverse().transform_point3(eye);
        let [x, z] = [(at.x.abs() - wide).max(0.), (at.z.abs() - long).max(0.)];
        let away = x.hypot(z);
        (away > 0. && away < FAR).then_some(Self { world: *world, size: [wide, long, high], away })
    }
    /// 화면에 옆면이 들 수 있는지. `whole`은 세계에서 화면으로 가는 행렬이다. 운전실에서는 제 열차의 뒤 칸이 늘 가깝지만
    /// 눈 뒤에 있다. 셰이더는 화소의 자리로 옆면을 가려내므로 화면 밖의 차를 빼도 그림은 같다.
    pub fn shown(&self, whole: &DMat4) -> bool {
        /// 셰이더의 `coated`가 옆면으로 치는 두께와 깊이의 오차보다 넓다(m).
        const SPARE: f64 = 0.3;
        let [wide, long, high] = self.size.map(|v| v + SPARE);
        let place = *whole * self.world;
        let corners: [DVec4; 8] = std::array::from_fn(|k| {
            let pick = |bit: usize, low: f64, top: f64| if k >> bit & 1 == 0 { low } else { top };
            place * DVec4::new(pick(0, -wide, wide), pick(1, -SPARE, high), pick(2, -long, long), 1.)
        });
        // 여덟 꼭짓점이 모두 화면의 한 면 밖이면 보이지 않는다.
        !(0..3).any(|k| corners.iter().all(|c| c[k] > c.w) || corners.iter().all(|c| c[k] < -c.w))
    }
    /// 한 칸은 재질마다 따로 그리므로 여러 번 온다.
    pub fn keep(self, list: &mut Vec<Self>) {
        if list.iter().all(|c| c.world.w_axis.distance_squared(self.world.w_axis) > 0.25) {
            list.push(self);
        }
    }
}

/// 셰이더의 `Around`. `sky`는 환경맵의 세기와 돌린 각이다.
pub(super) fn numbers(eye: DVec3, lights: &[Light], sky: [f64; 2], cars: &mut Vec<Car>) -> Vec<f32> {
    use std::f64::consts::PI;
    cars.sort_by(|a, b| a.away.total_cmp(&b.away));
    cars.truncate(CARS);
    let far = |l: &&Light| l.position.distance_squared(eye);
    let mut lamps: Vec<_> = lights.iter().filter(|l| l.kind == "point" && l.intensity > 0.).collect();
    lamps.sort_by(|a, b| far(a).total_cmp(&far(b)));
    lamps.truncate(LAMPS);
    let (mut up, mut down) = (DVec3::ZERO, DVec3::ZERO);
    for l in lights.iter().filter(|l| l.kind == "hemisphere") {
        up += l.color * l.intensity / PI;
        down += l.ground * l.intensity / PI;
    }
    let (sin, cos) = sky[1].sin_cos();
    let mut out = vec![[cars.len() as f64, lamps.len() as f64, sky[0], 0.], [cos, sin, 0., 0.], up.extend(0.).to_array(), down.extend(0.).to_array()];
    for l in &lamps {
        // 면의 방향을 모르므로 빛을 반만 받는다고 본다.
        out.push((l.position - eye).extend(l.distance).to_array());
        out.push((l.color * l.intensity * 0.5 / PI).extend(l.decay).to_array());
    }
    out.resize(4 + 2 * LAMPS, [0.; 4]);
    for c in cars.iter() {
        let [wide, long, high] = c.size;
        out.push(c.world.x_axis.truncate().normalize().extend(wide).to_array());
        out.push(c.world.z_axis.truncate().normalize().extend(long).to_array());
        out.push((c.world.w_axis.truncate() - eye).extend(high).to_array());
    }
    out.resize(NUMBERS / 4, [0.; 4]);
    out.concat().iter().map(|v| *v as f32).collect()
}

/// 색인 `count`개 가운데 고르게 떨어진 구간(첫 자리, 수). 모두 [`POINTS`]개를 넘지 않는다.
fn runs(count: u32) -> Vec<(u32, u32)> {
    const PARTS: u32 = 8;
    let each = POINTS / PARTS;
    if count <= POINTS {
        return vec![(0, count)];
    }
    (0..PARTS).map(|k| ((u64::from(count - each) * u64::from(k) / u64::from(PARTS - 1)) as u32, each)).collect()
}

/// 되풀이되는 무늬인지 물어 둔 그림. 묻는 데 올린 그림을 모두 훑으므로, 아직 올라오지 않은 것(None)은 새 그림이
/// 올라왔을 때만 다시 묻는다.
#[derive(Default)]
struct Patterns {
    known: Map<u32, Option<bool>>,
    /// 지난번에 본, 뒤늦게 올라온 그림의 수.
    landed: u64,
}

impl Patterns {
    /// 사라진 그림을 잊는다. `landed`가 늘었으면 기다리던 것도 잊어 다시 묻게 한다.
    fn renew(&mut self, landed: u64, there: impl Fn(&u32) -> bool) {
        let fresh = std::mem::replace(&mut self.landed, landed) != landed;
        self.known.retain(|id, known| (known.is_some() || !fresh) && there(id));
    }
    fn repeats(&mut self, id: u32, ask: impl FnOnce() -> Option<bool>) -> bool {
        *self.known.entry(id).or_insert_with(ask) == Some(true)
    }
}

/// 형상의 구간과 그림, 정점색을 쓰는지가 같으면 평균색도 같다.
type Swatch = (Key, Option<u32>, bool);

pub struct Mirror {
    /// 앞의 둘은 비칠 것 찾기로, 둘째는 고른 바닥의 그림이 있을 때 쓴다. 뒤의 셋은 `gloss.rs`의 나머지 단계다.
    steps: [g::RenderPipeline; 5],
    dye: g::RenderPipeline,
    around: g::Buffer,
    paints: g::Buffer,
    tints: g::TextureView,
    linear: g::Sampler,
    places: HashMap<Swatch, u32>,
    patterns: Patterns,
    /// 평균색을 처음부터 다시 담는다.
    blank: bool,
    /// 이번 프레임의 화면에 비출 차가 있다.
    beside: bool,
}

impl Mirror {
    pub(super) fn new(device: &g::Device, gate: &Gate) -> Self {
        let module = |label, text: String| device.create_shader_module(g::ShaderModuleDescriptor { label: Some(label), source: g::ShaderSource::Wgsl(text.into()) });
        let (steps, dye) = (module("mirror", seoul_shaders::mirror()), module("tint", seoul_shaders::TINT.into()));
        let step = |name: &'static str| {
            let make = || {
                device.create_render_pipeline(&g::RenderPipelineDescriptor {
                    label: Some(name),
                    layout: None,
                    vertex: g::VertexState { module: &steps, entry_point: Some("vertex"), buffers: &[], compilation_options: Default::default() },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(g::FragmentState { module: &steps, entry_point: Some(name), compilation_options: Default::default(), targets: &[Some(HDR.into())] }),
                    multiview_mask: None,
                    cache: None,
                })
            };
            firm(device, gate, name, || msl::rays(make))
        };
        let sum = g::BlendComponent { src_factor: g::BlendFactor::One, dst_factor: g::BlendFactor::One, operation: g::BlendOperation::Add };
        let field = |shader_location, format, offset| g::VertexAttribute { format, offset, shader_location };
        // `COMMON`의 uv와 색.
        let fields = [field(0, g::VertexFormat::Float32x2, 24), field(1, g::VertexFormat::Float32x3, 32)];
        let make = || {
            device.create_render_pipeline(&g::RenderPipelineDescriptor {
                label: Some("tint"),
                layout: None,
                vertex: g::VertexState {
                    module: &dye,
                    entry_point: Some("vertex"),
                    buffers: &[Some(g::VertexBufferLayout { array_stride: COMMON.stride.into(), step_mode: g::VertexStepMode::Vertex, attributes: &fields })],
                    compilation_options: Default::default(),
                },
                primitive: g::PrimitiveState { topology: g::PrimitiveTopology::PointList, ..Default::default() },
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(g::FragmentState {
                    module: &dye,
                    entry_point: Some("dye"),
                    compilation_options: Default::default(),
                    targets: &[Some(g::ColorTargetState { format: HDR, blend: Some(g::BlendState { color: sum, alpha: sum }), write_mask: g::ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let dye = firm(device, gate, "tint", make);
        let buffer = |label: &'static str, size: u64, usage: g::BufferUsages| device.create_buffer(&g::BufferDescriptor { label: Some(label), size, usage: usage | g::BufferUsages::COPY_DST, mapped_at_creation: false });
        let tints = device.create_texture(&g::TextureDescriptor {
            label: Some("tints"),
            size: g::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: g::TextureDimension::D2,
            format: HDR,
            usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        Self {
            steps: ["mirror", "planar", "soften", "widen", "blend"].map(step),
            dye,
            around: buffer("mirror", NUMBERS as u64 * 4, g::BufferUsages::UNIFORM),
            paints: buffer("paints", TABLE, g::BufferUsages::STORAGE),
            tints: tints.create_view(&Default::default()),
            linear: device.create_sampler(&g::SamplerDescriptor { mag_filter: g::FilterMode::Linear, min_filter: g::FilterMode::Linear, ..Default::default() }),
            places: HashMap::new(),
            patterns: Patterns::default(),
            blank: true,
            beside: false,
        }
    }

    /// 장면이 비었다.
    pub(super) fn leave(&mut self) {
        self.places.clear();
        self.patterns.known.clear();
        self.blank = true;
    }

    /// 이번 프레임의 표를 채우고 처음 보는 물체의 평균색을 뽑는다. `painted`는 위 단계에 든 차례이고 가까운 것이 앞이다.
    /// 다음 프레임에 마저 할 일이 있으면 참이다.
    pub(super) fn fill(&mut self, r: &Renderer, encoder: &mut g::CommandEncoder, painted: &[(Key, Paint)], numbers: &[f32], patient: bool) -> bool {
        let device = &r.gpu.device;
        self.beside = numbers[0] > 0.;
        self.patterns.renew(r.landed(), |id| r.textures.contains_key(id));
        if self.places.len() as u32 >= SLOTS {
            self.places.clear();
            self.blank = true;
        }
        let (mut todo, mut later) = (vec![], false);
        let mut table: Vec<[f32; 4]> = Vec::with_capacity(painted.len());
        for (key, paint) in painted {
            let swatch = (*key, paint.map, paint.mottled);
            let mut slot = if paint.known { self.places.get(&swatch).copied() } else { None };
            // 표지는 글자와 바탕이 섞인 색이 되므로 뺀다. 벽과 바닥의 그림은 모두 되풀이된다.
            let fits = |patterns: &mut Patterns| paint.map.is_none_or(|id| patterns.repeats(id, || r.pattern(id)));
            if paint.known && slot.is_none() && fits(&mut self.patterns) {
                let next = self.places.len() as u32;
                if next >= SLOTS || !patient && todo.len() >= AT_ONCE {
                    later = true;
                } else {
                    self.places.insert(swatch, next);
                    todo.push((swatch, next));
                    slot = Some(next);
                }
            }
            let [red, green, blue] = paint.colour;
            table.push([red, green, blue, slot.map_or(-1., |s| s as f32)]);
        }
        for (data, to) in [(bytemuck::cast_slice::<f32, u8>(numbers), &self.around), (bytemuck::cast_slice(&table), &self.paints)] {
            if !data.is_empty() {
                let staged = device.create_buffer_init(&g::util::BufferInitDescriptor { label: Some("mirror"), contents: data, usage: g::BufferUsages::COPY_SRC });
                encoder.copy_buffer_to_buffer(&staged, 0, to, 0, data.len() as u64);
            }
        }
        if !todo.is_empty() || self.blank {
            self.dye(r, encoder, &todo);
        }
        later
    }

    fn dye(&mut self, r: &Renderer, encoder: &mut g::CommandEncoder, todo: &[(Swatch, u32)]) {
        let load = if std::mem::take(&mut self.blank) { g::LoadOp::Clear(g::Color::TRANSPARENT) } else { g::LoadOp::Load };
        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: Some("tint"),
            color_attachments: &[Some(g::RenderPassColorAttachment { view: &self.tints, depth_slice: None, resolve_target: None, ops: g::Operations { load, store: g::StoreOp::Store } })],
            ..Default::default()
        });
        pass.set_pipeline(&self.dye);
        let none = r.blank_view();
        for (((id, from, count), map, mottled), slot) in todo {
            let Some(shape) = r.geometry.get(id) else { continue };
            let map = map.and_then(|id| r.textures.get(&id));
            let group = r.gpu.device.create_bind_group(&g::BindGroupDescriptor {
                label: Some("tint"),
                layout: &self.dye.get_bind_group_layout(0),
                entries: &[
                    g::BindGroupEntry { binding: 0, resource: g::BindingResource::TextureView(map.map_or(&none, |t| &t.view)) },
                    g::BindGroupEntry { binding: 1, resource: g::BindingResource::Sampler(&self.linear) },
                ],
            });
            pass.set_bind_group(0, &group, &[]);
            pass.set_vertex_buffer(0, shape.woven.slice(..));
            let runs = runs(*count);
            let points: u32 = runs.iter().map(|run| run.1).sum();
            // 셰이더가 읽는 자리, 정점색과 그림을 쓰는지, 점의 수.
            let who = slot | u32::from(*mottled) << 12 | u32::from(map.is_some()) << 13 | points << 14;
            if let Some(i) = &shape.index {
                pass.set_index_buffer(i.buffer.slice(..), i.format);
            }
            for (first, n) in runs {
                match &shape.index {
                    Some(i) => {
                        let first = i.first + from + first;
                        pass.draw_indexed(first..first + n, shape.base as i32, who..who + 1);
                    }
                    None => {
                        let first = shape.base + from + first;
                        pass.draw(first..first + n, who..who + 1);
                    }
                }
            }
        }
    }
}

/// `gloss.rs`가 제 단계 대신 쓰는 것.
pub struct Seen<'a> {
    pub mirror: &'a Mirror,
    /// 가까운 물체. 원점은 눈이다.
    pub things: &'a g::Tlas,
    /// 걸러 둔 환경맵.
    pub sky: &'a g::TextureView,
}

impl<'a> Seen<'a> {
    /// 광택 있는 재질이 없어도 비출 차가 화면에 있다.
    pub fn beside(&self) -> bool {
        self.mirror.beside
    }
    pub fn step(&self, k: usize, floor: bool) -> &'a g::RenderPipeline {
        &self.mirror.steps[if k == 0 && !floor { 0 } else { k + 1 }]
    }
    /// 그 단계에서 더 읽는 것.
    pub fn entries(&self, k: usize) -> Vec<g::BindGroupEntry<'a>> {
        let mirror = self.mirror;
        let entry = |binding, resource| g::BindGroupEntry { binding, resource };
        let mut out = vec![entry(8, mirror.around.as_entire_binding())];
        if k == 0 {
            out.push(entry(7, self.things.as_binding()));
            out.push(entry(9, mirror.paints.as_entire_binding()));
            out.push(entry(10, g::BindingResource::TextureView(&mirror.tints)));
            out.push(entry(11, g::BindingResource::TextureView(self.sky)));
        }
        out
    }
}

#[cfg(test)]
#[path = "mirror_tests.rs"]
mod tests;
