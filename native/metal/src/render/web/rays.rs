//! 하드웨어 광선으로 그리는 구석의 그늘. 같은 가속 구조로 열차 옆면과 안전문 유리의 반사도 채운다(`mirror.rs`).
//!
//! 화면의 깊이로만 구한 그늘은 화면 밖이나 앞 물체에 가린 것을
//! 모른다. 가까운 물체를 가속 구조에 담고 보이는 면에서 짧은 광선을 쏘아 그 빈 곳을 채운다.
//!
//! 절반 크기에서 화소마다 두 줄기를 쏘고 두 방향으로 흐린 뒤, 화면에서 구한 그늘과 견주어 더 어두운 쪽을
//! 남긴다. 가속 구조에 없는 것(사람, 투명한 것, 셰이더가 움직이는 것)은 전처럼 화면에서 구한 그늘만 받는다.
//!
//! 가속 구조는 정점 버퍼와 따로 메모리를 쓴다. 그래서 눈 가까이만, 임시 버퍼까지 더해 정한 크기까지만 담는다.
//!
//! 광선에만 쓰는 것은 모두 [`Rays`] 안에 있고 끄면 통째로 없앤다. 인스턴스의 자리는 평소에 GPU의 버퍼에만
//! 있으므로 켤 때 한 번 되읽고([`Renderer::recall`]), 그 뒤로는 고쳐 쓰는 것을 따라 적는다. 켠 뒤에 올리는
//! 것만 담으면 이미 서 있는 선로와 역이 다시 만들 때까지 빠진다.
use super::{
    gate::Gate,
    gloss::Lens,
    gpu::{Gpu, Map, firm},
    mirror::{self, Car, Mirror, Paint, Seen},
    msl,
    native::NATIVE,
    profile::Stamp,
    scene::{CLUSTER, COACH, Geometry, Instances, Placed, Renderer},
    scn::{self, Kind, Pass},
};
use glam::{DMat4, DVec3, DVec4};
use objc2::{
    msg_send,
    rc::{Retained, autoreleasepool},
    runtime::{AnyClass, AnyObject, ProtocolObject},
};
use objc2_metal::{MTLAccelerationStructureSizes, MTLDevice, MTLGPUFamily};
use seoul_port::model::CoachVertex;
use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use wgpu::{self as g, util::DeviceExt};

type Metal = g::hal::api::Metal;

/// 하드웨어가 없는 기기에서 그림만 확인하는 실행 인자.
pub const SOFT: &str = "--soft-rays";

/// 그늘을 그리는 거리와 광선의 길이(m). 눈으로 보고 고칠 추정값이다.
const REACH: f64 = 30.;
const RAY: f64 = 1.2;
/// 한 번에 담는 물체의 수.
const MOST: usize = 4096;
/// 광선에 쓰는 메모리 전체의 한도. 가속 구조와 그 임시 버퍼, 인스턴스의 자리, 절반 크기의 그림을 모두 더한다.
/// 눈으로 보고 고칠 추정값이다.
const ALL: u64 = 64 << 20;
/// 하나가 임시 버퍼까지 더해 쓸 수 있는 한도.
const ONE: u64 = 32 << 20;
/// 더 가까운 것이 들어올 때, 이만큼(m) 더 먼 것부터 자리를 내준다. 비슷한 거리의 둘이 번갈아 드나들지 않게 한다.
const MARGIN: f64 = 2.;
/// GPU에 동시에 걸려 있을 수 있는 프레임. 위 단계의 임시 버퍼가 이만큼 겹친다.
const FLIGHT: u64 = 3;
/// 달리는 동안 한 프레임에 만드는 삼각형. 이보다 큰 물체는 혼자 만든다.
const TRIANGLES: u32 = 64_000;
/// 이만큼의 프레임 동안 쓰지 않은 가속 구조는 버린다.
const KEEP: u64 = 120;

const SHADE: g::TextureFormat = g::TextureFormat::Rg16Float;

fn apple9(device: &ProtocolObject<dyn MTLDevice>) -> bool {
    device.supportsFamily(MTLGPUFamily::Apple9)
}

/// 기기를 열 때 청할 기능. wgpu는 iOS 18, macOS 15부터 `supportsRaytracing`과
/// `supportsRaytracingFromRender`를 물어 알려 준다. 소프트웨어로 흉내 내는 GPU도 참이라고 하므로
/// 광선 하드웨어가 있는 Apple9부터만 켠다.
pub fn features(adapter: &g::Adapter) -> g::Features {
    let ray = g::Features::EXPERIMENTAL_RAY_QUERY;
    // SAFETY: 기기를 빌려 묻기만 한다.
    let fast = || unsafe { adapter.as_hal::<Metal>().is_some_and(|a| apple9(a.raw_device())) };
    if adapter.features().contains(ray) && (fast() || std::env::args().any(|a| a == SOFT)) { ray } else { g::Features::empty() }
}
/// 이 기기를 광선을 쓰도록 열었는지.
pub fn supported(device: &g::Device) -> bool {
    device.features().contains(g::Features::EXPERIMENTAL_RAY_QUERY)
}
/// GPU에 광선 하드웨어가 있는지. OS가 낮으면 있어도 쓰지 못한다.
pub fn hardware(device: &g::Device) -> bool {
    // SAFETY: 기기를 빌려 묻기만 한다.
    unsafe { device.as_hal::<Metal>().is_some_and(|d| apple9(d.raw_device())) }
}

