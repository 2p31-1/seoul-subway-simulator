//! 움직임 벡터. 화소마다 앞 장의 어디에 있었는지를 남긴다. 시간 방식 확대와 프레임 보간이 읽는다.
//!
//! 서 있는 것은 깊이와 두 장의 시점으로 다시 투영하고, 움직인 물체만 앞 장의 자리와 함께 한 번 더 그린다.
//! 켜지 않으면 [`Renderer::moves`](super::scene::Renderer)가 없고 아무것도 적지 않는다.
//!
//! 사람의 인스턴스는 눈에 가까운 32 m 칸을 기준으로 적으므로, 앞 장의 자리는 늘 앞 장의 마디와 앞 장의
//! 인스턴스를 짝지어 구한다.
use super::{
    gate::Gate,
    gloss::Lens,
    gpu::{DEPTH, Map, Values, firm},
    profile::Stamp,
    scene::{Instances, Keep, Placed, Uploads},
};
use glam::{DMat3, DMat4, DVec3};
use std::collections::HashMap;
use wgpu::{self as g, util::DeviceExt};

pub(super) const FORMAT: g::TextureFormat = g::TextureFormat::Rg16Float;
const EACH: u64 = size_of::<Placed>() as u64;
/// 물체 하나의 유니폼을 벌려 놓는 간격.
const APART: usize = 256;
/// 한 장에 이보다 멀리 간 인스턴스는 줄이 밀려 다른 물체가 온 것으로 본다. 초속 180 m이고 어림이다.
const HOP: f32 = 3.;
/// 이름이 있거나 마디가 옮긴 것은 느린 화면의 빠른 열차까지 따라간다.
const LEAP: f32 = 30.;

/// 객차 셰이더가 문과 손잡이를 움직이는 값.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Rail {
    doors: [f32; 2],
    sway: [f32; 3],
    height: f32,
    plug: f32,
}

impl Rail {
    /// 객차의 재질이 아니면 없다.
    pub fn of(values: &Values) -> Option<Self> {
        let doors = values.get("railDoors")?;
        let at = |name: &str, k: usize| values.get(name).and_then(|v| v.get(k)).map_or(0., |v| *v as f32);
        Some(Self {
            doors: [0, 1].map(|k| doors.get(k).map_or(0., |v| *v as f32)),
            sway: [0, 1, 2].map(|k| at("railMotion", k)),
            height: at("railSize", 1),
            plug: at("railPlug", 0),
        })
    }
}

/// 이번 장의 인스턴스를 앞 장의 자리에서 찾은 구간. `from`이 없으면 앞 장에 없던 것이다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    from: Option<u32>,
    to: u32,
    count: u32,
}

/// 이름으로 짝을 지어 이어진 것끼리 묶는다.
fn pair(old: &[u64], new: &[u64]) -> Vec<Run> {
    let places: HashMap<u64, u32> = old.iter().zip(0..).map(|(name, k)| (*name, k)).collect();
    let mut out: Vec<Run> = vec![];
    for (name, to) in new.iter().zip(0..) {
        let from = places.get(name).copied();
        if let Some(last) = out.last_mut()
            && last.from.map(|f| f + last.count) == from
        {
            last.count += 1;
            continue;
        }
        out.push(Run { from, to, count: 1 });
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// 이번 장에는 고쳐 쓰지 않았다. 지금 버퍼가 곧 앞 장의 것이다.
    Same,
    Kept { named: bool },
    /// 한 장에 두 번 차례가 바뀌어 짝을 잃었다.
    Lost,
}

/// 고쳐 쓰기 전의 인스턴스와 자세. 이번 장의 차례로 늘어놓았다.
struct Before {
    buffer: g::Buffer,
    poses: Option<(g::Texture, g::TextureView)>,
    state: State,
}

/// 고쳐 쓴 정점의 첫 바이트와 길이.
type Span = [u64; 2];

/// 형상 하나에서 지난번과 이번 장에 고쳐 쓴 구간. 앞 장의 정점은 지난번 구간만 뒤처져 있다.
#[derive(Default)]
struct Spans {
    last: Vec<Span>,
    now: Vec<Span>,
}

impl Spans {
    /// 이번 장에 `span`을 고친다. 그 전에 앞 장의 정점으로 옮길 구간을 돌려준다.
    fn touch(&mut self, span: Span) -> Vec<Span> {
        let late = if self.now.is_empty() { std::mem::take(&mut self.last) } else { vec![] };
        if !self.now.contains(&span) {
            self.now.push(span);
        }
        late
    }

    /// 한 장이 끝났다.
    fn turn(&mut self) {
        if !self.now.is_empty() {
            self.last = std::mem::take(&mut self.now);
        }
    }
}

/// 앞 장의 인스턴스.
pub(super) struct Old<'a> {
    pub buffer: &'a g::Buffer,
    pub poses: Option<&'a g::TextureView>,
    pub named: bool,
}

