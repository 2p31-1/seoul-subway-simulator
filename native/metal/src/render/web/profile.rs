//! 패스별 GPU 시간. `--frames`로 잴 때만 켠다.
//!
//! Apple GPU는 다음 패스의 정점 단계와 앞 패스의 조각 단계를 겹쳐 돌린다. 그래서 패스마다
//! 앞 패스가 끝난 뒤의 몫만 센다. 이렇게 하면 합이 프레임의 GPU 시간과 같다.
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