/// 형상의 번호와 그 안의 구간(첫 색인, 수). 이식한 형상의 번호는 다시 쓰이지 않는다.
pub(super) type Key = (u32, u32, u32);

/// 가까이 있는 물체 하나.
#[derive(Clone, Debug, PartialEq)]
struct Found {
    key: Key,
    away: f64,
    /// 눈을 원점으로 한 변환. 위 세 행을 행부터 적는다.
    place: [f32; 12],
    paint: Paint,
}

/// 물체를 감싼 구까지의 거리.
fn gap(eye: DVec3, m: &DMat4, [x, y, z, r]: [f64; 4]) -> f64 {
    let scale = [m.x_axis, m.y_axis, m.z_axis].map(|a| a.truncate().length_squared()).into_iter().fold(0., f64::max).sqrt();
    (m.transform_point3(DVec3::new(x, y, z)).distance(eye) - r * scale).max(0.)
}
/// 세계 좌표는 수 km라 `f32`로 옮기기 전에 눈의 자리를 뺀다.
fn rows(m: &DMat4, eye: DVec3) -> [f32; 12] {
    let t = m.w_axis.truncate() - eye;
    let row = |k: usize| [m.x_axis[k], m.y_axis[k], m.z_axis[k], t[k]].map(|v| v as f32);
    let [a, b, c] = [0, 1, 2].map(row);
    std::array::from_fn(|k| [a, b, c][k / 4][k % 4])
}
/// 인스턴스의 자리와 색. 네 열을 세 수씩 적고 색이 뒤따른다.
type Place = Placed;

fn spots(instances: &[Placed]) -> impl Iterator<Item = Place> {
    instances.iter().copied()
}
fn placed(p: &Place) -> DMat4 {
    let column = |c: usize, w: f64| DVec4::new(p[c * 3] as f64, p[c * 3 + 1] as f64, p[c * 3 + 2] as f64, w);
    DMat4::from_cols(column(0, 0.), column(1, 0.), column(2, 0.), column(3, 1.))
}
/// 가까운 것부터 남긴다.
fn nearest(found: &mut Vec<Found>) {
    found.sort_by(|a, b| a.away.total_cmp(&b.away));
    found.truncate(MOST);
}
/// 가속 구조의 바이트와 만드는 동안에만 쓰는 임시 버퍼의 바이트.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Weight {
    body: u64,
    scratch: u64,
}
impl Weight {
    fn whole(self) -> u64 {
        self.body.saturating_add(self.scratch)
    }
}

#[derive(Debug, Default, PartialEq)]
struct Plan {
    build: Vec<Key>,
    /// 자리를 내줄 것.
    drop: Vec<Key>,
    /// 다음 프레임에 마저 할 일이 있다.
    later: bool,
}

/// 이번에 만들고 버릴 것. `wanted`는 아직 없는 것을 가까운 순서로, `held`는 이미 있는 것과 그 거리와 바이트를 먼 순서로
/// 적는다. 지금 쓰지 않는 것은 끝없이 멀다. `free`는 한도까지 남은 바이트로 넘쳤으면 음수고, `coming`은 GPU가 하던 일을
/// 끝내면 돌아올 바이트다.
fn plan(wanted: &[(Key, f64, Weight)], held: &[(Key, f64, u64)], mut free: i64, coming: u64) -> Plan {
    let (mut out, mut triangles, mut coming) = (Plan::default(), 0, coming as i64);
    let mut held = held.iter().peekable();
    // 화면이 커지거나 인스턴스가 늘어 넘쳤으면 만들 것이 없어도 비운다.
    while free + coming < 0
        && let Some((key, _, bytes)) = held.next()
    {
        coming += *bytes as i64;
        out.drop.push(*key);
        out.later = true;
    }
    for (key, away, weight) in wanted {
        if weight.whole() > ONE {
            continue;
        }
        let need = weight.whole() as i64;
        if need <= free {
            triangles += key.2 / 3;
            if !out.build.is_empty() && triangles > TRIANGLES {
                out.later = true;
                break;
            }
            free -= need;
            coming += weight.scratch as i64;
            out.build.push(*key);
            continue;
        }
        // 비우면 들어가는지 먼저 본다. 들어가지 못할 것 때문에 버리면 다음 프레임에 다시 만들게 된다.
        let (mut gain, mut gone) = (0, vec![]);
        let mut rest = held.clone();
        while need > free + coming + gain
            && let Some((old, _, bytes)) = rest.next_if(|h| h.1 > away + MARGIN)
        {
            gain += *bytes as i64;
            gone.push(*old);
        }
        if need <= free + coming + gain {
            // 자리는 GPU가 다 쓴 뒤에 난다. 그사이 더 먼 것이 채우지 않게 여기서 멈춘다.
            out.drop.extend(gone);
            out.later = true;
            break;
        }
    }
    out
}