/// 움직인 그리기 하나.
pub(super) struct Mover {
    /// 버퍼와 첫 바이트.
    pub vertices: g::Buffer,
    /// 객차의 정점을 이번 장에 고쳐 썼으면 앞 장의 정점.
    pub bent: Option<g::Buffer>,
    pub stride: u32,
    pub base: u32,
    pub index: Option<(g::Buffer, g::IndexFormat, u32)>,
    /// 인스턴스의 버퍼와 첫 바이트(지금, 앞 장). 없으면 하나뿐이다.
    pub placed: Option<[(g::Buffer, u64); 2]>,
    /// 뼈, 무게, 자세(지금, 앞 장).
    pub rider: Option<([g::Buffer; 2], [g::TextureView; 2])>,
    /// 문과 손잡이(지금, 앞 장).
    pub rail: Option<[Rail; 2]>,
    /// 지금과 앞 장의 자리.
    pub world: [DMat4; 2],
    pub named: bool,
    pub runs: Vec<[(u32, u32); 2]>,
}

struct Tools {
    scene: g::BindGroupLayout,
    mover: g::BindGroupLayout,
    poses: g::BindGroupLayout,
    still: g::RenderPipeline,
    plain: g::RenderPipeline,
    /// 정점이 40바이트인 것.
    coach: g::RenderPipeline,
    rail: g::RenderPipeline,
    bent: g::RenderPipeline,
    rider: g::RenderPipeline,
    /// 인스턴스가 없는 물체의 자리.
    one: g::Buffer,
}

struct Picture {
    size: [u32; 2],
    texture: g::Texture,
    view: g::TextureView,
    depth: g::TextureView,
}

/// 앞 장에서 남긴 것과 이번 장에 움직인 것.
#[derive(Default)]
pub(super) struct Moves {
    /// 옮긴 그리기의 앞 장 자리.
    pub worlds: Map<u32, DMat4>,
    /// 값이 바뀐 객차 재질의 앞 장 값.
    pub slid: Map<u32, Rail>,
    before: Map<u32, Before>,
    /// 인스턴스의 이름과, 이번 장에 이름으로 지은 짝.
    names: Map<u32, Vec<u64>>,
    pairs: Map<u32, Vec<Run>>,
    /// 정점을 고쳐 쓴 적이 있는 형상과 그 앞 장의 정점.
    bent: Map<u32, (g::Buffer, Spans)>,
    last: Option<(Lens, [u32; 2])>,
    tools: Option<Tools>,
    picture: Option<Picture>,
    show: Option<(g::TextureFormat, g::RenderPipeline)>,
    pub list: Vec<Mover>,
    /// 이번 장은 앞 장과 이어지지 않는다. 벡터는 모두 0이고, 읽는 쪽도 쌓아 둔 그림을 버려야 한다.
    pub cut: bool,
    /// 눈도 물체도 그대로다. 벡터는 모두 0이다.
    pub quiet: bool,
}

/// 지금의 시점 좌표에서 앞 장의 화면으로, 지금의 화면에서 앞 장의 화면으로, 하늘의 것.
/// 원점에서 수십 km 떨어진 자리가 두 시점 사이에서 지워지게 f64로 먼저 곱한다.
fn paths(now: &Lens, was: &Lens) -> [DMat4; 3] {
    let turn = was.view * now.view.inverse();
    let flat = now.projection.inverse();
    let back = was.projection * turn;
    [back, back * flat, was.projection * DMat4::from_mat3(DMat3::from_mat4(turn)) * flat]
}

