//! 패스별 GPU 시간. `--frames`로 잴 때만 켠다.
//!
//! Apple GPU는 다음 패스의 정점 단계와 앞 패스의 조각 단계를 겹쳐 돌리므로
//! 패스 시간의 합이 프레임 시간보다 클 수 있다.
use std::collections::BTreeMap;
use wgpu as g;

const PASSES: u32 = 128;

pub struct Profiler {
    set: g::QuerySet,
    resolved: g::Buffer,
    copy: g::Buffer,
    period: f64,
    names: Vec<String>,
    /// 이름마다 프레임별 합계(ms).
    pub times: BTreeMap<String, Vec<f64>>,
}

/// 패스 하나에 붙일 측정 자리.
pub struct Stamp(g::QuerySet, u32);

impl Stamp {
    pub fn writes(&self) -> g::RenderPassTimestampWrites<'_> {
        g::RenderPassTimestampWrites {
            query_set: &self.0,
            beginning_of_pass_write_index: Some(self.1),
            end_of_pass_write_index: Some(self.1 + 1),
        }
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
            Stamp(self.set.clone(), k * 2)
        })
    }

    pub fn resolve(&self, encoder: &mut g::CommandEncoder) {
        let count = self.names.len() as u32 * 2;
        if count > 0 {
            encoder.resolve_query_set(&self.set, 0..count, &self.resolved, 0);
            encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.copy, 0, count as u64 * 8);
        }
    }

    /// 제출한 프레임이 끝난 뒤 한 번 부른다.
    pub fn collect(&mut self, device: &g::Device) {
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
            for (name, t) in names.into_iter().zip(ticks.chunks_exact(2)) {
                *frame.entry(name).or_default() += t[1].saturating_sub(t[0]) as f64 * self.period;
            }
        }
        self.copy.unmap();
        for (name, ms) in frame {
            self.times.entry(name).or_default().push(ms);
        }
    }
}