fn size(geometry: &Geometry, key: Key) -> g::BlasTriangleGeometrySizeDescriptor {
    let index = geometry.index.as_ref();
    g::BlasTriangleGeometrySizeDescriptor {
        vertex_format: g::VertexFormat::Float32x3,
        vertex_count: if index.is_some() { geometry.vertices } else { key.2 },
        index_format: index.map(|i| i.format),
        index_count: index.map(|_| key.2),
        flags: g::AccelerationStructureGeometryFlags::OPAQUE,
    }
}

/// 만들기 전에 Metal에 묻는 가속 구조의 바이트. wgpu는 크기를 알려 주지 않는다. `describe`는 빈 버퍼를 받아 설명을 적는다.
fn ask(device: &g::Device, describe: impl FnOnce(&AnyObject) -> Option<Retained<AnyObject>>) -> Option<Weight> {
    // SAFETY: 머리 파일의 메서드를 그 형식대로 부르고 묻기만 한다. 버퍼의 내용은 읽지 않는다.
    autoreleasepool(|_| unsafe {
        let metal = device.as_hal::<Metal>()?;
        let raw: &ProtocolObject<dyn MTLDevice> = metal.raw_device();
        let blank: Option<Retained<AnyObject>> = msg_send![raw, newBufferWithLength: 16usize, options: 0usize];
        let whole = describe(&*blank?)?;
        let sizes: MTLAccelerationStructureSizes = msg_send![raw, accelerationStructureSizesWithDescriptor: &*whole];
        Some(Weight { body: sizes.accelerationStructureSize as u64, scratch: sizes.buildScratchBufferSize as u64 })
    })
}
/// 물체 하나의 것.
fn weigh(device: &g::Device, size: &g::BlasTriangleGeometrySizeDescriptor, stride: u32) -> Option<Weight> {
    const FLOAT3: usize = 30;
    let triangles = size.index_count.unwrap_or(size.vertex_count) as usize / 3;
    // SAFETY: MTLAccelerationStructure.h의 속성을 그 형식대로 적는다.
    ask(device, |blank| unsafe {
        let mesh: Retained<AnyObject> = msg_send![AnyClass::get(c"MTLAccelerationStructureTriangleGeometryDescriptor")?, new];
        let _: () = msg_send![&mesh, setVertexBuffer: blank];
        let _: () = msg_send![&mesh, setVertexStride: stride as usize];
        let _: () = msg_send![&mesh, setVertexFormat: FLOAT3];
        if let Some(format) = size.index_format {
            let _: () = msg_send![&mesh, setIndexBuffer: blank];
            let _: () = msg_send![&mesh, setIndexType: usize::from(format == g::IndexFormat::Uint32)];
        }
        let _: () = msg_send![&mesh, setTriangleCount: triangles];
        let _: () = msg_send![&mesh, setOpaque: true];
        let list: Retained<AnyObject> = msg_send![AnyClass::get(c"NSArray")?, arrayWithObject: &*mesh];
        let whole: Retained<AnyObject> = msg_send![AnyClass::get(c"MTLPrimitiveAccelerationStructureDescriptor")?, new];
        let _: () = msg_send![&whole, setGeometryDescriptors: &*list];
        Some(whole)
    })
}
/// 물체를 [`MOST`]개까지 담는 위 단계의 것. wgpu가 적는 설명과 같다.
fn weigh_top(device: &g::Device) -> Option<Weight> {
    const INDIRECT: usize = 3;
    const FAST_BUILD: usize = 1 << 1;
    // SAFETY: 위와 같다.
    ask(device, |blank| unsafe {
        let whole: Retained<AnyObject> = msg_send![AnyClass::get(c"MTLInstanceAccelerationStructureDescriptor")?, new];
        let _: () = msg_send![&whole, setInstanceDescriptorType: INDIRECT];
        let _: () = msg_send![&whole, setInstanceCount: MOST];
        let _: () = msg_send![&whole, setInstanceDescriptorBuffer: blank];
        let _: () = msg_send![&whole, setUsage: FAST_BUILD];
        Some(whole)
    })
}
/// 위 단계에 늘 드는 바이트. 구조와 인스턴스 버퍼가 하나씩, 임시 버퍼와 올리는 버퍼가 프레임마다 하나씩이다.
fn top(device: &g::Device) -> u64 {
    /// `MTLIndirectAccelerationStructureInstanceDescriptor`의 바이트.
    const EACH: u64 = 72;
    let list = MOST as u64 * EACH;
    // 답이 없을 때의 값은 어림이다.
    let w = weigh_top(device).unwrap_or(Weight { body: 1 << 20, scratch: 1 << 20 });
    w.body + list + FLIGHT * (w.scratch + list)
}
fn tlas(device: &g::Device) -> g::Tlas {
    device.create_tlas(&g::CreateTlasDescriptor {
        label: Some("near things"),
        max_instances: MOST as u32,
        flags: g::AccelerationStructureFlags::PREFER_FAST_BUILD,
        update_mode: g::AccelerationStructureUpdateMode::Build,
    })
}
fn halved(size: [u32; 2]) -> [u32; 2] {
    size.map(|v| v.div_ceil(2).max(1))
}

struct Solid {
    blas: g::Blas,
    body: u64,
    /// 마지막으로 쓴 프레임.
    seen: u64,
    /// GPU가 다 만들었다. wgpu는 만들기와 쓰기 사이에 Metal의 장벽을 두지 않으므로 끝난 뒤에만 쓴다.
    ready: Arc<AtomicBool>,
}