/// 시점이 이어지지 않는지. 문턱은 어림이다: 15 m는 시속 300 km를 초당 6장으로 볼 때보다 멀다.
fn cuts(now: &Lens, was: &Lens) -> bool {
    let turn = was.view * now.view.inverse();
    let zoom = now.projection.y_axis.y / was.projection.y_axis.y;
    turn.w_axis.truncate().length() > 15. || turn.z_axis.z < 0.5 || !(0.67..1.5).contains(&zoom)
}

/// 표본을 하나로 줄인 깊이가 밀려 있는 화소 수. 다중 표본의 첫 표본은 화소의 가운데에서 왼쪽 위로 비켜 있어, 그만큼
/// 오른쪽 아래로 밀어 그린 그림과 같다. 자리는 WebGPU와 Metal이 정해 둔 것이다.
///
/// 가운데로 맞춰 보면 물체의 가장자리에서 깊이는 물체의 것인데 벡터는 물체가 덮지 않아, 함께 달리는 객실이 땅에 서 있는
/// 것처럼 크게 움직인 벡터를 받는다.
pub(super) fn first(samples: u32) -> [f64; 2] {
    if samples == 4 { [0.125, 0.375] } else { [0.; 2] }
}

/// 그림을 `nudge` 화소만큼 밀어 그리는 투영.
pub(super) fn nudged(projection: &DMat4, nudge: [f64; 2], size: [u32; 2]) -> DMat4 {
    let by = |k: usize| 2. * nudge[k] / f64::from(size[k]);
    DMat4::from_translation(DVec3::new(by(0), by(1), 0.)) * *projection
}

fn floats(m: &DMat4) -> [f32; 16] {
    m.to_cols_array().map(|v| v as f32)
}

impl Moves {
    /// 다음 장을 이어지지 않는 것으로 본다. 장면을 새로 열거나 시점을 바꿀 때 부른다.
    pub fn forget(&mut self) {
        self.last = None;
        self.bent.clear();
    }

    /// 없어진 그리기.
    pub fn drop_draw(&mut self, id: u32) {
        self.worlds.remove(&id);
        self.before.remove(&id);
        self.names.remove(&id);
        self.pairs.remove(&id);
    }

    /// 없어진 형상.
    pub fn drop_shape(&mut self, id: u32) {
        self.bent.remove(&id);
    }

