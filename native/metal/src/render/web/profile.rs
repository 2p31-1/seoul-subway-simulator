//! 패스별 GPU 시간. `--frames`로 잴 때만 켠다.
//!
//! Apple GPU는 다음 패스의 정점 단계와 앞 패스의 조각 단계를 겹쳐 돌린다. 그래서 패스마다
//! 앞 패스가 끝난 뒤의 몫만 센다. 이렇게 하면 합이 프레임의 GPU 시간과 같다.
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use wgpu as g;

const PASSES: u32 = 128;
/// 프레임마다 마지막에 도는 패스. HDR의 `composite-wide`와 `composite-wide-grown`도 이 이름으로 시작한다.
pub const LAST: &str = "composite";

pub struct Profiler {
    set: g::QuerySet,
    resolved: g::Buffer,
    copy: g::Buffer,
    period: f64,
    names: Vec<String>,
    /// 이름마다 프레임별 합계(ms).
    pub times: BTreeMap<String, Vec<f64>>,
}

/// 패스 하나에 붙일 측정 자리. 시작과 끝의 번호다.
pub struct Stamp(g::QuerySet, Option<u32>, Option<u32>);

impl Stamp {
    pub fn writes(&self) -> g::RenderPassTimestampWrites<'_> {
        g::RenderPassTimestampWrites {
            query_set: &self.0,
            beginning_of_pass_write_index: self.1,
            end_of_pass_write_index: self.2,
        }
    }

    /// 시작은 이것의 자리에, 끝은 `last`의 자리에 적는다.
    pub fn until(self, last: Option<Self>) -> Self {
        Self(self.0, self.1, last.and_then(|s| s.2))
    }
}

impl Profiler {
    pub fn new(device: &g::Device, queue: &g::Queue) -> Option<Self> {
        if !device.features().contains(g::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let buffer = |label, usage| {
            device.create_buffer(&g::BufferDescriptor {
                label: Some(label),
                size: (PASSES * 2 * 8) as u64,
                usage,
                mapped_at_creation: false,
            })
        };
        Some(Self {
            set: device.create_query_set(&g::QuerySetDescriptor {
                label: Some("pass times"),
                ty: g::QueryType::Timestamp,
                count: PASSES * 2,
            }),
            resolved: buffer("pass times", g::BufferUsages::QUERY_RESOLVE | g::BufferUsages::COPY_SRC),
            copy: buffer("pass times", g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ),
            period: queue.get_timestamp_period() as f64 * 1e-6,
            names: vec![],
            times: BTreeMap::new(),
        })
    }

    pub fn stamp(&mut self, name: &str) -> Option<Stamp> {
        let k = self.names.len() as u32;
        (k < PASSES).then(|| {
            self.names.push(name.into());
            Stamp(self.set.clone(), Some(k * 2), Some(k * 2 + 1))
        })
    }

    fn resolve(&self, encoder: &mut g::CommandEncoder) {
        let count = self.names.len() as u32 * 2;
        if count > 0 {
            encoder.resolve_query_set(&self.set, 0..count, &self.resolved, 0);
            encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.copy, 0, count as u64 * 8);
        }
    }

    /// 제출한 프레임이 끝난 뒤 한 번 부른다.
    ///
    /// 마지막 패스의 눈금은 같은 명령 버퍼 안에서 옮기면 아직 쓰이지 않았을 수 있어 따로 제출한다.
    pub fn collect(&mut self, device: &g::Device, queue: &g::Queue) {
        let mut encoder = device.create_command_encoder(&Default::default());
        self.resolve(&mut encoder);
        queue.submit([encoder.finish()]);
        let names = std::mem::take(&mut self.names);
        if names.is_empty() {
            return;
        }
        self.copy.map_async(g::MapMode::Read, .., |r| r.expect("pass times"));
        device.poll(g::PollType::wait_indefinitely()).unwrap();
        let mut frame: BTreeMap<String, f64> = BTreeMap::new();
        {
            let data = self.copy.slice(..).get_mapped_range().unwrap();
            let ticks: Vec<u64> = data.as_chunks().0.iter().map(|b| u64::from_le_bytes(*b)).collect();
            let mut passes: Vec<_> = names.into_iter().zip(ticks.chunks_exact(2)).collect();
            passes.sort_by_key(|(_, t)| t[1]);
            let first = passes.iter().map(|(_, t)| t[0]).min().unwrap_or(0);
            let mut end = first;
            for (name, t) in passes {
                *frame.entry(name).or_default() += t[1].saturating_sub(end.max(t[0])) as f64 * self.period;
                end = end.max(t[1]);
            }
            frame.insert("전체".into(), (end - first) as f64 * self.period);
        }
        self.copy.unmap();
        for (name, ms) in frame {
            self.times.entry(name).or_default().push(ms);
        }
    }
}

/// 동시에 GPU에 있을 수 있는 프레임보다 넉넉한 수.
const TURNS: u32 = 6;
/// 눈금을 옮기는 자리의 간격.
const APART: u64 = g::QUERY_RESOLVE_BUFFER_ALIGNMENT;

/// 눈금 두 개를 읽어 오는 자리.
struct Turn {
    copy: g::Buffer,
    state: State,
    read: Arc<AtomicBool>,
}
#[derive(Clone, Copy, PartialEq)]
enum State {
    Free,
    /// 이번 프레임이 적는다.
    Writing,
    /// 다음 프레임의 명령에 옮기기를 넣었다.
    Moved,
    Mapping,
}