pub struct Rays {
    /// 쏘기, 가로 흐리기, 세로 흐리기, 합치기.
    pipelines: [g::RenderPipeline; 4],
    halves: Option<([u32; 2], [g::TextureView; 2])>,
    values: g::Buffer,
    tlas: g::Tlas,
    /// `tlas`에 넣은 차례대로 그 물체와 색.
    painted: Vec<(Key, Paint)>,
    mirror: Mirror,
    /// 지난번에 `tlas`에 넣은 수.
    filled: usize,
    solids: HashMap<Key, Solid>,
    /// 물어 둔 크기. 한도를 넘어 만들지 않은 것도 있다.
    weights: HashMap<Key, Weight>,
    /// 이식한 모델의 인스턴스가 선 자리. 그릴 때는 버퍼만 쓴다.
    places: HashMap<u32, Vec<Place>>,
    /// 셰이더가 미는 문짝이 든 형상.
    slides: HashSet<u32>,
    /// 켠 뒤에 정점을 고쳐 쓴 형상.
    stirred: HashSet<u32>,
    /// 위 단계에 늘 드는 바이트.
    top: u64,
    /// 놓았지만 GPU가 아직 쓰고 있을 수 있는 바이트.
    dues: Vec<(u64, Arc<AtomicBool>)>,
    frame: u64,
    /// 가까운 것이 다 들어 있다. 아니면 멈춘 화면도 한 번 더 그려야 한다.
    settled: bool,
    /// 이번 프레임의 명령이 끝났는지 적을 곳.
    fresh: Option<Arc<AtomicBool>>,
}

/// 켤 때 GPU에서 되읽은 것.
#[derive(Default)]
pub(super) struct Recalled {
    places: HashMap<u32, Vec<Place>>,
    slides: HashSet<u32>,
}