    /// 형상 `id`의 정점 `woven`을 고쳐 쓰기 전에 앞 장의 것을 남긴다. `uploads`에 고칠 자료보다 먼저 넣어야 한다.
    pub fn bend(&mut self, device: &g::Device, uploads: &mut Uploads, id: u32, woven: &g::Buffer, span: Span) {
        let (buffer, spans) = self.bent.entry(id).or_insert_with(|| {
            let made = device.create_buffer(&g::BufferDescriptor {
                label: Some("vertices before"),
                size: woven.size(),
                usage: g::BufferUsages::VERTEX | g::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            (made, Spans { last: vec![[0, woven.size()]], now: vec![] })
        });
        for [at, size] in spans.touch(span) {
            uploads.keep(Keep::Buffer { from: woven.clone(), at, to: buffer.clone(), spot: at, size });
        }
    }

    /// 이번 장에 정점을 고쳐 쓴 형상의 앞 장 정점.
    pub fn bent(&self, id: u32) -> Option<&g::Buffer> {
        self.bent.get(&id).filter(|b| !b.1.now.is_empty()).map(|b| &b.0)
    }

    /// 보이지 않게 된 인스턴스는 다시 나타날 때 새것이다.
    pub fn hide(&mut self, id: u32) {
        self.names.remove(&id);
    }

    /// 인스턴스를 쓰기 전에 그 차례를 알린다.
    pub fn name(&mut self, id: u32, who: &[u64]) {
        let old = self.names.insert(id, who.to_vec()).unwrap_or_default();
        self.pairs.insert(id, pair(&old, who));
    }

    /// 이번 장에 처음 고쳐 쓰기 전에 앞 장의 인스턴스를 옮겨 둔다. `uploads`에 고칠 자료보다 먼저 넣어야 한다.
    pub fn keep(&mut self, device: &g::Device, uploads: &mut Uploads, id: u32, i: &Instances) {
        let runs = self.pairs.remove(&id);
        let old = self.before.entry(id).or_insert_with(|| Before {
            buffer: device.create_buffer(&g::BufferDescriptor {
                label: Some("instances before"),
                size: u64::from(i.capacity.max(1)) * EACH,
                usage: g::BufferUsages::VERTEX | g::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            poses: i.poses.as_ref().map(|(table, _)| {
                let made = device.create_texture(&g::TextureDescriptor {
                    label: Some("poses before"),
                    size: table.size(),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: g::TextureDimension::D2,
                    format: table.format(),
                    usage: g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                let view = made.create_view(&Default::default());
                (made, view)
            }),
            state: State::Same,
        });
        if old.state != State::Same {
            if runs.is_some() {
                old.state = State::Lost;
            }
            return;
        }
        old.state = State::Kept { named: runs.is_some() };
        let all = || vec![Run { from: Some(0), to: 0, count: i.capacity }];
        for Run { from, to, count } in runs.unwrap_or_else(all) {
            let (spot, size) = (u64::from(to) * EACH, u64::from(count) * EACH);
            let Some(from) = from else {
                uploads.keep(Keep::Clear { to: old.buffer.clone(), spot, size });
                continue;
            };
            uploads.keep(Keep::Buffer { from: i.buffer.clone(), at: u64::from(i.first + from) * EACH, to: old.buffer.clone(), spot, size });
            if let (Some((table, _)), Some((kept, _))) = (&i.poses, &old.poses) {
                uploads.keep(Keep::Rows { from: table.clone(), row: from, to: kept.clone(), spot: to, rows: count });
            }
        }
    }

    /// 이번 장에 고쳐 쓴 인스턴스의 앞 장 것.
    pub fn before(&self, id: u32) -> Option<Old<'_>> {
        let old = self.before.get(&id)?;
        let State::Kept { named } = old.state else { return None };
        Some(Old { buffer: &old.buffer, poses: old.poses.as_ref().map(|p| &p.1), named })
    }

    /// 표본을 하나로 줄인 깊이에서 이번 장의 움직임을 그리고, 다음 장을 위해 지금의 시점을 남긴다.
    /// `lens`는 밀지 않은 시점이고, 깊이는 `nudge` 화소만큼 밀어 그린 것이다. 벡터에는 민 만큼이 들지 않는다.
    #[expect(clippy::too_many_arguments)]
    pub fn draw(&mut self, device: &g::Device, gate: &Gate, stamp: Option<Stamp>, encoder: &mut g::CommandEncoder, depth: &g::TextureView, size: [u32; 2], lens: &Lens, nudge: [f64; 2]) {
        let was = self.last.filter(|(was, old)| *old == size && !cuts(lens, was)).map(|l| l.0);
        self.cut = was.is_none();
        let was = was.unwrap_or(*lens);
        let list = std::mem::take(&mut self.list);
        let list = if self.cut { vec![] } else { list };
        self.quiet = list.is_empty() && (was.view, was.projection) == (lens.view, lens.projection);
        if self.picture.as_ref().is_none_or(|p| p.size != size) {
            self.picture = Some(Picture::new(device, size));
        }
        let tools = self.tools.get_or_insert_with(|| Tools::new(device, gate));
        let picture = self.picture.as_ref().unwrap();

        let seen = Lens { projection: nudged(&lens.projection, nudge, size), ..*lens };
        let [back, past, sky] = paths(&seen, &was);
        let mut scene: Vec<f32> = [seen.projection, back, past, sky].iter().flat_map(floats).collect();
        scene.extend([size[0] as f32, size[1] as f32, lens.near as f32, lens.far as f32]);
        scene.extend([nudge[0] as f32, nudge[1] as f32, 0., 0.]);
        let uniform = |data: &[u8]| device.create_buffer_init(&g::util::BufferInitDescriptor { label: Some("motion"), contents: data, usage: g::BufferUsages::UNIFORM });
        let scene = uniform(bytemuck::cast_slice(&scene));
        let mut data = vec![];
        for m in &list {
            data.extend_from_slice(bytemuck::cast_slice(&m.numbers(&lens.view)));
            data.resize(data.len().next_multiple_of(APART), 0);
        }
        data.resize(data.len().max(APART), 0);
        let movers = uniform(&data);
        let group = |layout: &g::BindGroupLayout, entries: &[g::BindGroupEntry]| device.create_bind_group(&g::BindGroupDescriptor { label: Some("motion"), layout, entries });
        let view = |binding, view| g::BindGroupEntry { binding, resource: g::BindingResource::TextureView(view) };
        let scene = group(&tools.scene, &[g::BindGroupEntry { binding: 0, resource: scene.as_entire_binding() }, view(1, depth)]);
        let part = g::BufferBinding { buffer: &movers, offset: 0, size: g::BufferSize::new(NUMBERS as u64 * 4) };
        let movers = group(&tools.mover, &[g::BindGroupEntry { binding: 0, resource: g::BindingResource::Buffer(part) }]);

        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: Some("motion"),
            color_attachments: &[Some(g::RenderPassColorAttachment {
                view: &picture.view,
                depth_slice: None,
                resolve_target: None,
                ops: g::Operations { load: g::LoadOp::Clear(g::Color::TRANSPARENT), store: g::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                view: &picture.depth,
                depth_ops: Some(g::Operations { load: g::LoadOp::Clear(1.), store: g::StoreOp::Discard }),
                stencil_ops: None,
            }),
            timestamp_writes: stamp.as_ref().map(Stamp::writes),
            ..Default::default()
        });
        pass.set_bind_group(0, &scene, &[]);
        if !self.cut {
            pass.set_pipeline(&tools.still);
            pass.draw(0..3, 0..1);
        }
        for (k, m) in list.iter().enumerate() {
            let pipeline = match (&m.rider, &m.rail, m.stride) {
                (Some(_), ..) => &tools.rider,
                _ if m.bent.is_some() => &tools.bent,
                (_, Some(_), _) => &tools.rail,
                (.., 40) => &tools.coach,
                _ => &tools.plain,
            };
            pass.set_pipeline(pipeline);
            pass.set_bind_group(1, &movers, &[(k * APART) as u32]);
            pass.set_vertex_buffer(0, m.vertices.slice(..));
            let still = [(tools.one.clone(), 0), (tools.one.clone(), 0)];
            for (slot, (buffer, at)) in m.placed.as_ref().unwrap_or(&still).iter().enumerate() {
                pass.set_vertex_buffer(slot as u32 + 1, buffer.slice(*at..));
            }
            if let Some((streams, [now, old])) = &m.rider {
                pass.set_bind_group(2, &group(&tools.poses, &[view(0, now), view(1, old)]), &[]);
                for (slot, buffer) in streams.iter().enumerate() {
                    pass.set_vertex_buffer(slot as u32 + 3, buffer.slice(..));
                }
            }
            if let Some(was) = &m.bent {
                pass.set_vertex_buffer(3, was.slice(..));
            }
            if let Some((buffer, format, _)) = &m.index {
                pass.set_index_buffer(buffer.slice(..), *format);
            }
            for [(a, b), (from, to)] in &m.runs {
                match &m.index {
                    Some((.., first)) => pass.draw_indexed(a + first..b + first, m.base as i32, *from..*to),
                    None => pass.draw(a + m.base..b + m.base, *from..*to),
                }
            }
        }
        drop(pass);

        self.last = Some((*lens, size));
        self.worlds.clear();
        self.slid.clear();
        self.pairs.clear();
        self.before.values_mut().for_each(|b| b.state = State::Same);
        self.bent.values_mut().for_each(|b| b.1.turn());
    }

    /// 움직임을 색으로 바꿔 `to`에 채운다.
    pub fn show(&mut self, device: &g::Device, gate: &Gate, encoder: &mut g::CommandEncoder, to: &g::Texture) {
        let Some(picture) = &self.picture else { return };
        let format = to.format();
        if self.show.as_ref().is_none_or(|s| s.0 != format) {
            let module = module(device);
            let made = firm(device, gate, "motion colours", || {
                device.create_render_pipeline(&g::RenderPipelineDescriptor {
                    label: Some("motion colours"),
                    layout: None,
                    vertex: g::VertexState { module: &module, entry_point: Some("whole"), buffers: &[], compilation_options: Default::default() },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(g::FragmentState { module: &module, entry_point: Some("colours"), compilation_options: Default::default(), targets: &[Some(format.into())] }),
                    multiview_mask: None,
                    cache: None,
                })
            });
            self.show = Some((format, made));
        }
        let pipeline = &self.show.as_ref().unwrap().1;
        let group = device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[g::BindGroupEntry { binding: 0, resource: g::BindingResource::TextureView(&picture.view) }],
        });
        let view = to.create_view(&Default::default());
        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: Some("motion colours"),
            color_attachments: &[Some(g::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: Default::default() })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// 마지막으로 그린 움직임을 읽는 면.
    pub fn view(&self) -> Option<&g::TextureView> {
        self.picture.as_ref().map(|p| &p.view)
    }

    /// 마지막으로 그린 움직임. 0행이 아래쪽이다.
    pub fn texture(&self) -> Option<&g::Texture> {
        self.picture.as_ref().map(|p| &p.texture)
    }
}

/// 물체 하나의 유니폼에 든 실수의 수.
const NUMBERS: usize = 48;

impl Mover {
    /// 셰이더의 `Mover`.
    fn numbers(&self, view: &DMat4) -> Vec<f32> {
        let mut out: Vec<f32> = self.world.iter().flat_map(|w| floats(&(*view * *w))).collect();
        let [now, old] = self.rail.unwrap_or_default();
        out.extend([now.doors[0], now.doors[1], old.doors[0], old.doors[1]]);
        for r in [now, old] {
            out.extend([r.sway[0], r.sway[1], r.sway[2], 0.]);
        }
        // 이름 없이 다시 늘어놓은 인스턴스는 멀리 뛰지 못하게 한다. 사람은 셰이더가 옷을 몇 cm 고친다.
        let reach = if self.placed.is_some() && !self.named { HOP } else { LEAP };
        let slack = if self.rider.is_some() { 0.10 } else { 0.015 };
        out.extend([now.plug, now.height, reach, slack]);
        debug_assert_eq!(out.len(), NUMBERS);
        out
    }
}

impl Picture {
    fn new(device: &g::Device, size: [u32; 2]) -> Self {
        let make = |format, usage| {
            device.create_texture(&g::TextureDescriptor {
                label: Some("motion"),
                size: g::Extent3d { width: size[0].max(1), height: size[1].max(1), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: g::TextureDimension::D2,
                format,
                usage: g::TextureUsages::RENDER_ATTACHMENT | usage,
                view_formats: &[],
            })
        };
        let texture = make(FORMAT, g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_SRC);
        // 패스 안에서만 쓴다. Apple GPU에서는 메모리를 차지하지 않는다.
        let depth = make(DEPTH, g::TextureUsages::TRANSIENT_ATTACHMENT);
        Self { size, view: texture.create_view(&Default::default()), depth: depth.create_view(&Default::default()), texture }
    }
}

fn module(device: &g::Device) -> g::ShaderModule {
    device.create_shader_module(g::ShaderModuleDescriptor { label: Some("motion"), source: g::ShaderSource::Wgsl(include_str!("motion.wgsl").into()) })
}

impl Tools {
    fn new(device: &g::Device, gate: &Gate) -> Self {
        let module = module(device);
        let uniform = |binding, has_dynamic_offset| g::BindGroupLayoutEntry {
            binding,
            visibility: g::ShaderStages::VERTEX_FRAGMENT,
            ty: g::BindingType::Buffer { ty: g::BufferBindingType::Uniform, has_dynamic_offset, min_binding_size: None },
            count: None,
        };
        let table = |binding, visibility| g::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: g::BindingType::Texture { sample_type: g::TextureSampleType::Float { filterable: false }, view_dimension: g::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let group = |entries: &[g::BindGroupLayoutEntry]| device.create_bind_group_layout(&g::BindGroupLayoutDescriptor { label: Some("motion"), entries });
        let scene = group(&[uniform(0, false), table(1, g::ShaderStages::FRAGMENT)]);
        let mover = group(&[uniform(0, true)]);
        let poses = group(&[table(0, g::ShaderStages::VERTEX), table(1, g::ShaderStages::VERTEX)]);
        let layout = |groups: &[Option<&g::BindGroupLayout>]| {
            device.create_pipeline_layout(&g::PipelineLayoutDescriptor { label: Some("motion"), bind_group_layouts: groups, immediate_size: 0 })
        };
        let alone = layout(&[Some(&scene)]);
        let few = layout(&[Some(&scene), Some(&mover)]);
        let many = layout(&[Some(&scene), Some(&mover), Some(&poses)]);

        use g::VertexFormat as F;
        let field = |shader_location, format, offset| g::VertexAttribute { format, offset, shader_location };
        let columns = |first: u32| [0u32, 1, 2, 3].map(|k| field(first + k, F::Float32x3, u64::from(k) * 12));
        let (now, old) = (columns(1), columns(5));
        let placed = |attributes| Some(g::VertexBufferLayout { array_stride: EACH, step_mode: g::VertexStepMode::Instance, attributes });
        let corner = |array_stride, attributes| Some(g::VertexBufferLayout { array_stride, step_mode: g::VertexStepMode::Vertex, attributes });
        let position = [field(0, F::Float32x3, 0)];
        // `CoachVertex`의 자리.
        let sliding = [field(0, F::Float32x3, 0), field(9, F::Uint8x4, 32), field(10, F::Snorm16x2, 36)];
        let was = [field(11, F::Float32x3, 0)];
        let (bones, weights) = ([field(9, F::Float32x4, 0)], [field(10, F::Float32x3, 0)]);
        let build = |vertex: &str, fragment: &str, layout: &g::PipelineLayout, buffers: &[Option<g::VertexBufferLayout>], solid: bool| {
            firm(device, gate, "motion", || {
                device.create_render_pipeline(&g::RenderPipelineDescriptor {
                    label: Some("motion"),
                    layout: Some(layout),
                    vertex: g::VertexState { module: &module, entry_point: Some(vertex), buffers, compilation_options: Default::default() },
                    primitive: Default::default(),
                    depth_stencil: Some(g::DepthStencilState {
                        format: DEPTH,
                        depth_write_enabled: Some(solid),
                        depth_compare: Some(if solid { g::CompareFunction::LessEqual } else { g::CompareFunction::Always }),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    fragment: Some(g::FragmentState { module: &module, entry_point: Some(fragment), compilation_options: Default::default(), targets: &[Some(FORMAT.into())] }),
                    multiview_mask: None,
                    cache: None,
                })
            })
        };
        Self {
            still: build("cover", "still", &alone, &[], false),
            plain: build("plain", "moved", &few, &[corner(44, &position[..]), placed(&now[..]), placed(&old[..])], true),
            coach: build("plain", "moved", &few, &[corner(40, &position[..]), placed(&now[..]), placed(&old[..])], true),
            rail: build("rail", "moved", &few, &[corner(40, &sliding[..]), placed(&now[..]), placed(&old[..])], true),
            bent: build("bent", "moved", &few, &[corner(40, &sliding[..]), placed(&now[..]), placed(&old[..]), corner(40, &was[..])], true),
            rider: build("rider", "moved", &many, &[corner(44, &position[..]), placed(&now[..]), placed(&old[..]), corner(16, &bones[..]), corner(12, &weights[..])], true),
            one: device.create_buffer_init(&g::util::BufferInitDescriptor {
                label: Some("motion"),
                contents: bytemuck::cast_slice(&super::scene::PLACED),
                usage: g::BufferUsages::VERTEX,
            }),
            scene,
            mover,
            poses,
        }
    }
}

#[cfg(test)]
#[path = "motion_tests.rs"]
mod tests;