/// 프레임 전체의 GPU 시간. 앱이 달리는 동안 늘 재며 GPU를 기다리지 않는다. 값은 두세 프레임 뒤에 나온다.
pub struct Clock {
    parts: Option<(g::QuerySet, g::Buffer, Vec<Turn>)>,
    period: f64,
    now: Option<u32>,
    begun: bool,
    latest: Option<f64>,
    /// 있으면 잰 것마다 GPU 시계의 시작과 끝(ms)을 모은다. 기기에서 잴 때만 쓴다.
    pub spans: Option<Vec<[f64; 2]>>,
}

impl Clock {
    pub fn new(device: &g::Device, queue: &g::Queue) -> Self {
        let buffer = |size, usage| {
            device.create_buffer(&g::BufferDescriptor {
                label: Some("frame time"),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let able = device.features().contains(g::Features::TIMESTAMP_QUERY);
        let turn = |_| Turn {
            copy: buffer(16, g::BufferUsages::COPY_DST | g::BufferUsages::MAP_READ),
            state: State::Free,
            read: Arc::default(),
        };
        let parts = || {
            let set = device.create_query_set(&g::QuerySetDescriptor {
                label: Some("frame time"),
                ty: g::QueryType::Timestamp,
                count: TURNS * 2,
            });
            let resolved = buffer(APART * TURNS as u64, g::BufferUsages::QUERY_RESOLVE | g::BufferUsages::COPY_SRC);
            (set, resolved, (0..TURNS).map(turn).collect())
        };
        Self {
            parts: able.then(parts),
            period: queue.get_timestamp_period() as f64 * 1e-6,
            now: None,
            begun: false,
            latest: None,
            spans: None,
        }
    }

    /// 프레임의 첫 패스보다 먼저 부른다. `off`면 이번 프레임은 재지 않는다.
    pub fn begin(&mut self, encoder: &mut g::CommandEncoder, off: bool) {
        self.now = None;
        let begun = std::mem::take(&mut self.begun);
        let Some((set, resolved, turns)) = &mut self.parts else { return };
        for (k, turn) in turns.iter_mut().enumerate() {
            match turn.state {
                // 같은 명령 버퍼 안에서 옮기면 마지막 눈금이 아직 없을 수 있어 다음 프레임에 옮긴다.
                State::Writing if begun => {
                    let (k, at) = (k as u32, APART * k as u64);
                    encoder.resolve_query_set(set, k * 2..k * 2 + 2, resolved, at);
                    encoder.copy_buffer_to_buffer(resolved, at, &turn.copy, 0, 16);
                    turn.state = State::Moved;
                }
                State::Writing => turn.state = State::Free,
                State::Mapping if turn.read.swap(false, Ordering::Acquire) => {
                    if let Ok(data) = turn.copy.slice(..).get_mapped_range() {
                        let tick = |k: usize| u64::from_le_bytes(data[k..k + 8].try_into().unwrap());
                        let ms = tick(8).saturating_sub(tick(0)) as f64 * self.period;
                        // 앱이 화면을 떠나 버려진 프레임은 눈금이 비어 있다.
                        if tick(0) > 0 && ms > 0. && ms < 1e4 {
                            self.latest = Some(ms);
                            if let Some(spans) = &mut self.spans {
                                spans.push([0, 8].map(|k| tick(k) as f64 * self.period));
                            }
                        }
                    }
                    turn.copy.unmap();
                    turn.state = State::Free;
                }
                _ => (),
            }
        }
        if let Some(k) = turns.iter().position(|t| t.state == State::Free).filter(|_| !off) {
            turns[k].state = State::Writing;
            self.now = Some(k as u32);
        }
    }

    /// 프레임의 첫 패스에 시작을, 마지막 패스에 끝을 적는다.
    pub fn stamp(&mut self, name: &str) -> Option<Stamp> {
        let (set, k) = (&self.parts.as_ref()?.0, self.now?);
        if name.starts_with(LAST) {
            return self.begun.then(|| Stamp(set.clone(), None, Some(k * 2 + 1)));
        }
        (!std::mem::replace(&mut self.begun, true)).then(|| Stamp(set.clone(), Some(k * 2), None))
    }

    /// 명령을 보낸 뒤에 부른다.
    pub fn sent(&mut self) {
        for turn in self.parts.iter_mut().flat_map(|p| &mut p.2).filter(|t| t.state == State::Moved) {
            let read = turn.read.clone();
            turn.copy.map_async(g::MapMode::Read, .., move |done| read.store(done.is_ok(), Ordering::Release));
            turn.state = State::Mapping;
        }
    }

    /// 마지막으로 끝난 프레임의 ms. 한 번 읽은 값은 다시 주지 않는다.
    pub fn take(&mut self) -> Option<f64> {
        self.latest.take()
    }
}

/// 이 기기에 만든 텍스처와 버퍼의 바이트.
pub fn memory(device: &g::Device) -> u64 {
    use objc2_metal::MTLDevice;
    // SAFETY: 기기를 빌려 값 하나만 읽는다.
    unsafe { device.as_hal::<g::hal::api::Metal>() }.map_or(0, |d| d.raw_device().currentAllocatedSize() as u64)
}