impl Rays {
    fn new(device: &g::Device, gate: &Gate, known: Recalled) -> Self {
        let module = device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("rays"),
            source: g::ShaderSource::Wgsl(seoul_shaders::RAYS.into()),
        });
        let darker = g::BlendComponent { src_factor: g::BlendFactor::One, dst_factor: g::BlendFactor::One, operation: g::BlendOperation::Min };
        let pipeline = |name: &'static str| {
            let joins = name == "join";
            let target = g::ColorTargetState {
                format: SHADE,
                blend: joins.then_some(g::BlendState { color: darker, alpha: darker }),
                // 초록에는 화면에서 구한 그늘의 거리가 있다.
                write_mask: if joins { g::ColorWrites::RED } else { g::ColorWrites::ALL },
            };
            let make = || {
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
            };
            firm(device, gate, name, || msl::rays(make))
        };
        Self {
            pipelines: ["trace", "across", "along", "join"].map(pipeline),
            halves: None,
            values: device.create_buffer(&g::BufferDescriptor {
                label: Some("rays"),
                size: 80,
                usage: g::BufferUsages::UNIFORM | g::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            tlas: tlas(device),
            painted: vec![],
            mirror: Mirror::new(device, gate),
            filled: 0,
            solids: HashMap::new(),
            weights: HashMap::new(),
            places: known.places,
            slides: known.slides,
            stirred: HashSet::new(),
            top: top(device),
            dues: vec![],
            frame: 0,
            settled: false,
            fresh: None,
        }
    }

    /// 가속 구조를 담기 전에 이미 드는 바이트. `size`는 장면의 크기다.
    fn fixed(&self, size: [u32; 2]) -> u64 {
        let [w, h] = halved(size).map(u64::from);
        let places: usize = self.places.values().map(|p| p.len() * size_of::<Place>()).sum();
        // 절반 크기의 그림은 화소마다 네 바이트로 둘이다.
        self.top + places as u64 + w * h * 8 + mirror::BYTES
    }
    fn due(&self) -> u64 {
        self.dues.iter().map(|d| d.0).sum()
    }
    fn bytes(&self, size: [u32; 2]) -> u64 {
        self.fixed(size) + self.due() + self.solids.values().map(|s| s.body).sum::<u64>()
    }

    /// 새 인스턴스의 자리를 적어 둔다.
    pub(super) fn place(&mut self, id: u32, instances: &[Placed]) {
        self.places.insert(id, spots(instances).collect());
    }
    /// 고쳐 쓴 인스턴스를 따라 적는다.
    pub(super) fn move_to(&mut self, id: u32, first: usize, instances: &[Placed]) {
        if let Some(kept) = self.places.get_mut(&id).and_then(|p| p.get_mut(first..first + instances.len())) {
            kept.iter_mut().zip(spots(instances)).for_each(|(to, from)| *to = from);
        }
    }
    pub(super) fn forget(&mut self, id: u32) {
        self.places.remove(&id);
    }
    /// 새 객차의 형상.
    pub(super) fn board(&mut self, id: u32, vertices: &[CoachVertex]) {
        if vertices.iter().any(|v| v.slide != [0; 2]) {
            self.slides.insert(id);
        }
    }
    /// 정점을 고쳐 쓴 형상은 가속 구조와 어긋나므로 더는 담지 않는다.
    pub(super) fn stir(&mut self, id: u32) {
        self.stirred.insert(id);
    }
    /// 장면이 비었다. 다음 장면을 짓는 동안은 그리지 않아 [`Self::fill`]이 버릴 틈이 없으므로 여기서 놓는다.
    pub(super) fn leave(&mut self, device: &g::Device) {
        self.drop_solids(|_, _| true);
        self.weights.clear();
        self.painted.clear();
        self.mirror.leave();
        self.settled = false;
        // 위 단계도 담은 것을 붙잡는다.
        if std::mem::take(&mut self.filled) > 0 {
            self.tlas = tlas(device);
        }
    }
    pub(super) fn settled(&self) -> bool {
        self.settled
    }
    /// 이번 프레임의 반사에 쓸 것. `sky`는 걸러 둔 환경맵이다.
    pub(super) fn seen<'a>(&'a self, sky: &'a g::TextureView) -> Seen<'a> {
        Seen { mirror: &self.mirror, things: &self.tlas, sky }
    }

    /// 버린 것의 바이트는 이번 프레임까지 GPU가 끝내야 돌아온다.
    fn drop_solids(&mut self, gone: impl Fn(&Key, &Solid) -> bool) {
        let bytes: u64 = self.solids.extract_if(|k, s| gone(k, s)).map(|(_, s)| s.body).sum();
        if bytes > 0 {
            self.dues.push((bytes, self.fresh.get_or_insert_default().clone()));
        }
    }

    /// 가까운 물체로 이번 프레임의 구조를 짓는다. 쏠 것이 없으면 거짓이고, 메모리가 모자라면 오류다.
    fn fill(&mut self, gpu: &Gpu, encoder: &mut g::CommandEncoder, mut found: Vec<Found>, geometry: &Map<u32, Geometry>, size: [u32; 2], patient: bool) -> Result<bool, ()> {
        nearest(&mut found);
        self.frame += 1;
        let now = self.frame;
        if patient {
            // 앞 프레임까지의 일이 모두 끝나면 버린 것도 돌아와 있다.
            _ = gpu.device.poll(g::PollType::wait_indefinitely());
            self.dues.clear();
        }
        self.dues.retain(|d| !d.1.load(Ordering::Acquire));
        // 같은 형상은 가장 가까운 것의 거리로 한 번만 센다.
        let (mut order, mut away) = (vec![], HashMap::new());
        for f in &found {
            if away.contains_key(&f.key) {
                continue;
            }
            away.insert(f.key, f.away);
            if let Some(s) = self.solids.get_mut(&f.key) {
                s.seen = now;
            }
            if let Some(shape) = geometry.get(&f.key.0) {
                let ask = || weigh(&gpu.device, &self::size(shape, f.key), shape.layout.stride).unwrap_or(Weight { body: u64::MAX, scratch: 0 });
                order.push((f.key, f.away, *self.weights.entry(f.key).or_insert_with(ask)));
            }
        }
        self.weights.retain(|k, _| geometry.contains_key(&k.0));
        self.slides.retain(|id| geometry.contains_key(id));
        self.stirred.retain(|id| geometry.contains_key(id));
        self.drop_solids(|k, s| now - s.seen >= KEEP || !geometry.contains_key(&k.0));
        // 달리는 동안은 한 번에 조금씩, 캡처는 다 갖출 때까지 되풀이한다. 되풀이할 때마다 더 가까운 것으로 바뀌므로 끝난다.
        for _ in 0..=order.len() * 2 {
            let wanted: Vec<_> = order.iter().filter(|w| !self.solids.contains_key(&w.0)).copied().collect();
            let mut held: Vec<_> = self.solids.iter().map(|(k, s)| (*k, away.get(k).copied().unwrap_or(f64::INFINITY), s.body)).collect();
            held.sort_by(|a, b| b.1.total_cmp(&a.1));
            let plan = plan(&wanted, &held, ALL as i64 - self.bytes(size) as i64, self.due());
            if !plan.drop.is_empty() {
                self.drop_solids(|k, _| plan.drop.contains(k));
            }
            self.build(gpu, &plan.build, geometry, patient)?;
            self.settled = !plan.later;
            if !patient || self.settled {
                break;
            }
            self.dues.clear();
        }
        self.settled &= self.solids.values().all(|s| s.ready.load(Ordering::Acquire));

        let before = self.filled;
        self.filled = 0;
        self.painted.clear();
        for f in &found {
            if let Some(s) = self.solids.get(&f.key).filter(|s| s.ready.load(Ordering::Acquire)) {
                self.tlas[self.filled] = Some(g::TlasInstance::new(&s.blas, f.place, self.filled as u32, 0xff));
                self.painted.push((f.key, f.paint));
                self.filled += 1;
            }
        }
        for k in self.filled..before {
            self.tlas[k] = None;
        }
        if self.filled == 0 {
            // 위 단계는 다시 지을 때까지 앞에 담은 것을 붙잡는다.
            if before > 0 {
                self.tlas = tlas(&gpu.device);
            }
            return Ok(false);
        }
        encoder.build_acceleration_structures([], [&self.tlas]);
        Ok(true)
    }

    /// 프레임과 따로 바로 보낸다. 그래야 메모리가 모자란 것을 여기서 알고, 끝난 때도 따로 안다.
    fn build(&mut self, gpu: &Gpu, keys: &[Key], geometry: &Map<u32, Geometry>, patient: bool) -> Result<(), ()> {
        if keys.is_empty() {
            return Ok(());
        }
        let ready = Arc::new(AtomicBool::new(false));
        let sizes: Vec<_> = keys.iter().map(|k| size(&geometry[&k.0], *k)).collect();
        let scope = gpu.device.push_error_scope(g::ErrorFilter::OutOfMemory);
        let mut scratch = 0;
        for (key, size) in keys.iter().zip(&sizes) {
            let blas = gpu.device.create_blas(
                &g::CreateBlasDescriptor {
                    label: Some("near thing"),
                    flags: g::AccelerationStructureFlags::PREFER_FAST_TRACE,
                    update_mode: g::AccelerationStructureUpdateMode::Build,
                },
                g::BlasGeometrySizeDescriptors::Triangles { descriptors: vec![size.clone()] },
            );
            let weight = self.weights[key];
            scratch += weight.scratch;
            self.solids.insert(*key, Solid { blas, body: weight.body, seen: self.frame, ready: ready.clone() });
        }
        let entries: Vec<_> = keys
            .iter()
            .zip(&sizes)
            .map(|(key, size)| {
                let shape = &geometry[&key.0];
                let index = shape.index.as_ref();
                g::BlasBuildEntry {
                    blas: &self.solids[key].blas,
                    geometry: g::BlasGeometries::TriangleGeometries(vec![g::BlasTriangleGeometry {
                        size,
                        vertex_buffer: &shape.woven,
                        first_vertex: if index.is_some() { shape.base } else { shape.base + key.1 },
                        vertex_stride: shape.layout.stride.into(),
                        index_buffer: index.map(|i| &i.buffer),
                        first_index: index.map(|i| i.first + key.1),
                        transform_buffer: None,
                        transform_buffer_offset: None,
                    }]),
                }
            })
            .collect();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        encoder.build_acceleration_structures(&entries, []);
        let commands = encoder.finish();
        if pollster::block_on(scope.pop()).is_some() {
            return Err(());
        }
        gpu.gate.send(&gpu.queue, [commands]);
        if patient {
            // 캡처는 처음부터 다 갖춘 그림이어야 한다.
            _ = gpu.device.poll(g::PollType::wait_indefinitely());
            ready.store(true, Ordering::Release);
        } else {
            self.dues.push((scratch, ready.clone()));
            gpu.queue.on_submitted_work_done(move || ready.store(true, Ordering::Release));
        }
        Ok(())
    }

    /// 이번 프레임의 명령을 보낸 뒤에 부른다.
    pub(super) fn sent(&mut self, queue: &g::Queue) {
        if let Some(ready) = self.fresh.take() {
            queue.on_submitted_work_done(move || ready.store(true, Ordering::Release));
        }
    }

    /// `occlusion`에 화면에서 구한 그늘이 있다. 거기에 더 어두운 쪽을 남긴다. `depth`는 표본을 하나로 줄인 깊이다.
    /// `lens`의 투영은 그 깊이를 그린 것이어야 한다. 화소 안에서 밀어 그렸으면 밀린 투영이다.
    pub(super) fn draw(&mut self, gpu: &mut Gpu, encoder: &mut g::CommandEncoder, depth: &g::TextureView, occlusion: &g::TextureView, size: [u32; 2], lens: &Lens) {
        let half = halved(size);
        if self.halves.as_ref().is_none_or(|h| h.0 != half) {
            let target = || {
                let texture = gpu.device.create_texture(&g::TextureDescriptor {
                    label: Some("rays"),
                    size: g::Extent3d { width: half[0], height: half[1], depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: g::TextureDimension::D2,
                    format: SHADE,
                    usage: g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                });
                texture.create_view(&Default::default())
            };
            self.halves = Some((half, [target(), target()]));
        }
        let Some((_, [a, b])) = &self.halves else { return };
        let (v, p) = (lens.view, lens.projection);
        let axis = |k: usize, last: f64| [v.col(k).x, v.col(k).y, v.col(k).z, last];
        let numbers: Vec<f32> = [
            [p.x_axis.x, p.y_axis.y, lens.near, lens.far],
            [size[0] as f64, size[1] as f64, REACH, RAY],
            axis(0, p.z_axis.x),
            axis(1, p.z_axis.y),
            axis(2, 0.),
        ]
        .concat()
        .iter()
        .map(|v| *v as f32)
        .collect();
        let staged = gpu.device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: Some("rays"),
            contents: bytemuck::cast_slice(&numbers),
            usage: g::BufferUsages::COPY_SRC,
        });
        encoder.copy_buffer_to_buffer(&staged, 0, &self.values, 0, 80);
        let image = |binding, view| g::BindGroupEntry { binding, resource: g::BindingResource::TextureView(view) };
        let values = || g::BindGroupEntry { binding: 0, resource: self.values.as_entire_binding() };
        // 패스마다 셰이더가 읽는 것만 묶는다. 흐리기는 유니폼을 읽지 않는다.
        let steps = [
            (a, vec![values(), image(1, depth), g::BindGroupEntry { binding: 3, resource: self.tlas.as_binding() }]),
            (b, vec![image(2, a)]),
            (a, vec![image(2, b)]),
            (occlusion, vec![values(), image(1, depth), image(2, a)]),
        ];
        for (k, (pipeline, (view, entries))) in self.pipelines.iter().zip(steps).enumerate() {
            let group = gpu.device.create_bind_group(&g::BindGroupDescriptor {
                label: Some("rays"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &entries,
            });
            let stamp = gpu.stamp("광선 그늘");
            let load = if k == 3 { g::LoadOp::Load } else { g::LoadOp::Clear(g::Color::WHITE) };
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("rays"),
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

/// 버퍼에 적힌 자리에 형상을 그대로 세우는 인스턴스인지.
fn plain_instances(i: &Instances) -> bool {
    i.poses.is_none() && i.morph.is_none() && i.parts.is_none() && i.streams.is_empty()
}

impl Renderer {
    /// 이번 화면에 쓸 가속 구조를 갖춘다. 광선을 쏠 수 있으면 참이다. 끄면 가진 것을 모두 놓는다.
    pub(super) fn trace(&mut self, encoder: &mut g::CommandEncoder, main: &Pass, size: [u32; 2]) -> bool {
        if !self.rays {
            self.starved = false;
        }
        if !self.rays || !self.frame.high || self.starved || !supported(&self.gpu.device) {
            self.tracer = None;
            return false;
        }
        if self.frame.flat {
            // 빠르기를 맞추느라 그늘을 쉬는 동안이다. 곧 돌아오므로 가진 것을 들고 있는다.
            if let Some(tracer) = &mut self.tracer {
                tracer.settled = true;
            }
            return false;
        }
        let tracer = self.tracer.take().or_else(|| {
            let scope = self.gpu.device.push_error_scope(g::ErrorFilter::OutOfMemory);
            let made = self.recall().map(|known| Box::new(Rays::new(&self.gpu.device, &self.gpu.gate, known)));
            made.filter(|_| pollster::block_on(scope.pop()).is_none())
        });
        let Some(mut tracer) = tracer else {
            self.starved = true;
            return false;
        };
        let (found, mut cars) = self.around(main, &tracer);
        let Ok(some) = tracer.fill(&self.gpu, encoder, found, &self.geometry, size, self.is_patient()) else {
            self.starved = true;
            return false;
        };
        if some {
            let eye = main.camera.world.w_axis.truncate();
            let whole = main.camera.projection * main.camera.view;
            cars.retain(|c| c.shown(&whole));
            let numbers = mirror::numbers(eye, &main.lights, [main.environment_intensity, main.environment_rotation[1]], &mut cars);
            let t = &mut *tracer;
            let later = t.mirror.fill(self, encoder, &t.painted, &numbers, self.is_patient());
            t.settled &= !later;
        }
        self.tracer = Some(tracer);
        some
    }

    /// 광선에 쓰는 바이트와 그 한도. 켰을 때만 있다.
    pub fn rays_bytes(&self) -> Option<[u64; 2]> {
        let size = self.film.as_ref()?.size;
        Some([self.tracer.as_ref()?.bytes(size), ALL])
    }

    /// GPU의 버퍼에만 있는 인스턴스의 자리와 객차의 문짝 표시를 되읽는다. 켜는 순간에 한 번, GPU가 끝낼 때까지 기다린다.
    fn recall(&mut self) -> Option<Recalled> {
        const PLACED: u64 = size_of::<Placed>() as u64;
        const VERTEX: u64 = size_of::<CoachVertex>() as u64;
        // 아직 올리지 않은 것까지 버퍼에 들어 있어야 한다.
        let late = self.uploads.flush(&self.gpu.device);
        self.gpu.gate.send(&self.gpu.queue, late);
        // 버퍼와 첫 바이트, 바이트 수.
        let mut spans: Vec<(&g::Buffer, u64, u64)> = vec![];
        let mut instanced = vec![];
        for d in self.draws.values().filter(|d| d.geometry >= NATIVE) {
            let Some((id, i)) = d.instances.and_then(|id| Some((id, self.instances.get(&id)?))) else { continue };
            if plain_instances(i) && i.capacity > 0 && self.materials.get(&d.material).is_some_and(|m| m.kind != "ShaderMaterial") {
                instanced.push(id);
                spans.push((&i.buffer, u64::from(i.first) * PLACED, u64::from(i.capacity) * PLACED));
            }
        }
        let mut coaches = vec![];
        for (id, shape) in self.geometry.iter().filter(|(id, g)| **id >= NATIVE && std::ptr::eq(g.layout, &COACH) && g.vertices > 0) {
            coaches.push(*id);
            spans.push((&shape.woven, 0, u64::from(shape.vertices) * VERTEX));
        }
        let mut known = Recalled::default();
        let total: u64 = spans.iter().map(|s| s.2).sum();
        if total == 0 {
            return Some(known);
        }
        let read = self.gpu.device.create_buffer(&g::BufferDescriptor {
            label: Some("recall"),
            size: total,
            usage: g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        let mut to = 0;
        for (buffer, from, bytes) in &spans {
            encoder.copy_buffer_to_buffer(buffer, *from, &read, to, *bytes);
            to += bytes;
        }
        self.gpu.gate.submit(&self.gpu.queue, encoder);
        read.map_async(g::MapMode::Read, .., |_| ());
        self.gpu.device.poll(g::PollType::wait_indefinitely()).ok()?;
        let data = read.slice(..).get_mapped_range().ok()?;
        let mut data = &data[..];
        let mut parts = spans.iter().map(|s| {
            let (part, rest) = data.split_at(s.2 as usize);
            data = rest;
            part
        });
        for (id, part) in instanced.into_iter().zip(parts.by_ref()) {
            let list = part.chunks_exact(PLACED as usize).map(|p| std::array::from_fn(|k| f32::from_ne_bytes([p[k * 4], p[k * 4 + 1], p[k * 4 + 2], p[k * 4 + 3]])));
            known.places.insert(id, list.collect());
        }
        for (id, part) in coaches.into_iter().zip(parts) {
            let at = std::mem::offset_of!(CoachVertex, slide);
            if part.chunks_exact(VERTEX as usize).any(|v| v[at..at + 4] != [0; 4]) {
                known.slides.insert(id);
            }
        }
        Some(known)
    }

    /// 메모리가 모자라다. 설정을 껐다 켤 때까지 화면에서 구한 그늘만 쓴다.
    pub(super) fn starve(&mut self) {
        self.starved |= self.tracer.take().is_some();
    }

    /// 가까운 물체와, 옆면에 주변을 비출 차.
    fn around(&mut self, main: &Pass, tracer: &Rays) -> (Vec<Found>, Vec<Car>) {
        let eye = main.camera.world.w_axis.truncate();
        let mut list = vec![];
        self.add_native(&mut list, &main.hidden, main.camera.layers as u32, eye);
        let (mut out, mut cars) = (vec![], vec![]);
        for d in list.iter().filter_map(|id| self.draws.get(id)) {
            // 문이 열려 가속 구조에서 빠진 차도 주변은 비춘다.
            if d.instances.is_none()
                && let Some(car) = self.materials.get(&d.material).and_then(|m| Car::of(m, &d.world, eye))
            {
                car.keep(&mut cars);
            }
            let Some(key) = self.solid_key(d, tracer) else { continue };
            let shape = &self.geometry[&d.geometry];
            let Some(sphere) = shape.sphere else { continue };
            let paint = Paint::of(&self.materials[&d.material], !std::ptr::eq(shape.layout, &COACH));
            let mut add = |world: &DMat4, tint: [f32; 3]| {
                let away = gap(eye, world, sphere);
                // 크기를 0으로 줄여 감춘 것은 담지 않는다.
                if away < REACH + RAY && world.determinant().abs() > 1e-12 {
                    out.push(Found { key, away, place: rows(world, eye), paint: paint.times(tint) });
                }
            };
            let Some((id, i)) = d.instances.and_then(|id| Some((id, self.instances.get(&id)?))) else {
                add(&d.world, [1.; 3]);
                continue;
            };
            let Some(places) = tracer.places.get(&id) else { continue };
            let count = (i.count as usize).min(places.len());
            for (k, part) in places[..count].chunks(CLUSTER).enumerate() {
                if i.clusters.get(k).is_none_or(|ball| gap(eye, &d.world, *ball) < REACH + RAY) {
                    part.iter().for_each(|p| add(&(d.world * placed(p)), [p[12], p[13], p[14]]));
                }
            }
        }
        (out, cars)
    }

    /// 버퍼에 든 정점 그대로 서 있는 불투명한 물체만 담는다. 나머지는 그린 자리와 광선이 닿는 자리가 다르다.
    fn solid_key(&self, d: &scn::Draw, tracer: &Rays) -> Option<Key> {
        let (m, shape) = (self.materials.get(&d.material)?, self.geometry.get(&d.geometry)?);
        // 그림자용 셰이더가 따로 있으면 정점이 움직인다. 객차의 것은 문과 손잡이만 움직인다.
        let fixed = d.depth.is_none() || std::ptr::eq(shape.layout, &COACH);
        let still = d.geometry >= NATIVE && d.kind == Kind::Mesh && fixed && d.morph.is_none() && shape.morph.is_none() && !tracer.stirred.contains(&d.geometry);
        let plain = m.visible && m.opaque && !m.masked && m.depth_write && m.color_write && m.kind != "ShaderMaterial";
        // 문짝은 셰이더가 민다. 열려 있는 동안 닫힌 문에 광선이 닿으면 안 된다.
        let open = tracer.slides.contains(&d.geometry) && m.values.get("railDoors").is_some_and(|v| v.iter().any(|v| *v != 0.));
        let whole = d.instances.is_none_or(|i| self.instances.get(&i).is_some_and(plain_instances));
        if !still || !plain || open || !whole {
            return None;
        }
        // [`Renderer::item`]이 그리는 구간과 같다.
        let total = shape.index.as_ref().map_or(shape.vertices, |i| i.count);
        let (a, n) = shape.range;
        let end = n.map_or(total, |n| (a + n).min(total));
        let (from, to) = match d.range {
            Some((s, n)) => (s.max(a), n.map_or(end, |n| (s + n).min(end))),
            None => (a, end),
        };
        let count = to.saturating_sub(from) / 3 * 3;
        (count > 0).then_some((d.geometry, from, count))
    }
}

#[cfg(test)]
#[path = "rays_tests.rs"]
mod tests;
